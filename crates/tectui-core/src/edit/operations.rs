// SPDX-License-Identifier: MPL-2.0

use std::collections::{BTreeMap, BTreeSet};

use crate::diagnostic::{Diagnostic, child_path};
use crate::model::{Document, Node, NodeId, PropertyValue};
use crate::registry::{self, PropertySchema, PropertyType, WidgetSchema};
use crate::{
    MAX_ACTION_ARGUMENTS, MAX_JSON_DEPTH, MAX_NODES,
    read::canonicalize,
    validate::{check_literal, display_name, symbol},
};

use super::Edit;

pub(super) fn apply(
    document: &mut Document,
    edit: Edit,
    reserved: &mut BTreeSet<NodeId>,
    created: &mut Vec<NodeId>,
) -> Result<(), Diagnostic> {
    if matches!(&edit, Edit::Duplicate { .. }) {
        // Copying a subtree can amplify the byte size of an intermediate edit.
        // Bound the input to each copy, as well as the final commit.
        canonicalize(document)?;
    }
    let root = &mut document.root;
    match edit {
        Edit::Insert {
            parent,
            index,
            id,
            widget_type,
        } => {
            let parent_path = target(root, &parent)?;
            if !id.is_valid() || !reserved.insert(id.clone()) {
                return Err(problem(
                    if id.is_valid() {
                        "DOC_DUPLICATE_ID"
                    } else {
                        "DOC_NODE_ID"
                    },
                    &id,
                    &child_path(&source_path(&parent_path), "children"),
                    "provide a valid persistent node ID that has not been used in this transaction or its starting document",
                ));
            }
            if registry::widget(&widget_type).is_none() {
                return Err(problem(
                    "WIDGET_UNKNOWN",
                    &id,
                    &child_path(&source_path(&parent_path), "children"),
                    "insert a registered widget type",
                ));
            }
            ensure_tree_budget(root, &parent_path, 1, 1)?;
            insert(
                root,
                &parent_path,
                index,
                Node {
                    id: id.clone(),
                    widget_type,
                    name: None,
                    layout: Default::default(),
                    properties: BTreeMap::new(),
                    bindings: BTreeMap::new(),
                    events: BTreeMap::new(),
                    children: Vec::new(),
                },
            )?;
            created.push(id);
        }
        Edit::Remove { node } => {
            let path = movable(root, &node)?;
            detach(root, &path);
        }
        Edit::Duplicate {
            node,
            parent,
            index,
        } => {
            let original_path = target(root, &node)?;
            let parent_path = target(root, &parent)?;
            let original = at(root, &original_path);
            let (size, depth) = tree_size(original);
            ensure_tree_budget(root, &parent_path, size, depth)?;
            let mut copy = original.clone();
            let mut replacements = BTreeMap::new();
            assign_ids(&mut copy, reserved, &mut replacements, created)?;
            remap_labels(&mut copy, &replacements);
            insert(root, &parent_path, index, copy)?;
        }
        Edit::Reparent {
            node,
            parent,
            index,
        } => {
            let path = movable(root, &node)?;
            let parent_path = target(root, &parent)?;
            if parent_path.starts_with(&path) {
                return Err(problem(
                    "EDIT_CYCLE",
                    &node,
                    &source_path(&path),
                    "cannot move a node into itself or its descendants",
                ));
            }
            let (_, depth) = tree_size(at(root, &path));
            ensure_tree_budget(root, &parent_path, 0, depth)?;
            let moved = detach(root, &path);
            let parent_path = target(root, &parent)?;
            insert(root, &parent_path, index, moved)?;
        }
        Edit::Reorder { node, index } => {
            let path = movable(root, &node)?;
            let moved = detach(root, &path);
            insert(root, &path[..path.len() - 1], index, moved)?;
        }
        Edit::RenameNode { node, name } => {
            let path = target(root, &node)?;
            if name.as_deref().is_some_and(|name| !display_name(name)) {
                return Err(problem(
                    "DOC_NAME",
                    &node,
                    &child_path(&source_path(&path), "name"),
                    "display name must contain text and fit in 256 UTF-8 bytes",
                ));
            }
            at_mut(root, &path).name = name;
        }
        Edit::Property { node, name, value } => {
            let path = target(root, &node)?;
            let node = at_mut(root, &path);
            let property = require_property(node, &path, "properties", &name)?;
            if let Some(value) = &value {
                check_literal(
                    value,
                    property.kind,
                    &node.id,
                    &member_path(&path, "properties", &name),
                )?;
            }
            set(&mut node.properties, name, value);
        }
        Edit::Layout { node, layout } => {
            let path = target(root, &node)?;
            at_mut(root, &path).layout = layout;
        }
        Edit::ApplicationProperty { name, kind } => {
            require_symbol("properties", &name)?;
            set(&mut document.interface.properties, name, kind);
        }
        Edit::RenameApplicationProperty { from, to } => {
            rename(&mut document.interface.properties, "properties", from, to)?;
        }
        Edit::Action { name, action } => {
            require_symbol("actions", &name)?;
            if let Some(action) = &action {
                require_arity(
                    action.arguments.len(),
                    &declaration_path("actions", &name),
                    None,
                )?;
            }
            set(&mut document.interface.actions, name, action);
        }
        Edit::RenameAction { from, to } => {
            rename(&mut document.interface.actions, "actions", from, to)?;
        }
        Edit::Binding {
            node,
            name,
            binding,
        } => {
            let path = target(root, &node)?;
            let node = at_mut(root, &path);
            let property = require_property(node, &path, "bindings", &name)?;
            if let Some(binding) = &binding
                && !property.binding.allows(binding.mode)
            {
                return Err(problem(
                    "BIND_DIRECTION",
                    &node.id,
                    &member_path(&path, "bindings", &name),
                    "binding direction is not supported by the widget property",
                ));
            }
            set(&mut node.bindings, name, binding);
        }
        Edit::Event {
            node,
            name,
            mapping,
        } => {
            let path = target(root, &node)?;
            let node = at_mut(root, &path);
            let event_path = member_path(&path, "events", &name);
            if registry::widget(&node.widget_type)
                .and_then(|schema| schema.event(&name))
                .is_none()
            {
                return Err(problem(
                    "EVENT_UNKNOWN",
                    &node.id,
                    &event_path,
                    "event is absent from the widget schema",
                ));
            }
            if let Some(mapping) = &mapping {
                require_arity(mapping.arguments.len(), &event_path, Some(&node.id))?;
            }
            set(&mut node.events, name, mapping);
        }
    }
    Ok(())
}

