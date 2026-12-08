// SPDX-License-Identifier: MPL-2.0

use std::collections::{BTreeMap, btree_map::Entry};

use crate::diagnostic::{Diagnostic, child_path};
use crate::model::{
    Argument, Binding, Document, EventMapping, Node, NodeId, PropertyValue, ValueType,
};
use crate::read::SourceMap;
use crate::registry::{self, ChildPolicy, PropertyType, WidgetSchema};
use crate::{MAX_ACTION_ARGUMENTS, MAX_LOGICAL_LENGTH, MAX_NODES};

pub(crate) fn validate(document: &Document, locations: &SourceMap) -> Result<(), Vec<Diagnostic>> {
    let mut validation = Validation {
        document,
        locations,
        ids: BTreeMap::new(),
        errors: Vec::new(),
    };
    validation.document();
    let mut count = 0;
    if validation.index(&document.root, "/root", &mut count) {
        validation.node(&document.root, "/root", true);
    }
    validation
        .errors
        .sort_by(|a, b| (&a.path, a.code).cmp(&(&b.path, b.code)));
    if validation.errors.is_empty() {
        Ok(())
    } else {
        Err(validation.errors)
    }
}

struct Validation<'a> {
    document: &'a Document,
    locations: &'a SourceMap,
    ids: BTreeMap<&'a str, &'a Node>,
    errors: Vec<Diagnostic>,
}

impl<'a> Validation<'a> {
    fn report(
        &mut self,
        code: &'static str,
        path: &str,
        node: Option<&NodeId>,
        message: impl Into<String>,
    ) {
        let mut diagnostic = Diagnostic::error(code, path, message);
        diagnostic.node_id = node.cloned();
        diagnostic.location = self.locations.at(path);
        self.errors.push(diagnostic);
    }

    fn document(&mut self) {
        if !display_name(&self.document.name) {
            self.report(
                "DOC_NAME",
                "/name",
                None,
                "document name must contain text and fit in 256 UTF-8 bytes",
            );
        }
        for name in self.document.interface.properties.keys() {
            self.check_symbol(name, &child_path("/interface/properties", name));
        }
        for (name, action) in &self.document.interface.actions {
            let path = child_path("/interface/actions", name);
            self.check_symbol(name, &path);
            self.check_argument_limit(action.arguments.len(), &path, None);
        }
        for (name, resource) in &self.document.resources {
            let path = child_path("/resources", name);
            self.check_symbol(name, &path);
            if !safe_resource_path(&resource.path) {
                self.report(
                    "RESOURCE_PATH_UNSAFE",
                    &child_path(&path, "path"),
                    None,
                    "expected a portable relative resource path such as 'assets/icon.png'",
                );
            }
        }
        for (name, extension) in &self.document.extensions {
            let path = child_path("/extensions", name);
            if !namespace(name) {
                self.report(
                    "EXTENSION_NAMESPACE",
                    &path,
                    None,
                    "expected a lowercase dotted namespace such as 'org.example'",
                );
            }
            if extension.required {
                self.report(
                    "EXTENSION_REQUIRED",
                    &child_path(&path, "required"),
                    None,
                    format!("required extension '{name}' has no supported implementation"),
                );
            }
        }
    }

    fn check_symbol(&mut self, name: &str, path: &str) {
        if !symbol(name) {
            self.report("DOC_SYMBOL", path, None, "expected an ASCII identifier of up to 64 bytes starting with a letter or underscore");
        }
    }

    fn check_argument_limit(&mut self, count: usize, path: &str, node: Option<&NodeId>) -> bool {
        if count <= MAX_ACTION_ARGUMENTS {
            return true;
        }
        self.report(
            "DOC_LIMIT",
            &child_path(path, "arguments"),
            node,
            format!("an action or mapping may declare up to {MAX_ACTION_ARGUMENTS} arguments"),
        );
        false
    }

    fn index(&mut self, node: &'a Node, path: &str, count: &mut usize) -> bool {
        *count += 1;
        if *count > MAX_NODES {
            self.report(
                "DOC_LIMIT",
                path,
                Some(&node.id),
                format!("document exceeds {MAX_NODES} nodes"),
            );
            return false;
        }
        let id = node.id.as_str();
        let id_path = child_path(path, "id");
        if !node.id.is_valid() {
            self.report(
                "DOC_NODE_ID",
                &id_path,
                Some(&node.id),
                "expected 1 to 64 ASCII letters, digits, underscores or hyphens",
            );
        }
        match self.ids.entry(id) {
            Entry::Occupied(_) => self.report(
                "DOC_DUPLICATE_ID",
                &id_path,
                Some(&node.id),
                "persistent node ID is already in use",
            ),
            Entry::Vacant(entry) => {
                entry.insert(node);
            }
        }
        node.children
            .iter()
            .enumerate()
            .all(|(index, child)| self.index(child, &node_child_path(path, index), count))
    }

