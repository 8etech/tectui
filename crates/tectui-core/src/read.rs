// SPDX-License-Identifier: MPL-2.0

use std::{collections::BTreeMap, fmt, io, str};

use serde_json::{Map, Value};

use crate::diagnostic::{Diagnostic, SourceLocation, child_path};
use crate::model::Document;
use crate::{
    FORMAT_VERSION, MAX_DOCUMENT_BYTES, MAX_JSON_DEPTH, MAX_JSON_VALUES, MAX_KEY_BYTES,
    MAX_POINTER_BYTES, MAX_STRING_BYTES,
};

/// A structurally valid version 1 document. References and schema rules are unchecked.
#[derive(Debug)]
pub struct ParsedDocument {
    source: Document,
    locations: SourceMap,
}

/// A version 1 document that passed strict source and semantic validation.
#[derive(Debug)]
pub struct ValidatedDocument {
    source: Document,
    canonical: Vec<u8>,
}

impl ParsedDocument {
    pub fn source(&self) -> &Document {
        &self.source
    }

    pub fn validate(self) -> Result<ValidatedDocument, Vec<Diagnostic>> {
        crate::validate::validate(&self.source, &self.locations)?;
        let canonical = canonicalize(&self.source).map_err(|error| vec![error])?;
        Ok(ValidatedDocument {
            source: self.source,
            canonical,
        })
    }
}

/// An edit has no original source spans. Reuse the strict reader for all wire
/// limits, then validate references against the same model used when opening.
#[cfg(feature = "editing")]
pub(crate) fn validate_edit(source: &Document) -> Result<ValidatedDocument, Vec<Diagnostic>> {
    let canonical = canonicalize(source).map_err(|error| vec![error])?;
    let parsed = parse(&canonical).map_err(|mut error| {
        error.location = None;
        vec![error]
    })?;
    crate::validate::validate(&parsed.source, &SourceMap::new(&[]))?;
    Ok(ValidatedDocument {
        source: parsed.source,
        canonical,
    })
}

