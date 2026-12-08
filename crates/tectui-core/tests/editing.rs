// SPDX-License-Identifier: MPL-2.0
#![cfg(feature = "editing")]

use std::collections::BTreeSet;

use tectui_core::edit::{DocumentSession, Edit, MAX_HISTORY_ENTRIES, MAX_TRANSACTION_OPS};
use tectui_core::model::{
    Action, Argument, Binding, BindingMode, EventMapping, Layout, Node, NodeId, PropertyValue,
    ValueType,
};
use tectui_core::{
    load,
    registry::{self, DefaultValue},
};

const FORM: &[u8] = include_bytes!("fixtures/connection-form.tectui");

fn session() -> DocumentSession {
    DocumentSession::new(load(FORM).unwrap())
}

fn id(name: &str) -> NodeId {
    NodeId::new(name).unwrap()
}

fn children(node: &Node) -> Vec<&str> {
    node.children
        .iter()
        .map(|child| child.id.as_str())
        .collect()
}

fn property(node: &str, name: &str, value: Option<PropertyValue>) -> Edit {
    Edit::Property {
        node: id(node),
        name: name.into(),
        value,
    }
}

fn rename(node: &str, name: &str) -> Edit {
    Edit::RenameNode {
        node: id(node),
        name: Some(name.into()),
    }
}

#[test]
fn composite_structure_changes_restore_exactly_in_one_undo_step() {
    let mut session = session();
    let change = session
        .transact([
            Edit::Insert {
                parent: id("form"),
                index: 0,
                id: id("added"),
                widget_type: "Label".into(),
            },
            property("added", "text", Some(PropertyValue::Text("Details".into()))),
            Edit::Layout {
                node: id("added"),
                layout: Layout {
                    min_width: Some(32),
                    ..Default::default()
                },
            },
            Edit::Reparent {
                node: id("connect_button"),
                parent: id("form"),
                index: 2,
            },
            Edit::Reorder {
                node: id("status_label"),
                index: 1,
            },
            Edit::Remove { node: id("added") },
            rename("prompt", "Username caption"),
        ])
        .unwrap();
    assert!(change.changed);
    assert!(change.created.is_empty());
    let form = &session.document().source().root.children[0];
    assert_eq!(
        children(form),
        [
            "status_label",
            "prompt",
            "connect_button",
            "username_input",
            "controls"
        ]
    );
    assert_eq!(form.children[1].name.as_deref(), Some("Username caption"));
    assert_eq!(children(&form.children[4]), ["remember_check"]);
    let after = session.document().canonical_bytes().to_vec();

    for _ in 0..3 {
        assert!(session.undo());
        assert_eq!(session.document().canonical_bytes(), FORM);
        assert!(!session.undo());
        assert!(session.redo());
        assert_eq!(session.document().canonical_bytes(), after);
        assert!(!session.redo());
    }
}

#[test]
fn insert_and_delete_restore_authored_data_and_schema_defaults() {
    let mut session = session();
    let change = session
        .apply(Edit::Insert {
            parent: id("controls"),
            index: 2,
            id: id("extra"),
            widget_type: "Checkbox".into(),
        })
        .unwrap();
    assert_eq!(change.created, [id("extra")]);
    session
        .apply(property(
            "extra",
            "checked",
            Some(PropertyValue::Bool(true)),
        ))
        .unwrap();
    assert_eq!(
        registry::widget("Checkbox")
            .unwrap()
            .property("checked")
            .unwrap()
            .default,
        Some(DefaultValue::Bool(false))
    );
    let set = session.document().canonical_bytes().to_vec();
    session.apply(property("extra", "checked", None)).unwrap();
    let extra = &session.document().source().root.children[0].children[2].children[2];
    assert!(!extra.properties.contains_key("checked"));
    assert!(session.undo());
    assert_eq!(session.document().canonical_bytes(), set);

    session
        .apply(Edit::Remove {
            node: id("controls"),
        })
        .unwrap();
    assert_eq!(
        children(&session.document().source().root.children[0]),
        ["prompt", "username_input", "status_label"]
    );
    assert!(session.undo());
    assert_eq!(session.document().canonical_bytes(), set);
    assert!(session.redo());
    assert!(session.undo());
    let controls = &session.document().source().root.children[0].children[2];
    assert_eq!(
        controls.children[0].bindings["checked"].property,
        "remember"
    );
    assert_eq!(controls.children[1].events["clicked"].action, "connect");
    assert_eq!(
        controls.children[2].properties["checked"],
        PropertyValue::Bool(true)
    );
}

