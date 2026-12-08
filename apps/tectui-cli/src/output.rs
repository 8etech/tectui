use std::{
    borrow::Cow,
    io::{self, Write},
    path::Path,
};

use serde::Serialize;
use tectui_core::{
    LoadError,
    diagnostic::{Diagnostic, SourceLocation},
    edit::SaveError,
    model::Document,
};

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadCommand {
    Inspect,
    Validate,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Ok,
    InvalidDocument,
    OperationError,
    IoError,
}

#[derive(Serialize)]
pub struct Report<'a> {
    schema_version: u32,
    command: ReadCommand,
    status: Status,
    file: Cow<'a, str>,
    document_format_version: Option<u32>,
    diagnostics: Vec<ReportDiagnostic<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    document: Option<&'a Document>,
}

impl<'a> Report<'a> {
    pub fn success(command: ReadCommand, file: &'a Path, document: &'a Document) -> Self {
        Self {
            schema_version: 1,
            command,
            status: Status::Ok,
            file: file.to_string_lossy(),
            document_format_version: Some(document.version),
            diagnostics: Vec::new(),
            document: matches!(command, ReadCommand::Inspect).then_some(document),
        }
    }

    pub fn write(&self, stdout: &mut impl Write) -> io::Result<()> {
        let mut bytes = serde_json::to_vec_pretty(self)?;
        bytes.push(b'\n');
        stdout.write_all(&bytes)
    }
}

#[derive(Serialize)]
struct ReportDiagnostic<'a> {
    code: &'static str,
    severity: &'static str,
    message: Cow<'a, str>,
    path: Option<&'a str>,
    node_id: Option<&'a str>,
    location: Option<Location>,
}

#[derive(Serialize)]
struct Location {
    line: usize,
    column: usize,
}

impl<'a> From<&'a Diagnostic> for ReportDiagnostic<'a> {
    fn from(diagnostic: &'a Diagnostic) -> Self {
        Self {
            code: diagnostic.code,
            severity: "error",
            message: Cow::Borrowed(&diagnostic.message),
            path: Some(&diagnostic.path),
            node_id: diagnostic.node_id.as_ref().map(|id| id.as_str()),
            location: diagnostic
                .location
                .map(|SourceLocation { line, column }| Location { line, column }),
        }
    }
}

pub struct Failure<'a> {
    status: Status,
    diagnostics: Vec<ReportDiagnostic<'a>>,
}

impl<'a> From<&'a SaveError> for Failure<'a> {
    fn from(error: &'a SaveError) -> Self {
        if let SaveError::Document { source, .. } = error {
            let diagnostics = match source.as_ref() {
                LoadError::Parse(diagnostic) => std::slice::from_ref(diagnostic),
                LoadError::Validation(diagnostics) => diagnostics.as_slice(),
            };
            return Self {
                status: Status::InvalidDocument,
                diagnostics: diagnostics.iter().map(ReportDiagnostic::from).collect(),
            };
        }
        Self {
            status: match error {
                SaveError::Conflict { .. } | SaveError::NoSource => Status::OperationError,
                _ => Status::IoError,
            },
            diagnostics: vec![ReportDiagnostic {
                code: error.code(),
                severity: "error",
                message: Cow::Owned(error.to_string()),
                path: None,
                node_id: None,
                location: None,
            }],
        }
    }
}

impl<'a> Failure<'a> {
    pub fn exit_status(&self) -> u8 {
        match self.status {
            Status::Ok => 0,
            Status::InvalidDocument | Status::OperationError => 1,
            Status::IoError => 3,
        }
    }

    pub fn into_report(self, command: ReadCommand, file: &'a Path) -> Report<'a> {
        Report {
            schema_version: 1,
            command,
            status: self.status,
            file: file.to_string_lossy(),
            document_format_version: None,
            diagnostics: self.diagnostics,
            document: None,
        }
    }

    pub fn write_human(&self, stderr: &mut impl Write) -> io::Result<()> {
        for diagnostic in &self.diagnostics {
            write!(stderr, "{}", diagnostic.code)?;
            if let Some(path) = diagnostic.path {
                let target = if path.is_empty() { "<document>" } else { path };
                write!(stderr, " at {}", clean_line(target))?;
            }
            if let Some(location) = &diagnostic.location {
                write!(stderr, " ({}:{})", location.line, location.column)?;
            }
            writeln!(stderr, ": {}", clean_line(&diagnostic.message))?;
        }
        Ok(())
    }
}

pub fn clean_line(text: &str) -> Cow<'_, str> {
    if text.chars().any(char::is_control) {
        let mut line = String::with_capacity(text.len());
        for ch in text.chars() {
            if ch.is_control() {
                line.extend(ch.escape_default());
            } else {
                line.push(ch);
            }
        }
        Cow::Owned(line)
    } else {
        Cow::Borrowed(text)
    }
}
