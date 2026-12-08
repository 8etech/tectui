// SPDX-License-Identifier: MPL-2.0
#![cfg(feature = "editing")]

use std::{fs, path::Path};

use tectui_core::{
    edit::{Conflict, DocumentSession, Edit, SaveError},
    load,
    model::NodeId,
};

const FORM: &[u8] = include_bytes!("fixtures/connection-form.tectui");

fn rename(session: &mut DocumentSession, name: &str) {
    session
        .apply(Edit::RenameNode {
            node: NodeId::new("prompt").unwrap(),
            name: Some(name.into()),
        })
        .unwrap();
}

fn expect_conflict(error: SaveError, expected: Conflict) {
    assert_eq!(error.code(), "FILE_CONFLICT");
    match error {
        SaveError::Conflict { reason, .. } => assert_eq!(reason, expected),
        other => panic!("expected conflict, got {other:?}"),
    }
}

fn assert_no_staged_files(directory: &Path) {
    for entry in fs::read_dir(directory).unwrap() {
        assert!(
            !entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".tectui-save-")
        );
    }
}

#[test]
fn save_replaces_the_file_and_reopen_preserves_the_canonical_document() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("form.tectui");
    fs::write(&path, FORM).unwrap();
    let mut session = DocumentSession::open(&path).unwrap();
    assert!(!session.is_dirty());
    #[cfg(unix)]
    let mut old_file = fs::File::open(&path).unwrap();
    rename(&mut session, "Account");
    session.save().unwrap();
    #[cfg(unix)]
    {
        use std::io::Read;
        let mut old_bytes = Vec::new();
        old_file.read_to_end(&mut old_bytes).unwrap();
        assert_eq!(old_bytes, FORM);
    }
    assert!(!session.is_dirty());
    let reopened = DocumentSession::open(&path).unwrap();
    assert_eq!(
        reopened.document().canonical_bytes(),
        session.document().canonical_bytes()
    );
    assert_eq!(
        fs::read(&path).unwrap(),
        session.document().canonical_bytes()
    );
    assert_eq!(
        reopened.document().source().root.children[0].children[0]
            .id
            .as_str(),
        "prompt"
    );
    assert_no_staged_files(directory.path());
}

#[test]
fn clean_save_compares_raw_baseline_and_leaves_canonical_bytes_alone() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("form.tectui");
    let noncanonical = [&b"   "[..], FORM].concat();
    fs::write(&path, &noncanonical).unwrap();
    let mut session = DocumentSession::open(&path).unwrap();
    assert!(!session.is_dirty());
    session.save().unwrap();
    assert_eq!(fs::read(&path).unwrap(), FORM);
    let before = fs::metadata(&path).unwrap().modified().unwrap();
    session.save().unwrap();
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), before);
    assert_eq!(fs::read(&path).unwrap(), FORM);
    assert!(!session.can_undo());
    // An external formatting-only change still conflicts on a clean save.
    fs::write(&path, &noncanonical).unwrap();
    expect_conflict(session.save().unwrap_err(), Conflict::Changed);
    assert!(!session.is_dirty());
    assert_eq!(fs::read(&path).unwrap(), noncanonical);
    assert_no_staged_files(directory.path());
}

#[test]
fn save_as_is_create_only_and_updates_path_and_saved_state_on_success() {
    let directory = tempfile::tempdir().unwrap();
    let first = directory.path().join("first.tectui");
    let second = directory.path().join("second.tectui");
    let mut session = DocumentSession::new(load(FORM).unwrap());
    assert!(session.is_dirty());
    assert!(matches!(session.save().unwrap_err(), SaveError::NoSource));
    session.save_as(&first).unwrap();
    assert_eq!(
        session.source_path(),
        Some(first.canonicalize().unwrap().as_path())
    );
    assert!(!session.is_dirty());
    rename(&mut session, "Local");
    expect_conflict(
        session.save_as(&first).unwrap_err(),
        Conflict::DestinationExists,
    );
    assert!(session.is_dirty());
    assert!(session.can_undo());
    assert_eq!(fs::read(&first).unwrap(), FORM);

    session.save_as(&second).unwrap();
    assert_eq!(
        session.source_path(),
        Some(second.canonicalize().unwrap().as_path())
    );
    assert_eq!(fs::read(&first).unwrap(), FORM);
    assert_eq!(
        fs::read(&second).unwrap(),
        session.document().canonical_bytes()
    );
    assert!(!session.is_dirty());
    assert!(session.undo());
    assert!(session.is_dirty());
    assert!(session.redo());
    assert!(!session.is_dirty());
    assert_no_staged_files(directory.path());
}

#[test]
fn dirty_state_tracks_saved_content_through_undo_redo_and_branching() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("form.tectui");
    fs::write(&path, FORM).unwrap();
    let mut session = DocumentSession::open(&path).unwrap();
    rename(&mut session, "First");
    assert!(session.is_dirty());
    assert!(session.undo());
    assert!(!session.is_dirty());
    assert!(session.redo());
    assert!(session.is_dirty());
    session.save().unwrap();
    assert!(!session.is_dirty());
    assert!(session.undo());
    rename(&mut session, "First");
    assert!(!session.is_dirty());
    assert!(!session.can_redo());
    let erroneous = Edit::Remove {
        node: NodeId::new("prompt").unwrap(),
    };
    assert!(session.apply(erroneous).is_err());
    assert!(!session.is_dirty());
}

