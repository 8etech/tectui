// SPDX-License-Identifier: MPL-2.0

use tectui_core::diagnostic::{Diagnostic, Severity, SourceLocation};
use tectui_core::model::{Alignment, Argument, BindingMode, PropertyValue, ValueType};
use tectui_core::{LoadError, load, parse, registry};

const FORM: &[u8] = include_bytes!("fixtures/connection-form.tectui");

fn structural(bytes: &[u8]) -> Diagnostic {
    match load(bytes).unwrap_err() {
        LoadError::Parse(diagnostic) => diagnostic,
        error => panic!("expected a structural error, got {error}"),
    }
}

fn semantic(bytes: &[u8]) -> Vec<Diagnostic> {
    match load(bytes).unwrap_err() {
        LoadError::Validation(diagnostics) => diagnostics,
        error => panic!("expected a validation error, got {error}"),
    }
}

fn doc(root: &str) -> String {
    format!(r#"{{"version":1,"name":"Test","root":{root}}}"#)
}

#[test]
fn connection_form_is_complete_and_canonical() {
    let validated = load(FORM).unwrap();
    let source = validated.source();
    assert_eq!(source.version, 1);
    assert_eq!(source.name, "Connection Form");
    assert_eq!(source.root.id.as_str(), "window");
    assert_eq!(source.interface.properties["username"], ValueType::String);
    assert_eq!(source.interface.properties["remember"], ValueType::Bool);
    assert_eq!(
        source.interface.actions["connect"].arguments,
        [ValueType::String]
    );
    let form = &source.root.children[0];
    assert_eq!(form.layout.align, Some(Alignment::Stretch));
    assert_eq!(
        form.children
            .iter()
            .map(|node| node.id.as_str())
            .collect::<Vec<_>>(),
        ["prompt", "username_input", "controls", "status_label"]
    );
    let input = &form.children[1];
    assert_eq!(input.bindings["value"].mode, BindingMode::TwoWay);
    assert_eq!(
        input.properties["labelled_by"],
        PropertyValue::Text("prompt".into())
    );
    let row = &form.children[2];
    assert_eq!(row.children[0].bindings["checked"].property, "remember");
    assert_eq!(row.children[1].events["clicked"].action, "connect");
    assert_eq!(
        row.children[1].events["clicked"].arguments,
        [Argument::Property("username".into())]
    );
    assert_eq!(form.children[3].bindings["text"].mode, BindingMode::OneWay);
    assert_eq!(validated.canonical_bytes(), FORM);
    let round_trip = load(validated.canonical_bytes()).unwrap();
    assert_eq!(round_trip.source(), source);
    assert_eq!(round_trip.canonical_bytes(), FORM);
}

#[test]
fn extension_payloads_and_relative_references_survive_completion() {
    let source = include_bytes!("fixtures/extensions-source.tectui");
    let golden = include_bytes!("fixtures/extensions-canonical.tectui");
    let valid = load(source).unwrap();
    assert_eq!(valid.source().resources["icon"].path, "assets/icon.png");
    let extension = &valid.source().extensions["org.example"];
    assert!(!extension.required);
    assert_eq!(
        extension.data["a"].as_number().unwrap().as_str(),
        "123456789012345678901234567890"
    );
    assert!(extension.data["$serde_json::private::Number"].is_object());
    assert_eq!(valid.canonical_bytes(), golden);
    let again = load(golden).unwrap();
    assert_eq!(valid.source(), again.source());
    assert_eq!(again.canonical_bytes(), golden);
}

#[test]
fn input_key_permutations_canonicalize_but_child_order_remains_authored() {
    let fields = [
        r#""version":1"#,
        r#""name":"Reordered""#,
        r#""root":{"type":"Window","id":"w","children":[{"id":"r","type":"Row","children":[{"type":"Label","id":"z"},{"type":"Label","id":"a"}]}]}"#,
    ];
    let mut canonical = None;
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let input = format!("{{{}}}", order.map(|index| fields[index]).join(","));
        let document = load(input.as_bytes()).unwrap();
        let children = &document.source().root.children[0].children;
        assert_eq!(children[0].id.as_str(), "z");
        assert_eq!(children[1].id.as_str(), "a");
        let expected = canonical.get_or_insert_with(|| document.canonical_bytes().to_vec());
        assert_eq!(document.canonical_bytes(), expected.as_slice());
    }
}

