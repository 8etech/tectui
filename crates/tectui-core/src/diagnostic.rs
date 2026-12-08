// SPDX-License-Identifier: MPL-2.0

use std::fmt;

use crate::model::NodeId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Severity {
    Error,
}

/// One-based line and byte column in the UTF-8 source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceLocation {
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    /// RFC 6901 JSON pointer. The empty string denotes the whole document.
    pub path: String,
    pub node_id: Option<NodeId>,
    pub location: Option<SourceLocation>,
}

impl Diagnostic {
    pub(crate) fn error(code: &'static str, path: &str, message: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Error,
            message: message.into(),
            path: path.into(),
            node_id: None,
            location: None,
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = if self.path.is_empty() {
            "<document>"
        } else {
            &self.path
        };
        write!(formatter, "{} at {path}", self.code)?;
        if let Some(location) = self.location {
            write!(formatter, " ({}:{})", location.line, location.column)?;
        }
        write!(formatter, ": {}", self.message)
    }
}

impl std::error::Error for Diagnostic {}

pub(crate) fn child_path(parent: &str, key: &str) -> String {
    format!("{parent}/{}", key.replace('~', "~0").replace('/', "~1"))
}