#[test]
fn external_modify_remove_and_replace_keep_content_history_and_dirty_state() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("form.tectui");
    fs::write(&path, FORM).unwrap();
    let mut session = DocumentSession::open(&path).unwrap();
    rename(&mut session, "First");
    rename(&mut session, "Second");
    assert!(session.undo());
    let pending = session.document().canonical_bytes().to_vec();

    let external = [&b" "[..], FORM].concat();
    fs::write(&path, &external).unwrap();
    expect_conflict(session.save().unwrap_err(), Conflict::Changed);
    assert_eq!(fs::read(&path).unwrap(), external);

    fs::remove_file(&path).unwrap();
    expect_conflict(session.save().unwrap_err(), Conflict::Removed);
    assert!(!path.exists());

    let replacement = directory.path().join("replacement");
    fs::write(&replacement, &external).unwrap();
    fs::rename(replacement, &path).unwrap();
    expect_conflict(session.save().unwrap_err(), Conflict::Changed);
    assert_eq!(fs::read(&path).unwrap(), external);

    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    expect_conflict(session.save().unwrap_err(), Conflict::ReplacedWithNonFile);
    assert!(path.is_dir());
    assert_eq!(session.document().canonical_bytes(), pending);
    assert!(session.is_dirty());
    assert!(session.can_undo());
    assert!(session.can_redo());
    assert_no_staged_files(directory.path());

    let copy = directory.path().join("recovered.tectui");
    session.save_as(&copy).unwrap();
    assert_eq!(fs::read(copy).unwrap(), pending);
    assert!(!session.is_dirty());
    assert!(session.can_redo());
}

#[test]
fn failed_saves_preserve_a_readonly_source_and_the_session() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("form.tectui");
    fs::write(&path, FORM).unwrap();
    let original = fs::metadata(&path).unwrap().permissions();
    let mut readonly = original.clone();
    readonly.set_readonly(true);
    fs::set_permissions(&path, readonly).unwrap();
    let mut session = DocumentSession::open(&path).unwrap();
    rename(&mut session, "Local");
    let attempted = session.save();
    fs::set_permissions(&path, original).unwrap();
    assert!(matches!(
        attempted.unwrap_err(),
        SaveError::Io {
            operation: "replace",
            ..
        }
    ));
    assert!(matches!(
        session
            .save_as(directory.path().join("missing").join("copy.tectui"))
            .unwrap_err(),
        SaveError::Io { .. }
    ));
    assert_eq!(
        session.source_path(),
        Some(path.canonicalize().unwrap().as_path())
    );
    assert_eq!(fs::read(&path).unwrap(), FORM);
    assert!(session.is_dirty());
    assert!(session.can_undo());
    assert_no_staged_files(directory.path());
    session.save().unwrap();
    assert!(!session.is_dirty());
}

#[test]
fn malformed_open_does_not_modify_the_file() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("invalid.tectui");
    let invalid = include_bytes!("fixtures/invalid-semantic.tectui");
    fs::write(&path, invalid).unwrap();
    assert!(matches!(
        DocumentSession::open(&path),
        Err(SaveError::Document { .. })
    ));
    assert_eq!(fs::read(path).unwrap(), invalid);
}

#[cfg(unix)]
#[test]
fn unix_preserves_permission_bits_and_refuses_final_symlinks() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("form.tectui");
    let link = directory.path().join("redirected.tectui");
    fs::write(&path, FORM).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    let mut session = DocumentSession::open(&path).unwrap();
    rename(&mut session, "Local");
    session.save().unwrap();
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o640
    );
    let reopened = fs::read(&path).unwrap();
    fs::rename(&path, &link).unwrap();
    symlink(&link, &path).unwrap();
    assert!(matches!(
        DocumentSession::open(&path),
        Err(SaveError::InvalidPath { .. })
    ));
    rename(&mut session, "Later");
    expect_conflict(session.save().unwrap_err(), Conflict::ReplacedWithNonFile);
    expect_conflict(
        session.save_as(&path).unwrap_err(),
        Conflict::DestinationExists,
    );
    assert_eq!(fs::read(&link).unwrap(), reopened);
    assert!(session.is_dirty());
    assert_no_staged_files(directory.path());
}

#[cfg(windows)]
#[test]
fn windows_sharing_violation_preserves_the_file_and_cleans_up() {
    use std::os::windows::fs::OpenOptionsExt;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("form.tectui");
    fs::write(&path, FORM).unwrap();
    let mut session = DocumentSession::open(&path).unwrap();
    rename(&mut session, "Local");
    let block_replace = fs::OpenOptions::new()
        .read(true)
        // Share reads and writes but deny delete/rename.
        .share_mode(0x1 | 0x2)
        .open(&path)
        .unwrap();
    let error = session.save().unwrap_err();
    assert!(
        matches!(
            error,
            SaveError::Io {
                operation: "replace",
                ..
            }
        ),
        "{error:?}"
    );
    assert_eq!(fs::read(&path).unwrap(), FORM);
    assert!(session.is_dirty());
    assert!(session.can_undo());
    assert_no_staged_files(directory.path());
    drop(block_replace);
    session.save().unwrap();
    assert!(!session.is_dirty());
    assert_eq!(
        fs::read(&path).unwrap(),
        session.document().canonical_bytes()
    );
}