    fn node(&mut self, node: &Node, path: &str, root: bool) {
        let id = Some(&node.id);
        if root && node.widget_type != "Window" {
            self.report(
                "WIDGET_ROOT",
                &child_path(path, "type"),
                id,
                "root node must be a Window",
            );
        }
        if node.name.as_deref().is_some_and(|name| !display_name(name)) {
            self.report(
                "DOC_NAME",
                &child_path(path, "name"),
                id,
                "display name must contain text and fit in 256 UTF-8 bytes",
            );
        }
        if let Some(schema) = registry::widget(&node.widget_type) {
            self.children(node, schema.children, path);
            self.layout(node, schema, path, root);
            for (name, value) in &node.properties {
                let property_path = child_path(&child_path(path, "properties"), name);
                match schema.property(name) {
                    Some(property) => self.property(value, property.kind, &node.id, &property_path),
                    None => self.report(
                        "PROP_UNKNOWN",
                        &property_path,
                        id,
                        "property is absent from this widget schema",
                    ),
                }
            }
            for (name, binding) in &node.bindings {
                self.binding(
                    node,
                    schema,
                    name,
                    binding,
                    &child_path(&child_path(path, "bindings"), name),
                );
            }
            for (event, mapping) in &node.events {
                self.mapping(
                    &node.id,
                    schema,
                    event,
                    mapping,
                    &child_path(&child_path(path, "events"), event),
                );
            }
        } else {
            self.report(
                "WIDGET_UNKNOWN",
                &child_path(path, "type"),
                id,
                format!("unregistered widget type '{}'", node.widget_type),
            );
        }
        for (index, child) in node.children.iter().enumerate() {
            self.node(child, &node_child_path(path, index), false);
        }
    }

    fn children(&mut self, node: &Node, policy: ChildPolicy, path: &str) {
        let child_path = child_path(path, "children");
        if (policy == ChildPolicy::Window && node.children.len() > 1)
            || (policy == ChildPolicy::None && !node.children.is_empty())
        {
            self.report(
                "WIDGET_CHILD_COUNT",
                &child_path,
                Some(&node.id),
                "widget does not allow this number of children",
            );
        }
        for (index, child) in node.children.iter().enumerate() {
            let legal = match policy {
                ChildPolicy::Window => matches!(child.widget_type.as_str(), "Row" | "Column"),
                ChildPolicy::Linear => child.widget_type != "Window",
                ChildPolicy::None => continue,
            };
            if !legal {
                self.report(
                    "WIDGET_CHILD_TYPE",
                    &node_child_path(path, index),
                    Some(&child.id),
                    "widget type is not allowed in this parent",
                );
            }
        }
    }

    fn layout(&mut self, node: &Node, schema: &WidgetSchema, path: &str, root: bool) {
        let layout = &node.layout;
        let path = child_path(path, "layout");
        for (name, value) in [
            ("padding", layout.padding),
            ("gap", layout.gap),
            ("min_width", layout.min_width),
            ("max_width", layout.max_width),
            ("min_height", layout.min_height),
            ("max_height", layout.max_height),
        ] {
            if value.is_some_and(|length| length > MAX_LOGICAL_LENGTH) {
                self.report(
                    "LAYOUT_RANGE",
                    &child_path(&path, name),
                    Some(&node.id),
                    format!("unsigned logical length must be at most {MAX_LOGICAL_LENGTH}"),
                );
            }
        }
        for (name, present) in [
            ("padding", layout.padding.is_some()),
            ("gap", layout.gap.is_some()),
            ("align", layout.align.is_some()),
        ] {
            if present && !schema.linear_layout {
                self.report(
                    "LAYOUT_FIELD",
                    &child_path(&path, name),
                    Some(&node.id),
                    "field requires a Row or Column",
                );
            }
        }
        if let Some(grow) = layout.grow {
            if root {
                self.report(
                    "LAYOUT_FIELD",
                    &child_path(&path, "grow"),
                    Some(&node.id),
                    "a root has no parent to allocate extra space",
                );
            } else if grow > 100 {
                self.report(
                    "LAYOUT_RANGE",
                    &child_path(&path, "grow"),
                    Some(&node.id),
                    "grow weight must be between 0 and 100",
                );
            }
        }
        for (name, minimum, maximum) in [
            ("max_width", layout.min_width, layout.max_width),
            ("max_height", layout.min_height, layout.max_height),
        ] {
            if minimum.zip(maximum).is_some_and(|(min, max)| min > max) {
                self.report(
                    "LAYOUT_RANGE",
                    &child_path(&path, name),
                    Some(&node.id),
                    "maximum must be at least the minimum",
                );
            }
        }
    }

