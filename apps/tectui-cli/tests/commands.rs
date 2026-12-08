use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

use serde_json::Value;
use tectui_core::load;

const FORM: &[u8] =
    include_bytes!("../../../crates/tectui-core/tests/fixtures/connection-form.tectui");
const EXTENSIONS: &[u8] =
    include_bytes!("../../../crates/tectui-core/tests/fixtures/extensions-source.tectui");
const INVALID: &[u8] =
    include_bytes!("../../../crates/tectui-core/tests/fixtures/invalid-semantic.tectui");

fn cli(directory: &Path) -> Command {
    let mut process = Command::new(env!("CARGO_BIN_EXE_tectui"));
    process.current_dir(directory);
    process
}

fn run(directory: &Path, args: &[&str]) -> Output {
    cli(directory).args(args).output().unwrap()
}

fn expect_exit(output: &Output, code: i32) {
    assert_eq!(
        output.status.code(),
        Some(code),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

fn json(output: &Output, code: i32, command: &str, status: &str) -> Value {
    expect_exit(output, code);
    assert!(output.stderr.is_empty());
    assert_eq!(output.stdout.last(), Some(&b'\n'));
    let record: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(record["schema_version"], 1);
    assert_eq!(record["command"], command);
    assert_eq!(record["status"], status);
    record
}

#[test]
fn creates_canonical_source_that_can_be_validated_and_inspected() {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path();
    let output = run(folder, &["new", "Ébauche 1.tectui"]);
    expect_exit(&output, 0);
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "Created Ébauche 1.tectui\n"
    );
    let path = folder.join("Ébauche 1.tectui");
    let bytes = fs::read(&path).unwrap();
    let source = load(&bytes).unwrap();
    assert_eq!(bytes, source.canonical_bytes());
    assert_eq!(source.source().root.id.as_str(), "root");

    let inspected = json(
        &run(folder, &["inspect", "Ébauche 1.tectui", "--json"]),
        0,
        "inspect",
        "ok",
    );
    assert_eq!(inspected["document"]["root"]["id"], "root");
    assert!(inspected["document"]["root"].get("properties").is_none());
    let validated = json(
        &run(folder, &["validate", "Ébauche 1.tectui", "--json"]),
        0,
        "validate",
        "ok",
    );
    assert_eq!(validated["document_format_version"], 1);
    assert_eq!(validated["diagnostics"], serde_json::json!([]));
    assert!(validated.get("document").is_none());
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(fs::read_dir(folder).unwrap().count(), 1);
}

#[test]
fn existing_entry_is_an_operation_failure_and_remains_untouched() {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path();
    let path = folder.join("form.tectui");
    fs::write(&path, FORM).unwrap();
    let output = run(folder, &["new", "form.tectui"]);
    expect_exit(&output, 1);
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("FILE_CONFLICT") && stderr.contains("destination exists"));
    assert_eq!(fs::read(path).unwrap(), FORM);
    assert_eq!(fs::read_dir(folder).unwrap().count(), 1);
}

#[test]
fn bad_creation_paths_are_io_errors_without_partial_output_files() {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path();
    for (file, expected) in [("", "FILE_PATH"), ("missing/new.tectui", "FILE_IO")] {
        let output = run(folder, &["new", file]);
        expect_exit(&output, 3);
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8(output.stderr).unwrap().contains(expected));
    }
    assert_eq!(fs::read_dir(folder).unwrap().count(), 0);
}

