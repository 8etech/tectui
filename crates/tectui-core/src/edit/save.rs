// SPDX-License-Identifier: MPL-2.0

use std::{
    fmt,
    fs::{self, File, Metadata, Permissions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

use tempfile::NamedTempFile;

use crate::{LoadError, MAX_DOCUMENT_BYTES, load};

use super::{DocumentSession, Saved};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conflict {
    Changed,
    Removed,
    ReplacedWithNonFile,
    DestinationExists,
}

#[derive(Debug)]
pub enum SaveError {
    NoSource,
    InvalidPath {
        path: PathBuf,
        message: &'static str,
    },
    Conflict {
        path: PathBuf,
        reason: Conflict,
    },
    Io {
        path: PathBuf,
        operation: &'static str,
        source: io::Error,
    },
    Document {
        path: PathBuf,
        source: Box<LoadError>,
    },
}

impl SaveError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::NoSource => "FILE_NO_SOURCE",
            Self::InvalidPath { .. } => "FILE_PATH",
            Self::Conflict { .. } => "FILE_CONFLICT",
            Self::Io { .. } => "FILE_IO",
            Self::Document { .. } => "FILE_DOCUMENT",
        }
    }
}

impl fmt::Display for SaveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSource => formatter.write_str("document has no source path; use Save As"),
            Self::InvalidPath { path, message } => {
                write!(formatter, "{}: {message}", path.display())
            }
            Self::Conflict { path, reason } => {
                let message = match reason {
                    Conflict::Changed => "source changed on disk; reopen it or save to a new path",
                    Conflict::Removed => "source was removed; reopen it or save to a new path",
                    Conflict::ReplacedWithNonFile => {
                        "source is no longer a plain file; save to a new path"
                    }
                    Conflict::DestinationExists => "destination exists; choose an unused path",
                };
                write!(formatter, "{}: {message}", path.display())
            }
            Self::Io {
                path,
                operation,
                source,
            } => {
                write!(
                    formatter,
                    "could not {operation} {}: {source}",
                    path.display()
                )
            }
            Self::Document { path, source } => write!(formatter, "{}: {source}", path.display()),
        }
    }
}

impl std::error::Error for SaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Document { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl DocumentSession {
    /// Load a regular source file and remember its original bytes for conflict checks.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, SaveError> {
        let path = file_path(path.as_ref())?;
        let (bytes, _) = read_file(&path)?;
        let document = load(&bytes).map_err(|source| SaveError::Document {
            path: path.clone(),
            source: Box::new(source),
        })?;
        let mut session = Self::new(document);
        session.remember(path, bytes);
        Ok(session)
    }

    pub fn source_path(&self) -> Option<&Path> {
        self.saved.as_ref().map(|saved| saved.path.as_path())
    }

    /// Save against the exact bytes last opened or written at the source path.
    /// Even a canonical no-op save checks for an external conflict.
    pub fn save(&mut self) -> Result<(), SaveError> {
        let saved = self.saved.as_ref().ok_or(SaveError::NoSource)?;
        let permissions = check_baseline(saved)?;
        let bytes = self.current.canonical_bytes();
        if saved.bytes != bytes {
            if permissions.readonly() {
                return Err(io_error(
                    &saved.path,
                    "replace",
                    io::Error::new(io::ErrorKind::PermissionDenied, "source file is read-only"),
                ));
            }
            let staged = stage(&saved.path, |file| {
                file.write_all(bytes)?;
                preserve_mode(file, &permissions)
            })?;
            replace_staged(staged, saved, &permissions)?;
        }
        self.remember(saved.path.clone(), bytes.to_vec());
        Ok(())
    }

