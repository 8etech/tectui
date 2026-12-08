# CLI and automation contract

M1-03 implements a local, headless executable named `tectui`. It uses the same V1 reader, validator, serializer and create-only file session as other tooling. [V1 document format](DOCUMENT.md) · [Editing and persistence API](EDITING.md)

## Available commands

| Syntax | Behavior |
| --- | --- |
| `tectui new FILE` | Create canonical V1 source named Untitled with one Window and persistent node ID `root`. The ID is scoped to the document. The parent directory must exist and the destination must be unused. |
| `tectui inspect FILE [--json]` | Strictly load and validate source. Human output is a heading followed by readable, indented authored source. JSON mode embeds the authored document. |
| `tectui validate FILE [--json]` | Use the strict loader and report whether the file satisfies the implemented source-format requirements. |
| `tectui --help` or `tectui -h` | Print usage and descriptions. |
| `tectui --version` or `tectui -V` | Print the executable name and package version. |

Quote paths containing spaces using normal shell syntax. For a filename that begins with a dash, use `tectui new -- -form.tectui` or `tectui inspect --json -- -form.tectui`. With ordinary filenames, `--json` can appear before or after `FILE`. Each file command accepts one path.

`new` uses the shared create-only publication path. An existing file or directory is preserved. The CLI has no force-overwrite flag. The core writes and syncs a temporary file beside the destination before publication. The guarantees are those of the M1-02 file API, including filesystem, race, durability and metadata limits. [File publication guarantees](EDITING.md#save-save-as-and-conflicts)

`inspect` and `validate` open source for reading. They leave bytes untouched, including noncanonical formatting, invalid input, optional extensions and unsupported versions. Inspection requires a semantically valid document. On success it displays the canonical authored view, including fields such as metadata, resources, order, persistent IDs, properties, layout, declarations, bindings, event mappings and optional extensions. Canonical rendering can omit empty collections or equivalent syntax defaults. Resolved widget defaults and runtime values are excluded.

Validation covers the source specification. It does not check actual asset containment, rendering, native accessibility, runtime or platform support, or MVP acceptance. Resource references are checked as path text and declaration keys. No resource files are opened.

## Output and exit status

| Exit | Meaning | Examples |
| --- | --- | --- |
| 0 | Successful operation | Source created, inspected or validated, help, version |
| 1 | Document validation or operation failure | Malformed or unsupported source, destination already exists |
| 2 | Invalid invocation | Unknown command, missing operand, unsupported flag or extra argument |
| 3 | File or platform I/O error | Missing input, invalid path, denied access, failed output stream |

Human-mode results go to stdout. Diagnostics and usage errors go to stderr, with empty stdout on failure. A supported invocation in JSON mode produces exactly one UTF-8 JSON object on stdout followed by LF, including when source validation or file I/O fails. Stderr stays empty in JSON mode. If the process cannot write the result stream, it returns 3 and reports the transport error to stderr where possible. Any invalid invocation returns 2 with human usage on stderr and no JSON on stdout, even if an argument spells `--json`.

### JSON schema version 1

The envelope version is independent of the TectUI document format version. Machine consumers should use status, diagnostic codes and field paths. Whitespace and human message text can vary across versions and platforms. For the same valid source and file operand, the CLI emits deterministic JSON. Map ordering and child ordering follow canonical V1 rules. Semantic diagnostics use the core's deterministic order by escaped JSON pointer and code.

| Field | Meaning |
| --- | --- |
| `schema_version` | Integer `1` for this envelope. |
| `command` | String `inspect` or `validate`. |
| `status` | `ok`, `invalid_document`, or `io_error`. The corresponding exits are 0, 1 and 3. |
| `file` | File operand as supplied, displayed with replacement characters if the OS name cannot be represented as UTF-8. File access still uses the original OS path. |
| `document_format_version` | Validated source format number on success, otherwise `null`. |
| `diagnostics` | Array, empty for success. Failures contain at least one diagnostic. |
| `document` | Present only when inspection succeeds. Shape and value types are those of the canonical authored V1 format. |

Each diagnostic has string fields `code`, `severity` (currently `error`) and `message`. `path` is an RFC 6901 JSON pointer, with the empty string for the whole document, or `null` for file-level errors. `node_id` is a persistent node ID or `null`. `location` is an object with one-based `line` and byte `column`, or `null`. Structural failures use the first core diagnostic. Semantic failures use the core list. File failures expose the core code, such as `FILE_IO` or `FILE_PATH`, with OS-specific details in the message. [Document diagnostic codes](DOCUMENT.md#input-limits-and-diagnostics)

### Examples

`tectui inspect blank.tectui --json` after successful creation, exit 0

```json
{
  "schema_version": 1,
  "command": "inspect",
  "status": "ok",
  "file": "blank.tectui",
  "document_format_version": 1,
  "diagnostics": [],
  "document": {"version": 1, "name": "Untitled", "root": {"id": "root", "type": "Window"}}
}
```

`tectui validate blank.tectui --json`, exit 0

```json
{
  "schema_version": 1,
  "command": "validate",
  "status": "ok",
  "file": "blank.tectui",
  "document_format_version": 1,
  "diagnostics": []
}
```

`tectui validate bad.tectui --json` when the file contains just `{`, exit 1

```json
{
  "schema_version": 1,
  "command": "validate",
  "status": "invalid_document",
  "file": "bad.tectui",
  "document_format_version": null,
  "diagnostics": [
    {"code": "DOC_JSON", "severity": "error", "message": "expected a JSON string", "path": "", "node_id": null, "location": {"line": 1, "column": 2}}
  ]
}
```

`tectui validate missing.tectui --json`, exit 3, with an illustrative OS message

```json
{
  "schema_version": 1,
  "command": "validate",
  "status": "io_error",
  "file": "missing.tectui",
  "document_format_version": null,
  "diagnostics": [
    {"code": "FILE_IO", "severity": "error", "message": "could not inspect /work/missing.tectui: No such file or directory (os error 2)", "path": null, "node_id": null, "location": null}
  ]
}
```

## Planned commands

`schema --json` is deferred to M5-01. The registry is already available to Rust callers. A public CLI schema export needs durable field names and acceptance for defaults, allowed children and typed event payloads.

M5 also plans edits to existing source through the common transaction engine, including insert, remove, move, property assignment, binding and event mapping. Rendering requires a verified runtime backend. Rust binding generation is planned separately. Tool availability and diagnostics must reflect implemented capabilities. No network service, agent-specific runtime or MCP endpoint is needed for local tooling.

## Reproduction

From the repository root with Rust 1.94 or later

```sh
cargo build --locked -p tectui-cli
cargo run --locked -q -p tectui-cli -- --help
cargo run --locked -q -p tectui-cli -- inspect crates/tectui-core/tests/fixtures/connection-form.tectui --json
cargo test --locked -p tectui-cli
```

Use the executable directly when checking its exit status. The process integration tests run it in isolated directories and check exact exit codes, JSON output, stream separation, refusal to overwrite and source byte preservation. [Platform and verification evidence](../planning/M1-03-REPORT.md)