pub(crate) fn canonicalize(source: &Document) -> Result<Vec<u8>, Diagnostic> {
    #[derive(Default)]
    struct Limited {
        bytes: Vec<u8>,
        overflow: bool,
    }
    impl io::Write for Limited {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if bytes.len() >= MAX_DOCUMENT_BYTES - self.bytes.len() {
                self.overflow = true;
                return Err(io::Error::other("canonical document is too large"));
            }
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    let mut output = Limited::default();
    if let Err(error) = serde_json::to_writer_pretty(&mut output, source) {
        return Err(if output.overflow {
            Diagnostic::error(
                "DOC_LIMIT",
                "",
                format!("canonical document exceeds {MAX_DOCUMENT_BYTES} bytes"),
            )
        } else {
            Diagnostic::error("DOC_SERIALIZE", "", error.to_string())
        });
    }
    output.bytes.push(b'\n');
    Ok(output.bytes)
}

impl ValidatedDocument {
    pub fn source(&self) -> &Document {
        &self.source
    }

    /// The canonical UTF-8 JSON, including the final LF.
    pub fn canonical_bytes(&self) -> &[u8] {
        &self.canonical
    }
}

#[derive(Debug)]
pub enum LoadError {
    Parse(Diagnostic),
    Validation(Vec<Diagnostic>),
}

impl fmt::Display for LoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(error) => error.fmt(formatter),
            Self::Validation(errors) => {
                write!(
                    formatter,
                    "document validation failed ({} diagnostics)",
                    errors.len()
                )?;
                for error in errors {
                    write!(formatter, "\n{error}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for LoadError {}

/// Parse bytes and validate without filesystem, resource, or action side effects.
pub fn load(bytes: &[u8]) -> Result<ValidatedDocument, LoadError> {
    parse(bytes)
        .map_err(LoadError::Parse)?
        .validate()
        .map_err(LoadError::Validation)
}

/// Parse and enforce the source shape, version and input limits. Use `validate`
/// on the result to resolve type and reference constraints.
pub fn parse(bytes: &[u8]) -> Result<ParsedDocument, Diagnostic> {
    if bytes.len() > MAX_DOCUMENT_BYTES {
        return Err(Diagnostic::error(
            "DOC_LIMIT",
            "",
            format!("source exceeds {MAX_DOCUMENT_BYTES} bytes"),
        ));
    }
    let source = str::from_utf8(bytes).map_err(|error| {
        let mut diagnostic = Diagnostic::error("DOC_UTF8", "", "expected valid UTF-8");
        diagnostic.location = Some(SourceMap::new(bytes).location(error.valid_up_to()));
        diagnostic
    })?;
    let mut scanner = Scanner::new(source);
    let json = scanner.scan()?;
    let locations = scanner.locations;
    if let Some(version) = json.get("version").and_then(Value::as_number) {
        // An explicit negative or arbitrarily large integer is still a version
        // declaration. Decimal and exponent forms are structural type errors.
        let text = version.as_str();
        if !text.contains(['.', 'e', 'E']) && version.as_u64() != Some(FORMAT_VERSION.into()) {
            let mut diagnostic = Diagnostic::error(
                "DOC_VERSION_UNSUPPORTED",
                "/version",
                format!("only document version {FORMAT_VERSION} is supported"),
            );
            diagnostic.location = locations.at("/version");
            return Err(diagnostic);
        }
    }
    if let Err(path) = check_record_shapes(&json, "", Record::Document) {
        let mut diagnostic = Diagnostic::error("DOC_SCHEMA", &path, "expected a JSON object");
        diagnostic.location = locations.at(&path);
        return Err(diagnostic);
    }
    let mut reader = serde_json::Deserializer::from_str(source);
    let document = serde_path_to_error::deserialize(&mut reader).map_err(|error| {
        let mut path = String::new();
        for segment in error.path() {
            use serde_path_to_error::Segment;
            match segment {
                Segment::Seq { index } => path = child_path(&path, &index.to_string()),
                Segment::Map { key } => path = child_path(&path, key),
                Segment::Enum { variant } => path = child_path(&path, variant),
                Segment::Unknown => {}
            }
        }
        let error = error.into_inner();
        let message = error.to_string();
        let code = if message.starts_with("unknown field ") {
            "DOC_UNKNOWN_FIELD"
        } else {
            "DOC_SCHEMA"
        };
        let mut diagnostic = Diagnostic::error(code, &path, message);
        if error.line() > 0 {
            diagnostic.location = Some(SourceLocation {
                line: error.line(),
                column: error.column().max(1),
            });
        }
        diagnostic
    })?;
    Ok(ParsedDocument {
        source: document,
        locations,
    })
}

#[derive(Debug)]
pub(crate) struct SourceMap {
    offsets: BTreeMap<String, usize>,
    line_starts: Vec<usize>,
}

impl SourceMap {
    fn new(bytes: &[u8]) -> Self {
        let line_starts = std::iter::once(0)
            .chain(
                bytes
                    .iter()
                    .enumerate()
                    .filter_map(|(i, byte)| (*byte == b'\n').then_some(i + 1)),
            )
            .collect();
        Self {
            offsets: BTreeMap::new(),
            line_starts,
        }
    }

    pub(crate) fn at(&self, path: &str) -> Option<SourceLocation> {
        self.offsets.get(path).map(|&offset| self.location(offset))
    }

    fn location(&self, offset: usize) -> SourceLocation {
        let line = self.line_starts.partition_point(|start| *start <= offset);
        SourceLocation {
            line,
            column: offset - self.line_starts[line - 1] + 1,
        }
    }
}

pub(crate) fn scan_extension(source: &str) -> Result<Value, Diagnostic> {
    let mut value = Scanner::new(source).scan()?;
    // A consumer can enable serde_json's preserve_order feature in its build.
    value.sort_all_objects();
    Ok(value)
}

#[derive(Clone, Copy)]
enum Record {
    Document,
    Interface,
    Node,
    Leaf,
}

// Serde's derived struct visitor also accepts positional sequences. The wire
// format uses named records only, while extension data is arbitrary JSON.
fn check_record_shapes(value: &Value, path: &str, record: Record) -> Result<(), String> {
    let object = value.as_object().ok_or_else(|| path.to_owned())?;
    let (records, tables): (&[(&str, Record)], &[&str]) = match record {
        Record::Document => (
            &[("interface", Record::Interface), ("root", Record::Node)],
            &["resources", "extensions"],
        ),
        Record::Interface => (&[], &["actions"]),
        Record::Node => (&[("layout", Record::Leaf)], &["bindings", "events"]),
        Record::Leaf => (&[], &[]),
    };
    for &(key, kind) in records {
        if let Some(child) = object.get(key) {
            check_record_shapes(child, &child_path(path, key), kind)?;
        }
    }
    for &key in tables {
        if let Some(Value::Object(table)) = object.get(key) {
            let path = child_path(path, key);
            for (name, entry) in table {
                check_record_shapes(entry, &child_path(&path, name), Record::Leaf)?;
            }
        }
    }
    if matches!(record, Record::Node)
        && let Some(Value::Array(children)) = object.get("children")
    {
        for (index, child) in children.iter().enumerate() {
            check_record_shapes(child, &format!("{path}/children/{index}"), Record::Node)?;
        }
    }
    Ok(())
}

// Read containers before Serde can collapse map entries. Serde JSON handles
// the scalar grammar, including escaped Unicode and exact JSON number tokens.
struct Scanner<'a> {
    source: &'a str,
    cursor: usize,
    values: usize,
    locations: SourceMap,
}

impl<'a> Scanner<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            cursor: 0,
            values: 0,
            locations: SourceMap::new(source.as_bytes()),
        }
    }

    fn scan(&mut self) -> Result<Value, Diagnostic> {
        let value = self.value("", 0)?;
        self.space();
        if self.peek().is_some() {
            return Err(self.error("DOC_JSON", "", "unexpected trailing data"));
        }
        Ok(value)
    }

    fn value(&mut self, path: &str, depth: usize) -> Result<Value, Diagnostic> {
        self.space();
        if path.len() > MAX_POINTER_BYTES {
            return Err(self.error(
                "DOC_LIMIT",
                path,
                format!("JSON pointer exceeds {MAX_POINTER_BYTES} escaped bytes"),
            ));
        }
        self.values += 1;
        if self.values > MAX_JSON_VALUES {
            return Err(self.error(
                "DOC_LIMIT",
                path,
                format!("document exceeds {MAX_JSON_VALUES} JSON values"),
            ));
        }
        let start = self.cursor;
        self.locations.offsets.insert(path.into(), start);
        match self.peek() {
            Some(container @ (b'{' | b'[')) => {
                if depth == MAX_JSON_DEPTH {
                    return Err(self.error(
                        "DOC_LIMIT",
                        path,
                        format!("JSON nesting exceeds {MAX_JSON_DEPTH} containers"),
                    ));
                }
                self.cursor += 1;
                if container == b'{' {
                    self.object(path, depth + 1).map(Value::Object)
                } else {
                    self.array(path, depth + 1).map(Value::Array)
                }
            }
            Some(b'"') => self.string(path, MAX_STRING_BYTES).map(Value::String),
            Some(_) => {
                while self.peek().is_some_and(|b| {
                    !matches!(b, b' ' | b'\t' | b'\r' | b'\n' | b',' | b']' | b'}')
                }) {
                    self.cursor += 1;
                }
                serde_json::from_str::<Value>(&self.source[start..self.cursor])
                    .map_err(|error| self.scalar_error(path, start, &error))
                    .and_then(|value| match value {
                        Value::Bool(_) | Value::Null | Value::Number(_) => Ok(value),
                        _ => Err(self.error("DOC_JSON", path, "expected a JSON value")),
                    })
            }
            None => Err(self.error("DOC_JSON", path, "expected a JSON value")),
        }
    }

    fn object(&mut self, path: &str, depth: usize) -> Result<Map<String, Value>, Diagnostic> {
        let mut fields = Map::new();
        if self.take(b'}') {
            return Ok(fields);
        }
        loop {
            self.space();
            let start = self.cursor;
            let key = self.string(path, MAX_KEY_BYTES)?;
            let member = child_path(path, &key);
            if fields.contains_key(&key) {
                let mut diagnostic = Diagnostic::error(
                    "DOC_DUPLICATE_KEY",
                    &member,
                    "object member occurs more than once",
                );
                diagnostic.location = Some(self.locations.location(start));
                return Err(diagnostic);
            }
            if !self.take(b':') {
                return Err(self.error(
                    "DOC_JSON",
                    &member,
                    "expected ':' after object member name",
                ));
            }
            fields.insert(key, self.value(&member, depth)?);
            if self.take(b'}') {
                return Ok(fields);
            }
            if !self.take(b',') {
                return Err(self.error("DOC_JSON", path, "expected ',' or '}' in object"));
            }
        }
    }

    fn array(&mut self, path: &str, depth: usize) -> Result<Vec<Value>, Diagnostic> {
        let mut values = Vec::new();
        if self.take(b']') {
            return Ok(values);
        }
        loop {
            let entry = child_path(path, &values.len().to_string());
            values.push(self.value(&entry, depth)?);
            if self.take(b']') {
                return Ok(values);
            }
            if !self.take(b',') {
                return Err(self.error("DOC_JSON", path, "expected ',' or ']' in array"));
            }
        }
    }

    fn string(&mut self, path: &str, max_bytes: usize) -> Result<String, Diagnostic> {
        let start = self.cursor;
        if self.peek() != Some(b'"') {
            return Err(self.error("DOC_JSON", path, "expected a JSON string"));
        }
        self.cursor += 1;
        while let Some(byte) = self.peek() {
            self.cursor += 1;
            match byte {
                b'"' => {
                    let value = serde_json::from_str::<String>(&self.source[start..self.cursor])
                        .map_err(|error| self.scalar_error(path, start, &error))?;
                    if value.len() > max_bytes {
                        return Err(self.error(
                            "DOC_LIMIT",
                            path,
                            format!("decoded string exceeds {max_bytes} bytes"),
                        ));
                    }
                    return Ok(value);
                }
                b'\\' if self.peek().is_some() => self.cursor += 1,
                _ => {}
            }
        }
        Err(self.error("DOC_JSON", path, "unterminated JSON string"))
    }

    fn peek(&self) -> Option<u8> {
        self.source.as_bytes().get(self.cursor).copied()
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.cursor += 1;
        }
    }

    fn take(&mut self, byte: u8) -> bool {
        self.space();
        if self.peek() == Some(byte) {
            self.cursor += 1;
            true
        } else {
            false
        }
    }

    fn error(&self, code: &'static str, path: &str, message: impl Into<String>) -> Diagnostic {
        let mut diagnostic = Diagnostic::error(code, path, message);
        diagnostic.location = Some(self.locations.location(self.cursor));
        diagnostic
    }

    fn scalar_error(&self, path: &str, start: usize, error: &serde_json::Error) -> Diagnostic {
        let mut diagnostic = Diagnostic::error("DOC_JSON", path, "invalid JSON scalar");
        diagnostic.location = Some(
            self.locations
                .location(start + error.column().saturating_sub(1)),
        );
        diagnostic
    }
}