#[test]
fn changing_a_display_name_preserves_identity_and_the_label_association() {
    let source = std::str::from_utf8(FORM).unwrap().replace(
        r#""id": "prompt","#,
        r#""name": "Renamed", "id": "prompt","#,
    );
    let valid = load(source.as_bytes()).unwrap();
    let children = &valid.source().root.children[0].children;
    assert_eq!(children[0].id.as_str(), "prompt");
    assert_eq!(children[0].name.as_deref(), Some("Renamed"));
    assert_eq!(
        children[1].properties["labelled_by"],
        PropertyValue::Text("prompt".into())
    );
}

#[test]
fn source_errors_have_stable_diagnostics() {
    let duplicate = structural(include_bytes!("fixtures/invalid-duplicates.tectui"));
    assert_eq!(duplicate.code, "DOC_DUPLICATE_KEY");
    assert_eq!(duplicate.path, "/extensions/org.example/data/a~1b~0");
    assert_eq!(
        duplicate.location,
        Some(SourceLocation { line: 9, column: 9 })
    );
    assert_eq!(
        structural(br#"{"version":1,"version":2}"#).code,
        "DOC_DUPLICATE_KEY"
    );
    let utf8 = structural(include_bytes!("fixtures/invalid-utf8.bin"));
    assert_eq!(utf8.code, "DOC_UTF8");
    assert_eq!(utf8.location, Some(SourceLocation { line: 2, column: 2 }));
    let version = structural(include_bytes!("fixtures/invalid-version.tectui"));
    assert_eq!(version.code, "DOC_VERSION_UNSUPPORTED");
    assert_eq!(version.path, "/version");
    assert_eq!(
        structural(br#"{"version":12345678901234567890}"#).code,
        "DOC_VERSION_UNSUPPORTED"
    );
    assert_eq!(
        structural(br#"{"version":-1}"#).code,
        "DOC_VERSION_UNSUPPORTED"
    );
    assert_eq!(structural(br#"{"version":"1"}"#).code, "DOC_SCHEMA");
}

#[test]
fn rejects_unknown_fields_and_untyped_shapes() {
    for bytes in [
        &br#"{"version":1,"name":"x","root":{"type":"Window","id":"w","runtime_state":{}}}"#[..],
        br#"{"version":1,"name":"x","root":{"type":"Window","id":"w","layout":{"absolute":0}}}"#,
    ] {
        assert_eq!(structural(bytes).code, "DOC_UNKNOWN_FIELD");
    }
    for root in [
        r#"["w","Window"]"#,
        r#"{"id":"w","type":"Window","layout":[]}"#,
        r#"{"id":"w","type":"Window","name":null}"#,
        r#"{"id":"w","type":"Window","layout":{"min_width":null}}"#,
        r#"{"id":"w","type":"Window","layout":{"max_height":2.2}}"#,
        r#"{"id":"w","type":"Window","layout":{"align":{"start":null}}}"#,
        r#"{"id":"w","type":"Window","properties":{"width":[]}}"#,
        r#"{"id":"w","type":"Window","bindings":{"title":["x"]}}"#,
        r#"{"id":"w","type":"Window","bindings":{"title":{"property":"x","mode":{"one_way":null}}}}"#,
    ] {
        assert_eq!(
            structural(doc(root).as_bytes()).code,
            "DOC_SCHEMA",
            "{root}"
        );
    }
    assert_eq!(
        structural(br#"[1,"test",{}, {}, {"id":"w","type":"Window"}]"#).code,
        "DOC_SCHEMA"
    );
    for interface in [
        r#"{"properties":{"name":{"string":null}}}"#,
        r#"{"actions":{"start":{"arguments":[{"bool":null}]}}}"#,
    ] {
        let input = format!(
            r#"{{"version":1,"name":"x","interface":{interface},"root":{{"id":"w","type":"Window"}}}}"#
        );
        assert_eq!(structural(input.as_bytes()).code, "DOC_SCHEMA");
    }
}

#[test]
fn semantic_errors_have_ordered_paths_and_source_locations() {
    let input = include_bytes!("fixtures/invalid-semantic.tectui");
    assert_eq!(parse(input).unwrap().source().root.id.as_str(), "main");
    let errors = semantic(input);
    assert_eq!(semantic(input), errors);
    assert!(
        errors
            .windows(2)
            .all(|pair| (&pair[0].path, pair[0].code) <= (&pair[1].path, pair[1].code))
    );
    for code in [
        "ACTION_ARGUMENT_COUNT",
        "ACTION_ARGUMENT_REFERENCE",
        "ACTION_ARGUMENT_TYPE",
        "BIND_DIRECTION",
        "BIND_LITERAL_CONFLICT",
        "BIND_PROPERTY_UNKNOWN",
        "BIND_TYPE_MISMATCH",
        "DOC_DUPLICATE_ID",
        "EXTENSION_REQUIRED",
        "LAYOUT_RANGE",
        "PROP_TYPE",
        "PROP_UNKNOWN",
        "PROP_LABEL_REFERENCE",
        "RESOURCE_PATH_UNSAFE",
        "RESOURCE_UNKNOWN",
        "WIDGET_CHILD_COUNT",
        "WIDGET_CHILD_TYPE",
        "WIDGET_UNKNOWN",
    ] {
        assert!(
            errors.iter().any(|diagnostic| diagnostic.code == code),
            "{code}: {errors:#?}"
        );
    }
    let duplicate = errors
        .iter()
        .find(|error| error.code == "DOC_DUPLICATE_ID")
        .unwrap();
    assert_eq!(duplicate.node_id.as_ref().unwrap().as_str(), "form");
    assert_eq!(duplicate.path, "/root/children/0/children/0/id");
    assert!(duplicate.location.is_some());
    assert_eq!(duplicate.severity, Severity::Error);
}

#[test]
fn registry_validates_event_sources_and_binding_rules() {
    let input = r#"{
        "version":1,"name":"Event fixture",
        "interface":{"actions":{"update":{"arguments":["string"]}}},
        "root":{"id":"w","type":"Window","children":[{"id":"r","type":"Row","children":[
            {"id":"t","type":"TextInput","events":{"changed":{"action":"update","arguments":[{"event":"value"}]}}}
        ]}]}
    }"#;
    load(input.as_bytes()).unwrap();
    let cases = [
        (
            input.replace(r#""action":"update""#, r#""action":"missing""#),
            "ACTION_UNKNOWN",
        ),
        (
            input.replace(r#""event":"value""#, r#""event":"other""#),
            "ACTION_ARGUMENT_REFERENCE",
        ),
        (
            input.replace(r#"["string"]"#, r#"["bool"]"#),
            "ACTION_ARGUMENT_TYPE",
        ),
        (
            input.replace(r#""changed":"#, r#""clicked":"#),
            "EVENT_UNKNOWN",
        ),
        (
            doc(r#"{"id":"w","type":"Window","bindings":{"width":{"property":"unknown"}}}"#),
            "BIND_DIRECTION",
        ),
        (doc(r#"{"id":"w","type":"Label"}"#), "WIDGET_ROOT"),
    ];
    for (input, expected) in cases {
        assert!(
            semantic(input.as_bytes())
                .iter()
                .any(|error| error.code == expected)
        );
    }
    let edit = registry::widget("TextInput").unwrap();
    assert!(
        edit.property("value")
            .unwrap()
            .binding
            .allows(BindingMode::TwoWay)
    );
    assert!(
        !edit
            .property("placeholder")
            .unwrap()
            .binding
            .allows(BindingMode::TwoWay)
    );
    assert_eq!(
        edit.event("changed").unwrap().fields[0].kind,
        ValueType::String
    );
    assert_eq!(registry::BUILT_INS.len(), 7);
}

#[test]
fn rejects_malformed_inputs_and_truncations() {
    for input in [
        "",
        "[null,]",
        "{ } junk",
        "{\"bad\": \"\\uD800\"}",
        "truefalse",
        "1e+",
        "{\"n\":01}",
        "{\"x\":false,}",
        "{\"🦀\":é}",
    ] {
        assert!(load(input.as_bytes()).is_err(), "{input}");
    }
    for end in 0..FORM.len() - 1 {
        assert!(load(&FORM[..end]).is_err(), "truncated at {end}");
    }
}

#[test]
fn enforces_limits_on_source_tree_and_canonical_output() {
    use tectui_core::{
        MAX_DOCUMENT_BYTES, MAX_JSON_DEPTH, MAX_JSON_VALUES, MAX_KEY_BYTES, MAX_NODES,
        MAX_POINTER_BYTES, MAX_STRING_BYTES,
    };
    assert_eq!(
        structural(&vec![b' '; MAX_DOCUMENT_BYTES + 1]).code,
        "DOC_LIMIT"
    );
    let deep = format!(
        "{}null{}",
        "[".repeat(MAX_JSON_DEPTH + 1),
        "]".repeat(MAX_JSON_DEPTH + 1)
    );
    assert_eq!(structural(deep.as_bytes()).code, "DOC_LIMIT");
    let many = format!("[{}0]", "0,".repeat(MAX_JSON_VALUES));
    assert_eq!(structural(many.as_bytes()).code, "DOC_LIMIT");
    let long = format!("\"{}\"", "x".repeat(MAX_STRING_BYTES + 1));
    assert_eq!(structural(long.as_bytes()).code, "DOC_LIMIT");
    let key = format!("{{\"{}\":1}}", "x".repeat(MAX_KEY_BYTES + 1));
    assert_eq!(structural(key.as_bytes()).code, "DOC_LIMIT");
    let parent = format!("{{\"{}\":", "/".repeat(MAX_KEY_BYTES));
    let levels = MAX_POINTER_BYTES / (MAX_KEY_BYTES * 2 + 1) + 1;
    let input = format!("{}0{}", parent.repeat(levels), "}".repeat(levels));
    assert!(
        structural(input.as_bytes())
            .message
            .contains("JSON pointer")
    );

    let nodes = (0..MAX_NODES)
        .map(|i| format!(r#"{{"id":"n{i}","type":"Label"}}"#))
        .collect::<Vec<_>>()
        .join(",");
    let input = doc(&format!(
        r#"{{"id":"w","type":"Window","children":[{{"id":"r","type":"Row","children":[{nodes}]}}]}}"#
    ));
    assert!(
        semantic(input.as_bytes())
            .iter()
            .any(|error| error.code == "DOC_LIMIT")
    );

    let payload = format!(
        "{}[{}0]{}",
        "[".repeat(40),
        "0,".repeat(15_000),
        "]".repeat(40)
    );
    let input = format!(
        r#"{{"version":1,"name":"Wide","root":{{"id":"w","type":"Window"}},"extensions":{{"org.example":{{"data":{payload}}}}}}}"#
    );
    assert!(input.len() < MAX_DOCUMENT_BYTES);
    assert_eq!(semantic(input.as_bytes())[0].code, "DOC_LIMIT");
}

#[test]
fn checks_declared_arity_and_resources_without_opening_files() {
    let valid = br#"{"version":1,"name":"Asset","resources":{"icon":{"path":"assets/nonexistent-for-test.png"}},"root":{"id":"w","type":"Window","properties":{"icon":"icon"}}}"#;
    load(valid).unwrap();
    let types = format!(
        "{}\"string\"",
        "\"string\",".repeat(tectui_core::MAX_ACTION_ARGUMENTS)
    );
    let invalid = format!(
        r#"{{"version":1,"name":"Action","interface":{{"actions":{{"submit":{{"arguments":[{types}]}}}}}},"root":{{"id":"w","type":"Window"}}}}"#
    );
    let diagnostics = semantic(invalid.as_bytes());
    assert_eq!(diagnostics[0].code, "DOC_LIMIT");
    assert_eq!(diagnostics[0].path, "/interface/actions/submit/arguments");
}