    fn property(&mut self, value: &PropertyValue, kind: PropertyType, node: &NodeId, path: &str) {
        if let Err(mut error) = check_literal(value, kind, node, path) {
            error.location = self.locations.at(path);
            self.errors.push(error);
            return;
        }
        match (kind, value) {
            (PropertyType::Resource, PropertyValue::Text(key))
                if !self.document.resources.contains_key(key) =>
            {
                self.report(
                    "RESOURCE_UNKNOWN",
                    path,
                    Some(node),
                    format!("resource '{key}' is not declared"),
                );
            }
            (PropertyType::LabelId, PropertyValue::Text(key))
                if self
                    .ids
                    .get(key.as_str())
                    .is_none_or(|node| node.widget_type != "Label") =>
            {
                self.report(
                    "PROP_LABEL_REFERENCE",
                    path,
                    Some(node),
                    "expected the persistent ID of a Label",
                );
            }
            _ => {}
        }
    }

    fn binding(
        &mut self,
        node: &Node,
        schema: &WidgetSchema,
        name: &str,
        binding: &Binding,
        path: &str,
    ) {
        let id = Some(&node.id);
        let Some(property) = schema.property(name) else {
            self.report(
                "PROP_UNKNOWN",
                path,
                id,
                "binding target is absent from this widget schema",
            );
            return;
        };
        if node.properties.contains_key(name) {
            self.report(
                "BIND_LITERAL_CONFLICT",
                path,
                id,
                "a property cannot have both an authored literal and a binding",
            );
        }
        if !property.binding.allows(binding.mode) {
            self.report(
                "BIND_DIRECTION",
                path,
                id,
                "binding direction is not supported by the widget property",
            );
        }
        let reference = child_path(path, "property");
        match self.document.interface.properties.get(&binding.property) {
            None => self.report(
                "BIND_PROPERTY_UNKNOWN",
                &reference,
                id,
                format!(
                    "application property '{}' is not declared",
                    binding.property
                ),
            ),
            Some(&kind)
                if property
                    .kind
                    .application_type()
                    .is_some_and(|target| target != kind) =>
            {
                self.report(
                    "BIND_TYPE_MISMATCH",
                    &reference,
                    id,
                    "application property type does not match widget property type",
                );
            }
            _ => {}
        }
    }

    fn mapping(
        &mut self,
        node: &NodeId,
        schema: &WidgetSchema,
        name: &str,
        mapping: &EventMapping,
        path: &str,
    ) {
        let id = Some(node);
        let Some(event) = schema.event(name) else {
            self.report(
                "EVENT_UNKNOWN",
                path,
                id,
                "event is absent from this widget schema",
            );
            return;
        };
        let Some(action) = self.document.interface.actions.get(&mapping.action) else {
            self.report(
                "ACTION_UNKNOWN",
                &child_path(path, "action"),
                id,
                format!("action '{}' is not declared", mapping.action),
            );
            return;
        };
        if !self.check_argument_limit(mapping.arguments.len(), path, id) {
            return;
        }
        let path = child_path(path, "arguments");
        if mapping.arguments.len() != action.arguments.len() {
            self.report(
                "ACTION_ARGUMENT_COUNT",
                &path,
                id,
                format!(
                    "expected {} arguments, got {}",
                    action.arguments.len(),
                    mapping.arguments.len()
                ),
            );
        }
        for (index, argument) in mapping.arguments.iter().enumerate() {
            let path = child_path(&path, &index.to_string());
            let (field, kind): (&str, Option<ValueType>) = match argument {
                Argument::Property(name) => (
                    "property",
                    self.document.interface.properties.get(name).copied(),
                ),
                Argument::Event(name) => (
                    "event",
                    event
                        .fields
                        .iter()
                        .find(|field| field.id == name)
                        .map(|field| field.kind),
                ),
            };
            match kind {
                None => self.report(
                    "ACTION_ARGUMENT_REFERENCE",
                    &child_path(&path, field),
                    id,
                    "argument source is not declared",
                ),
                Some(kind)
                    if action
                        .arguments
                        .get(index)
                        .is_some_and(|expected| *expected != kind) =>
                {
                    self.report(
                        "ACTION_ARGUMENT_TYPE",
                        &path,
                        id,
                        "argument source type does not match the action signature",
                    );
                }
                _ => {}
            }
        }
    }
}