#[test]
fn duplicate_remaps_only_internal_labels_and_reuses_ids_on_redo() {
    let original = load(include_bytes!("fixtures/linked-subtree.tectui")).unwrap();
    let before = original.canonical_bytes().to_vec();
    let mut session = DocumentSession::new(original);
    let change = session
        .apply(Edit::Duplicate {
            node: id("template"),
            parent: id("form"),
            index: 2,
        })
        .unwrap();
    assert_eq!(change.created.len(), 4);
    assert_eq!(change.created.iter().collect::<BTreeSet<_>>().len(), 4);
    for original in [
        "window",
        "form",
        "outside",
        "template",
        "local",
        "local_input",
        "other_input",
        "observer",
    ] {
        assert!(!change.created.contains(&id(original)));
    }
    let form = &session.document().source().root.children[0];
    let copy = &form.children[2];
    assert_eq!(copy.id, change.created[0]);
    assert_eq!(copy.children[0].id, change.created[1]);
    assert_eq!(
        copy.children[1].properties["labelled_by"],
        PropertyValue::Text(change.created[1].as_str().into())
    );
    assert_eq!(
        copy.children[2].properties["labelled_by"],
        PropertyValue::Text("outside".into())
    );
    assert_eq!(
        form.children[3].properties["labelled_by"],
        PropertyValue::Text("local".into())
    );
    let after = session.document().canonical_bytes().to_vec();
    assert!(session.undo());
    assert_eq!(session.document().canonical_bytes(), before);
    assert!(session.redo());
    assert_eq!(session.document().canonical_bytes(), after);
    let other_copy = session
        .apply(Edit::Duplicate {
            node: id("template"),
            parent: id("form"),
            index: 3,
        })
        .unwrap();
    assert!(
        other_copy
            .created
            .iter()
            .all(|id| !change.created.contains(id))
    );
}

#[test]
fn invalid_local_operations_identify_the_operation_and_leave_no_history() {
    let mut session = session();
    let cases = [
        (
            property("prompt", "text", Some(PropertyValue::Bool(false))),
            "PROP_TYPE",
        ),
        (property("prompt", "missing", None), "PROP_UNKNOWN"),
        (rename("missing", "caption"), "EDIT_NODE_MISSING"),
        (
            Edit::RenameNode {
                node: id("prompt"),
                name: Some(" ".into()),
            },
            "DOC_NAME",
        ),
        (Edit::Remove { node: id("window") }, "EDIT_ROOT"),
        (
            Edit::Reorder {
                node: id("prompt"),
                index: 99,
            },
            "EDIT_INDEX",
        ),
        (
            Edit::Reparent {
                node: id("form"),
                parent: id("controls"),
                index: 0,
            },
            "EDIT_CYCLE",
        ),
        (
            Edit::Insert {
                parent: id("form"),
                index: 0,
                id: id("prompt"),
                widget_type: "Label".into(),
            },
            "DOC_DUPLICATE_ID",
        ),
        (
            Edit::RenameApplicationProperty {
                from: "username".into(),
                to: "remember".into(),
            },
            "EDIT_DECLARATION_EXISTS",
        ),
        (
            Edit::RenameAction {
                from: "missing".into(),
                to: "login".into(),
            },
            "EDIT_DECLARATION_MISSING",
        ),
    ];
    for (edit, code) in cases {
        let error = session
            .transact([rename("prompt", "Temporary"), edit])
            .unwrap_err();
        assert_eq!(error.operation, Some(1));
        assert_eq!(error.diagnostics[0].code, code);
        assert_eq!(session.document().canonical_bytes(), FORM);
        assert!(!session.can_undo());
        assert!(!session.can_redo());
    }
}

#[test]
fn reference_changes_require_explicit_repairs_and_have_stable_diagnostics() {
    let mut session = session();
    let failed = [
        Edit::ApplicationProperty {
            name: "username".into(),
            kind: None,
        },
        Edit::Action {
            name: "connect".into(),
            action: None,
        },
        Edit::Remove { node: id("prompt") },
    ];
    let error = session.transact(failed.clone()).unwrap_err();
    assert_eq!(error.operation, None);
    assert_eq!(
        error.diagnostics,
        session.transact(failed).unwrap_err().diagnostics
    );
    let codes: BTreeSet<_> = error
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code)
        .collect();
    assert_eq!(
        codes,
        BTreeSet::from([
            "ACTION_UNKNOWN",
            "BIND_PROPERTY_UNKNOWN",
            "PROP_LABEL_REFERENCE"
        ])
    );
    assert!(
        error
            .diagnostics
            .iter()
            .all(|d| d.node_id.is_some() && d.location.is_none())
    );
    assert_eq!(session.document().canonical_bytes(), FORM);
    assert!(!session.can_undo());

    let result = session
        .transact([
            Edit::Remove { node: id("prompt") },
            Edit::Insert {
                parent: id("controls"),
                index: 2,
                id: id("new_prompt"),
                widget_type: "Label".into(),
            },
            property(
                "new_prompt",
                "text",
                Some(PropertyValue::Text("Account".into())),
            ),
            property(
                "username_input",
                "labelled_by",
                Some(PropertyValue::Text("new_prompt".into())),
            ),
            Edit::RenameApplicationProperty {
                from: "username".into(),
                to: "account".into(),
            },
            Edit::RenameAction {
                from: "connect".into(),
                to: "login".into(),
            },
            Edit::Binding {
                node: id("username_input"),
                name: "value".into(),
                binding: Some(Binding {
                    property: "account".into(),
                    mode: BindingMode::TwoWay,
                }),
            },
            Edit::Event {
                node: id("connect_button"),
                name: "clicked".into(),
                mapping: Some(EventMapping {
                    action: "login".into(),
                    arguments: vec![Argument::Property("account".into())],
                }),
            },
        ])
        .unwrap();
    assert_eq!(result.created, [id("new_prompt")]);
    assert!(session.undo());
    assert_eq!(session.document().canonical_bytes(), FORM);
    assert!(session.redo());
    assert!(
        session
            .document()
            .source()
            .interface
            .properties
            .contains_key("account")
    );
    assert!(
        session
            .document()
            .source()
            .interface
            .actions
            .contains_key("login")
    );
}