#[test]
fn inspection_exposes_authored_hierarchy_and_contract_in_both_modes() {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path();
    let path = folder.join("form.tectui");
    fs::write(&path, FORM).unwrap();
    let output = run(folder, &["inspect", "form.tectui", "--json"]);
    let record = json(&output, 0, "inspect", "ok");
    assert_eq!(
        output.stdout,
        run(folder, &["inspect", "--json", "form.tectui"]).stdout
    );
    let document = &record["document"];
    assert_eq!(record["document_format_version"], 1);
    assert_eq!(record["file"], "form.tectui");
    assert_eq!(*document, serde_json::from_slice::<Value>(FORM).unwrap());
    assert_eq!(document["root"]["id"], "window");
    let children = document["root"]["children"][0]["children"]
        .as_array()
        .unwrap();
    let ids: Vec<_> = children
        .iter()
        .map(|child| child["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        ["prompt", "username_input", "controls", "status_label"]
    );
    assert_eq!(
        document["interface"]["actions"]["connect"]["arguments"][0],
        "string"
    );
    assert_eq!(children[1]["bindings"]["value"]["mode"], "two_way");
    assert_eq!(
        children[2]["children"][1]["events"]["clicked"]["action"],
        "connect"
    );

    let human = run(folder, &["inspect", "form.tectui"]);
    expect_exit(&human, 0);
    assert!(human.stderr.is_empty());
    assert_eq!(
        human.stdout,
        [b"Validated TectUI source\n".as_slice(), FORM].concat()
    );
    let validation = run(folder, &["validate", "form.tectui"]);
    expect_exit(&validation, 0);
    assert_eq!(
        validation.stdout,
        b"Valid TectUI source (format version 1)\n"
    );
    assert!(validation.stderr.is_empty());
    assert_eq!(fs::read(path).unwrap(), FORM);
}

#[test]
fn read_commands_preserve_noncanonical_readonly_source_and_optional_extensions() {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path();
    let path = folder.join("extensions.tectui");
    fs::write(&path, EXTENSIONS).unwrap();
    let original = fs::metadata(&path).unwrap().permissions();
    let mut read_only = original.clone();
    read_only.set_readonly(true);
    fs::set_permissions(&path, read_only).unwrap();
    let inspected = run(folder, &["inspect", "extensions.tectui", "--json"]);
    let validated = run(folder, &["validate", "extensions.tectui", "--json"]);
    let unchanged = fs::read(&path).unwrap();
    let still_readonly = fs::metadata(&path).unwrap().permissions().readonly();
    fs::set_permissions(&path, original).unwrap();

    expect_exit(&inspected, 0);
    assert!(inspected.stderr.is_empty());
    // Decode the embedded V1 document with the core. serde_json::Value's
    // arbitrary-precision visitor reserves a key this fixture intentionally uses.
    let record: std::collections::BTreeMap<String, &serde_json::value::RawValue> =
        serde_json::from_slice(&inspected.stdout).unwrap();
    assert_eq!(record["schema_version"].get(), "1");
    assert_eq!(record["status"].get(), "\"ok\"");
    let nested = load(record["document"].get().as_bytes()).unwrap();
    let extension = &nested.source().extensions["org.example"];
    assert_eq!(extension.data["z"], serde_json::json!([3, null, true]));
    assert_eq!(
        extension.data["a"].to_string(),
        "123456789012345678901234567890"
    );
    assert!(extension.data["$serde_json::private::Number"]["value"].is_number());
    assert_eq!(nested.source().resources["icon"].path, "assets/icon.png");
    assert!(!record["document"].get().contains("\"children\""));
    json(&validated, 0, "validate", "ok");
    assert_eq!(unchanged, EXTENSIONS);
    assert!(still_readonly);
    assert!(!folder.join("assets").exists());
}

#[test]
fn structural_errors_have_machine_codes_and_never_rewrite_the_input() {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path();
    let cases = [
        ("malformed", b"{".as_slice(), "DOC_JSON"),
        (
            "invalid-utf8",
            include_bytes!("../../../crates/tectui-core/tests/fixtures/invalid-utf8.bin")
                .as_slice(),
            "DOC_UTF8",
        ),
        (
            "duplicates",
            include_bytes!("../../../crates/tectui-core/tests/fixtures/invalid-duplicates.tectui")
                .as_slice(),
            "DOC_DUPLICATE_KEY",
        ),
        (
            "unknown-version",
            include_bytes!("../../../crates/tectui-core/tests/fixtures/invalid-version.tectui")
                .as_slice(),
            "DOC_VERSION_UNSUPPORTED",
        ),
    ];
    for (name, bytes, code) in cases {
        fs::write(folder.join(name), bytes).unwrap();
        for command in ["inspect", "validate"] {
            let output = run(folder, &[command, name, "--json"]);
            let record = json(&output, 1, command, "invalid_document");
            assert!(record["document_format_version"].is_null());
            assert!(record.get("document").is_none());
            assert_eq!(record["diagnostics"].as_array().unwrap().len(), 1);
            assert_eq!(record["diagnostics"][0]["code"], code);
            assert_eq!(record["diagnostics"][0]["severity"], "error");
            assert!(record["diagnostics"][0]["path"].is_string());
            assert_eq!(fs::read(folder.join(name)).unwrap(), bytes);
        }
    }
}

#[test]
fn semantic_errors_expose_ordered_paths_codes_node_ids_and_locations() {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path();
    fs::write(folder.join("invalid.tectui"), INVALID).unwrap();
    let output = run(folder, &["validate", "invalid.tectui", "--json"]);
    let record = json(&output, 1, "validate", "invalid_document");
    assert_eq!(
        output.stdout,
        run(folder, &["validate", "invalid.tectui", "--json"]).stdout
    );
    let all = record["diagnostics"].as_array().unwrap();
    for code in [
        "DOC_DUPLICATE_ID",
        "WIDGET_UNKNOWN",
        "PROP_UNKNOWN",
        "PROP_TYPE",
        "BIND_PROPERTY_UNKNOWN",
        "ACTION_ARGUMENT_COUNT",
        "ACTION_ARGUMENT_TYPE",
        "ACTION_ARGUMENT_REFERENCE",
        "EXTENSION_REQUIRED",
        "RESOURCE_PATH_UNSAFE",
    ] {
        assert!(
            all.iter().any(|diagnostic| diagnostic["code"] == code),
            "{code}"
        );
    }
    let keys: Vec<_> = all
        .iter()
        .map(|item| {
            (
                item["path"].as_str().unwrap(),
                item["code"].as_str().unwrap(),
            )
        })
        .collect();
    assert!(keys.is_sorted());
    let binding = all
        .iter()
        .find(|item| item["code"] == "BIND_PROPERTY_UNKNOWN")
        .unwrap();
    assert_eq!(binding["node_id"], "check");
    assert!(binding["location"]["line"].as_u64().unwrap() > 0);
    assert!(binding["location"]["column"].as_u64().unwrap() > 0);
    let human = run(folder, &["validate", "invalid.tectui"]);
    expect_exit(&human, 1);
    assert!(human.stdout.is_empty());
    assert!(
        String::from_utf8(human.stderr)
            .unwrap()
            .contains("BIND_PROPERTY_UNKNOWN")
    );
    assert_eq!(fs::read(folder.join("invalid.tectui")).unwrap(), INVALID);
}

#[test]
fn missing_sources_return_one_json_io_result_or_a_human_stderr_diagnostic() {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path();
    for command in ["inspect", "validate"] {
        let output = run(folder, &[command, "missing.tectui", "--json"]);
        let record = json(&output, 3, command, "io_error");
        let diagnostic = &record["diagnostics"][0];
        assert_eq!(diagnostic["code"], "FILE_IO");
        assert!(
            diagnostic["message"]
                .as_str()
                .unwrap()
                .contains("missing.tectui")
        );
        assert!(
            diagnostic["node_id"].is_null()
                && diagnostic["path"].is_null()
                && diagnostic["location"].is_null()
        );
        let human = run(folder, &[command, "missing.tectui"]);
        expect_exit(&human, 3);
        assert!(human.stdout.is_empty());
        assert!(String::from_utf8(human.stderr).unwrap().contains("FILE_IO"));
    }
}

#[test]
fn malformed_invocations_report_usage_with_no_json_stdout() {
    let directory = tempfile::tempdir().unwrap();
    for args in [
        [].as_slice(),
        &["inspect"],
        &["validate", "--json"],
        &["new", "file", "--json"],
        &["inspect", "file", "--json", "--json"],
        &["schema", "--json"],
        &["inspect", "first", "second"],
        &["validate", "--bogus", "file"],
    ] {
        let output = run(directory.path(), args);
        expect_exit(&output, 2);
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8(output.stderr).unwrap().contains("Usage:"));
    }
}