pub(crate) fn check_literal(
    value: &PropertyValue,
    kind: PropertyType,
    node: &NodeId,
    path: &str,
) -> Result<(), Diagnostic> {
    let (code, message) = match (kind, value) {
        (PropertyType::Length, PropertyValue::Integer(length)) => {
            if (1..=i64::from(MAX_LOGICAL_LENGTH)).contains(length) {
                return Ok(());
            }
            (
                "PROP_VALUE",
                format!("expected positive logical length up to {MAX_LOGICAL_LENGTH}"),
            )
        }
        (PropertyType::Color, PropertyValue::Text(color)) => {
            if valid_color(color) {
                return Ok(());
            }
            ("PROP_VALUE", String::from("expected #RRGGBB or #RRGGBBAA"))
        }
        (
            PropertyType::Text | PropertyType::Resource | PropertyType::LabelId,
            PropertyValue::Text(text),
        ) => {
            if text.len() <= crate::MAX_STRING_BYTES {
                return Ok(());
            }
            (
                "DOC_LIMIT",
                format!("decoded string exceeds {} bytes", crate::MAX_STRING_BYTES),
            )
        }
        (PropertyType::Bool, PropertyValue::Bool(_)) => return Ok(()),
        _ => ("PROP_TYPE", format!("expected {kind:?} property")),
    };
    let mut diagnostic = Diagnostic::error(code, path, message);
    diagnostic.node_id = Some(node.clone());
    Err(diagnostic)
}

fn node_child_path(parent: &str, index: usize) -> String {
    format!("{parent}/children/{index}")
}

pub(crate) fn display_name(name: &str) -> bool {
    name.len() <= 256 && !name.trim().is_empty()
}

pub(crate) fn symbol(name: &str) -> bool {
    name.len() <= 64
        && name
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn namespace(name: &str) -> bool {
    name.contains('.')
        && name.split('.').all(|part| {
            part.bytes()
                .next()
                .is_some_and(|byte| byte.is_ascii_lowercase())
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
                && !part.ends_with('-')
        })
}

fn valid_color(color: &str) -> bool {
    color.strip_prefix('#').is_some_and(|digits| {
        matches!(digits.len(), 6 | 8) && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

fn safe_resource_path(path: &str) -> bool {
    path.len() <= 512
        && path.split('/').all(|segment| {
            if segment.is_empty()
                || segment.len() > 128
                || segment.starts_with('.')
                || segment.ends_with('.')
                || !segment
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
            {
                return false;
            }
            let stem = segment
                .split('.')
                .next()
                .unwrap_or_default()
                .to_ascii_uppercase();
            !matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                && !(stem.len() == 4
                    && (stem.starts_with("COM") || stem.starts_with("LPT"))
                    && stem.as_bytes()[3].is_ascii_digit())
        })
}

#[cfg(test)]
mod tests {
    use super::safe_resource_path;

    #[test]
    fn relative_resource_paths_are_portable() {
        for path in [
            "icon.png",
            "assets/icon-02.png",
            "assets/light_theme/icon.2.png",
        ] {
            assert!(safe_resource_path(path), "{path}");
        }
        for path in [
            "",
            "/var/icon",
            "../icon",
            "assets/../icon",
            "./icon",
            "assets//icon",
            "assets/",
            "C:/icon",
            "C:icon",
            "assets\\icon",
            "https://example.org/icon",
            "assets/%2e%2e",
            "icon:stream",
            "assets/COM1.png",
            "nul",
            "assets/aux.txt",
            "assets/foo.",
            "assets/foo ",
            "assets/COM¹",
            "assets/my icon.png",
        ] {
            assert!(!safe_resource_path(path), "{path}");
        }
    }
}