fn set<T>(table: &mut BTreeMap<String, T>, name: String, value: Option<T>) {
    if let Some(value) = value {
        table.insert(name, value);
    } else {
        table.remove(&name);
    }
}

fn declaration_path(table: &str, name: &str) -> String {
    child_path(&format!("/interface/{table}"), name)
}

fn require_symbol(table: &str, name: &str) -> Result<(), Diagnostic> {
    if symbol(name) {
        Ok(())
    } else {
        Err(Diagnostic::error(
            "DOC_SYMBOL",
            &declaration_path(table, name),
            "expected an ASCII identifier of up to 64 bytes starting with a letter or underscore",
        ))
    }
}

fn rename<T>(
    declarations: &mut BTreeMap<String, T>,
    table: &str,
    from: String,
    to: String,
) -> Result<(), Diagnostic> {
    require_symbol(table, &to)?;
    if !declarations.contains_key(&from) {
        return Err(Diagnostic::error(
            "EDIT_DECLARATION_MISSING",
            &declaration_path(table, &from),
            "declaration to rename does not exist",
        ));
    }
    if from == to {
        return Ok(());
    }
    if declarations.contains_key(&to) {
        return Err(Diagnostic::error(
            "EDIT_DECLARATION_EXISTS",
            &declaration_path(table, &to),
            "rename destination already has a declaration",
        ));
    }
    if let Some(value) = declarations.remove(&from) {
        declarations.insert(to, value);
    }
    Ok(())
}

fn member_path(path: &[usize], table: &str, name: &str) -> String {
    child_path(&child_path(&source_path(path), table), name)
}

fn require_property(
    node: &Node,
    path: &[usize],
    table: &str,
    name: &str,
) -> Result<&'static PropertySchema, Diagnostic> {
    registry::widget(&node.widget_type)
        .and_then(|schema| schema.property(name))
        .ok_or_else(|| {
            problem(
                "PROP_UNKNOWN",
                &node.id,
                &member_path(path, table, name),
                "property is absent from the widget schema",
            )
        })
}

fn require_arity(count: usize, path: &str, id: Option<&NodeId>) -> Result<(), Diagnostic> {
    if count <= MAX_ACTION_ARGUMENTS {
        return Ok(());
    }
    let mut diagnostic = Diagnostic::error(
        "DOC_LIMIT",
        &child_path(path, "arguments"),
        format!("an action or mapping may declare up to {MAX_ACTION_ARGUMENTS} arguments"),
    );
    diagnostic.node_id = id.cloned();
    Err(diagnostic)
}

fn problem(code: &'static str, id: &NodeId, path: &str, message: &str) -> Diagnostic {
    let mut diagnostic = Diagnostic::error(code, path, message);
    diagnostic.node_id = Some(id.clone());
    diagnostic
}

fn source_path(path: &[usize]) -> String {
    use std::fmt::Write;
    let mut result = String::from("/root");
    for index in path {
        let _ = write!(result, "/children/{index}");
    }
    result
}

pub(super) fn contains(root: &Node, id: &NodeId) -> bool {
    root.id == *id || root.children.iter().any(|child| contains(child, id))
}