#[test]
fn retyping_contract_and_changing_literal_binding_ownership_are_atomic() {
    let mut session = session();
    let change_type = Edit::ApplicationProperty {
        name: "username".into(),
        kind: Some(ValueType::Bool),
    };
    let error = session.apply(change_type.clone()).unwrap_err();
    let codes: BTreeSet<_> = error.diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(
        codes,
        BTreeSet::from(["ACTION_ARGUMENT_TYPE", "BIND_TYPE_MISMATCH"])
    );

    let change_signature = Edit::Action {
        name: "connect".into(),
        action: Some(Action {
            arguments: vec![ValueType::Bool],
        }),
    };
    assert_eq!(
        session
            .apply(change_signature.clone())
            .unwrap_err()
            .diagnostics[0]
            .code,
        "ACTION_ARGUMENT_TYPE"
    );
    session
        .transact([
            property(
                "username_input",
                "value",
                Some(PropertyValue::Text("Guest".into())),
            ),
            change_type,
            Edit::Binding {
                node: id("username_input"),
                name: "value".into(),
                binding: None,
            },
            change_signature,
        ])
        .unwrap();
    assert!(session.undo());
    assert_eq!(session.document().canonical_bytes(), FORM);
    assert!(session.redo());
    session
        .transact([
            Edit::Event {
                node: id("connect_button"),
                name: "clicked".into(),
                mapping: None,
            },
            Edit::Action {
                name: "connect".into(),
                action: None,
            },
            Edit::ApplicationProperty {
                name: "username".into(),
                kind: None,
            },
            Edit::ApplicationProperty {
                name: "profile".into(),
                kind: Some(ValueType::String),
            },
            Edit::Action {
                name: "confirm".into(),
                action: Some(Action {
                    arguments: Vec::new(),
                }),
            },
            Edit::Event {
                node: id("connect_button"),
                name: "clicked".into(),
                mapping: Some(EventMapping {
                    action: "confirm".into(),
                    arguments: Vec::new(),
                }),
            },
        ])
        .unwrap();
    assert!(
        !session
            .document()
            .source()
            .interface
            .actions
            .contains_key("connect")
    );
}

#[test]
fn failed_and_noop_edits_keep_redo_and_new_commits_discard_it() {
    let mut session = session();
    session.apply(rename("prompt", "First")).unwrap();
    assert!(session.undo());
    assert!(
        !session
            .apply(Edit::Reorder {
                node: id("prompt"),
                index: 0
            })
            .unwrap()
            .changed
    );
    assert!(
        !session
            .transact([
                rename("prompt", "Temporary"),
                Edit::RenameNode {
                    node: id("prompt"),
                    name: None
                },
            ])
            .unwrap()
            .changed
    );
    assert!(session.apply(Edit::Remove { node: id("prompt") }).is_err());
    assert!(session.can_redo());
    assert!(!session.can_undo());
    assert!(session.redo());
    assert!(session.undo());
    session.apply(rename("prompt", "Second")).unwrap();
    assert!(!session.can_redo());
}

#[test]
fn invalid_final_layout_and_child_policy_do_not_commit() {
    let mut session = session();
    let error = session
        .apply(Edit::Layout {
            node: id("prompt"),
            layout: Layout {
                min_width: Some(10),
                max_width: Some(5),
                ..Default::default()
            },
        })
        .unwrap_err();
    assert_eq!(error.diagnostics[0].code, "LAYOUT_RANGE");
    let error = session
        .apply(Edit::Reparent {
            node: id("prompt"),
            parent: id("window"),
            index: 1,
        })
        .unwrap_err();
    assert!(
        error
            .diagnostics
            .iter()
            .any(|d| d.code == "WIDGET_CHILD_TYPE")
    );
    assert_eq!(session.document().canonical_bytes(), FORM);
}

#[test]
fn limits_bound_transactions_and_history() {
    let mut session = session();
    let error = session
        .transact((0..=MAX_TRANSACTION_OPS).map(|i| rename("prompt", &format!("Name {i}"))))
        .unwrap_err();
    assert_eq!(error.operation, Some(MAX_TRANSACTION_OPS));
    assert_eq!(error.diagnostics[0].code, "EDIT_LIMIT");
    for index in 0..MAX_HISTORY_ENTRIES + 3 {
        session
            .apply(rename("prompt", &format!("Caption {index}")))
            .unwrap();
    }
    for _ in 0..MAX_HISTORY_ENTRIES {
        assert!(session.undo());
    }
    assert!(!session.undo());
    for _ in 0..MAX_HISTORY_ENTRIES {
        assert!(session.redo());
    }
    assert!(!session.redo());
}