    /// Save to a fresh path, refusing to overwrite any existing entry.
    /// The session switches its source path only after publication succeeds.
    pub fn save_as(&mut self, path: impl AsRef<Path>) -> Result<(), SaveError> {
        let path = file_path(path.as_ref())?;
        match fs::symlink_metadata(&path) {
            Ok(_) => return Err(conflict(&path, Conflict::DestinationExists)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(io_error(&path, "inspect", error)),
        }
        let bytes = self.current.canonical_bytes();
        let staged = stage(&path, |file| file.write_all(bytes))?;
        publish_new(staged, &path)?;
        self.remember(path, bytes.to_vec());
        Ok(())
    }

    fn remember(&mut self, path: PathBuf, bytes: Vec<u8>) {
        self.saved = Some(Saved {
            path,
            bytes,
            document: Arc::clone(&self.current),
        });
    }
}

fn file_path(path: &Path) -> Result<PathBuf, SaveError> {
    let name = path
        .file_name()
        .filter(|name| valid_filename(name))
        .ok_or_else(|| SaveError::InvalidPath {
            path: path.to_owned(),
            message: "expected a regular document filename",
        })?;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    Ok(fs::canonicalize(parent)
        .map_err(|error| io_error(path, "resolve parent directory of", error))?
        .join(name))
}

#[cfg(not(windows))]
fn valid_filename(_name: &std::ffi::OsStr) -> bool {
    true
}

#[cfg(windows)]
fn valid_filename(name: &std::ffi::OsStr) -> bool {
    let name = name.to_string_lossy();
    // Exclude alternate streams and ambiguous Win32 device/alias spellings.
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    !name.contains([':', '<', '>', '"', '|', '?', '*'])
        && !name.ends_with(['.', ' '])
        && !matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
        && !["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|suffix| {
                matches!(
                    suffix,
                    "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        })
}

fn regular(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return false;
        }
    }
    metadata.is_file()
}

fn read_file(path: &Path) -> Result<(Vec<u8>, Metadata), SaveError> {
    let metadata = fs::symlink_metadata(path).map_err(|error| io_error(path, "inspect", error))?;
    require_regular(path, &metadata)?;
    let file = File::open(path).map_err(|error| io_error(path, "open", error))?;
    let metadata = file
        .metadata()
        .map_err(|error| io_error(path, "inspect", error))?;
    require_regular(path, &metadata)?;
    let mut bytes = Vec::new();
    file.take(MAX_DOCUMENT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| io_error(path, "read", error))?;
    Ok((bytes, metadata))
}

fn require_regular(path: &Path, metadata: &Metadata) -> Result<(), SaveError> {
    if regular(metadata) {
        Ok(())
    } else {
        Err(SaveError::InvalidPath {
            path: path.to_owned(),
            message: "expected a regular file without a final symlink or reparse point",
        })
    }
}

fn check_baseline(saved: &Saved) -> Result<Permissions, SaveError> {
    match read_file(&saved.path) {
        Ok((bytes, metadata)) if bytes == saved.bytes => Ok(metadata.permissions()),
        Ok(_) => Err(conflict(&saved.path, Conflict::Changed)),
        Err(SaveError::Io { source, .. }) if source.kind() == io::ErrorKind::NotFound => {
            Err(conflict(&saved.path, Conflict::Removed))
        }
        Err(SaveError::InvalidPath { .. }) => {
            Err(conflict(&saved.path, Conflict::ReplacedWithNonFile))
        }
        Err(error) => Err(error),
    }
}

fn stage(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> Result<NamedTempFile, SaveError> {
    let parent = path.parent().expect("resolved file path has a parent");
    let mut staged = tempfile::Builder::new()
        .prefix(".tectui-save-")
        .rand_bytes(16)
        .tempfile_in(parent)
        .map_err(|error| io_error(path, "create a temporary file beside", error))?;
    write(staged.as_file_mut())
        .map_err(|error| io_error(path, "write temporary data for", error))?;
    staged
        .as_file()
        .sync_all()
        .map_err(|error| io_error(path, "sync temporary data for", error))?;
    Ok(staged)
}

fn replace_staged(
    staged: NamedTempFile,
    saved: &Saved,
    expected_permissions: &Permissions,
) -> Result<(), SaveError> {
    if check_baseline(saved)? != *expected_permissions {
        return Err(conflict(&saved.path, Conflict::Changed));
    }
    staged
        .persist(&saved.path)
        .map_err(|error| io_error(&saved.path, "replace", error.error))?;
    Ok(())
}

fn publish_new(staged: NamedTempFile, path: &Path) -> Result<(), SaveError> {
    staged.persist_noclobber(path).map_err(|error| {
        if error.error.kind() == io::ErrorKind::AlreadyExists || fs::symlink_metadata(path).is_ok()
        {
            conflict(path, Conflict::DestinationExists)
        } else {
            io_error(path, "publish", error.error)
        }
    })?;
    Ok(())
}

#[cfg(unix)]
fn preserve_mode(file: &File, permissions: &Permissions) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(Permissions::from_mode(permissions.mode() & 0o777))
}

#[cfg(not(unix))]
fn preserve_mode(_file: &File, _permissions: &Permissions) -> io::Result<()> {
    Ok(())
}

fn io_error(path: &Path, operation: &'static str, source: io::Error) -> SaveError {
    SaveError::Io {
        path: path.to_owned(),
        operation,
        source,
    }
}

fn conflict(path: &Path, reason: Conflict) -> SaveError {
    SaveError::Conflict {
        path: path.to_owned(),
        reason,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_partial_write_removes_temporary_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("saved.tectui");
        let original = include_bytes!("../../tests/fixtures/connection-form.tectui");
        fs::write(&path, original).unwrap();
        let error = stage(&path, |file| {
            file.write_all(b"partial")?;
            Err(io::Error::other("injected write failure"))
        })
        .unwrap_err();
        assert!(matches!(
            error,
            SaveError::Io {
                operation: "write temporary data for",
                ..
            }
        ));
        assert_eq!(fs::read(&path).unwrap(), original);
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[test]
    fn rechecks_source_after_staging_and_discards_temporary_data_on_conflict() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("saved.tectui");
        let original = include_bytes!("../../tests/fixtures/connection-form.tectui");
        fs::write(&path, original).unwrap();
        let session = DocumentSession::open(&path).unwrap();
        let saved = session.saved.as_ref().unwrap();
        let permissions = check_baseline(saved).unwrap();
        let staged = stage(&saved.path, |file| file.write_all(original)).unwrap();
        let external = [&b" "[..], original].concat();
        fs::write(&path, &external).unwrap();
        assert!(matches!(
            replace_staged(staged, saved, &permissions),
            Err(SaveError::Conflict {
                reason: Conflict::Changed,
                ..
            })
        ));
        assert_eq!(fs::read(&path).unwrap(), external);
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[test]
    fn create_only_publication_refuses_a_destination_created_after_staging() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("new.tectui");
        let staged = stage(&path, |file| file.write_all(b"ours")).unwrap();
        fs::write(&path, b"theirs").unwrap();
        assert!(matches!(
            publish_new(staged, &path),
            Err(SaveError::Conflict {
                reason: Conflict::DestinationExists,
                ..
            })
        ));
        assert_eq!(fs::read(&path).unwrap(), b"theirs");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }
}