fn target(root: &Node, id: &NodeId) -> Result<Vec<usize>, Diagnostic> {
    fn find(node: &Node, id: &NodeId, path: &mut Vec<usize>) -> bool {
        if node.id == *id {
            return true;
        }
        for (index, child) in node.children.iter().enumerate() {
            path.push(index);
            if find(child, id, path) {
                return true;
            }
            path.pop();
        }
        false
    }
    let mut path = Vec::new();
    if find(root, id, &mut path) {
        Ok(path)
    } else {
        Err(problem(
            "EDIT_NODE_MISSING",
            id,
            "/root",
            "target node does not exist",
        ))
    }
}

fn movable(root: &Node, id: &NodeId) -> Result<Vec<usize>, Diagnostic> {
    let path = target(root, id)?;
    if path.is_empty() {
        return Err(problem(
            "EDIT_ROOT",
            id,
            "/root",
            "the root Window cannot be detached",
        ));
    }
    Ok(path)
}

fn at<'a>(root: &'a Node, path: &[usize]) -> &'a Node {
    path.iter().fold(root, |node, &index| &node.children[index])
}

fn at_mut<'a>(root: &'a mut Node, path: &[usize]) -> &'a mut Node {
    path.iter()
        .fold(root, |node, &index| &mut node.children[index])
}

fn detach(root: &mut Node, path: &[usize]) -> Node {
    let (&index, parent) = path.split_last().expect("checked non-root path");
    at_mut(root, parent).children.remove(index)
}

fn insert(root: &mut Node, path: &[usize], index: usize, child: Node) -> Result<(), Diagnostic> {
    let parent = at_mut(root, path);
    if index > parent.children.len() {
        return Err(problem(
            "EDIT_INDEX",
            &parent.id,
            &child_path(&source_path(path), "children"),
            "insertion index is outside the destination list",
        ));
    }
    parent.children.insert(index, child);
    Ok(())
}

fn tree_size(root: &Node) -> (usize, usize) {
    let mut size = 1;
    let mut depth = 1;
    for child in &root.children {
        let (child_size, child_depth) = tree_size(child);
        size += child_size;
        depth = depth.max(child_depth + 1);
    }
    (size, depth)
}

fn ensure_tree_budget(
    root: &Node,
    parent: &[usize],
    added: usize,
    subtree_depth: usize,
) -> Result<(), Diagnostic> {
    // A nested node consumes an object and, except for the root, a child array.
    if parent.len() + 1 + subtree_depth > MAX_JSON_DEPTH / 2
        || (added > 0 && tree_size(root).0 + added > MAX_NODES)
    {
        return Err(problem(
            "DOC_LIMIT",
            &at(root, parent).id,
            &child_path(&source_path(parent), "children"),
            "operation exceeds the document's node or nesting limit",
        ));
    }
    Ok(())
}

pub(super) fn collect_ids(node: &Node, ids: &mut BTreeSet<NodeId>) {
    ids.insert(node.id.clone());
    for child in &node.children {
        collect_ids(child, ids);
    }
}

fn assign_ids(
    node: &mut Node,
    used: &mut BTreeSet<NodeId>,
    replacements: &mut BTreeMap<NodeId, NodeId>,
    created: &mut Vec<NodeId>,
) -> Result<(), Diagnostic> {
    let fresh = loop {
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes).map_err(|error| {
            let mut diagnostic = Diagnostic::error(
                "EDIT_ID_GENERATION",
                "/root",
                format!("could not generate a persistent node ID: {error}"),
            );
            diagnostic.node_id = Some(node.id.clone());
            diagnostic
        })?;
        let id = NodeId::new(format!("node-{:032x}", u128::from_be_bytes(bytes)))
            .expect("generated ID fits the source grammar");
        if used.insert(id.clone()) {
            break id;
        }
    };
    replacements.insert(
        std::mem::replace(&mut node.id, fresh.clone()),
        fresh.clone(),
    );
    created.push(fresh);
    for child in &mut node.children {
        assign_ids(child, used, replacements, created)?;
    }
    Ok(())
}

fn remap_labels(node: &mut Node, replacements: &BTreeMap<NodeId, NodeId>) {
    if let Some(schema) = registry::widget(&node.widget_type) {
        remap_label_properties(node, schema, replacements);
    }
    for child in &mut node.children {
        remap_labels(child, replacements);
    }
}

fn remap_label_properties(
    node: &mut Node,
    schema: &WidgetSchema,
    replacements: &BTreeMap<NodeId, NodeId>,
) {
    for property in schema.properties {
        if property.kind == PropertyType::LabelId
            && let Some(PropertyValue::Text(reference)) = node.properties.get_mut(property.id)
            && let Some(id) = NodeId::new(reference.as_str())
            && let Some(replacement) = replacements.get(&id)
        {
            *reference = replacement.as_str().to_owned();
        }
    }
}