#[test]
fn help_version_and_literal_dash_filenames_work_as_documented() {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path();
    let help = run(folder, &["--help"]);
    expect_exit(&help, 0);
    assert!(help.stderr.is_empty());
    let help = String::from_utf8(help.stdout).unwrap();
    for usage in [
        "tectui new FILE",
        "tectui inspect FILE [--json]",
        "tectui validate FILE [--json]",
    ] {
        assert!(help.contains(usage));
    }
    let version = run(folder, &["--version"]);
    expect_exit(&version, 0);
    assert!(version.stderr.is_empty());
    assert_eq!(
        String::from_utf8(version.stdout).unwrap(),
        format!("tectui {}\n", env!("CARGO_PKG_VERSION"))
    );
    expect_exit(&run(folder, &["new", "--", "-form.tectui"]), 0);
    let output = run(folder, &["validate", "--json", "--", "-form.tectui"]);
    json(&output, 0, "validate", "ok");
}

#[cfg(windows)]
#[test]
fn windows_exclusive_file_handle_reports_an_io_failure() {
    use std::os::windows::fs::OpenOptionsExt;
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path();
    let path = folder.join("locked.tectui");
    fs::write(&path, FORM).unwrap();
    let blocker = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&path)
        .unwrap();
    let result = json(
        &run(folder, &["validate", "locked.tectui", "--json"]),
        3,
        "validate",
        "io_error",
    );
    assert_eq!(result["diagnostics"][0]["code"], "FILE_IO");
    drop(blocker);
    assert_eq!(fs::read(path).unwrap(), FORM);
}

#[cfg(unix)]
#[test]
fn unix_permission_errors_follow_effective_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path();
    let path = folder.join("restricted.tectui");
    fs::write(&path, FORM).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    let readable = fs::File::open(&path).is_ok();
    let reader = run(folder, &["validate", "restricted.tectui", "--json"]);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    if readable {
        // A privileged test runner can read despite mode 000.
        json(&reader, 0, "validate", "ok");
    } else {
        let result = json(&reader, 3, "validate", "io_error");
        assert_eq!(result["diagnostics"][0]["code"], "FILE_IO");
    }

    fs::create_dir(folder.join("protected")).unwrap();
    fs::set_permissions(folder.join("protected"), fs::Permissions::from_mode(0o500)).unwrap();
    let probe = folder.join("protected/probe");
    let writable = fs::File::options()
        .write(true)
        .create_new(true)
        .open(&probe)
        .is_ok();
    if writable {
        fs::remove_file(probe).unwrap();
    }
    let result = run(folder, &["new", "protected/new.tectui"]);
    fs::set_permissions(folder.join("protected"), fs::Permissions::from_mode(0o700)).unwrap();
    if writable {
        expect_exit(&result, 0);
    } else {
        expect_exit(&result, 3);
        assert!(
            String::from_utf8(result.stderr)
                .unwrap()
                .contains("FILE_IO")
        );
        assert_eq!(fs::read_dir(folder.join("protected")).unwrap().count(), 0);
    }
    assert_eq!(fs::read(path).unwrap(), FORM);
}
