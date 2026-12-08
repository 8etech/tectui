# M1-03 — Ship the read-first CLI

## 1. Executive summary

M1-03 is complete for project-owner review. The local `tectui` executable creates minimal canonical V1 source, inspects valid documents and validates source with structured diagnostics. Its executable tests exercise exit codes, stream behavior, preservation of input bytes and create-only publication. The portable M1 exit criteria are met.

## 2. CLI architecture and workspace integration

`apps/tectui-cli` is the second production workspace member and builds the binary `tectui`. The binary accepts OS-native path operands. It loads a minimal V1 template with the shared core validator and uses `DocumentSession::save_as` for creation. Inspect and validate use `DocumentSession::open`. That API handles the bounded file read and semantic checks. The CLI projects diagnostics and displays source through the core's canonical representation. The workspace continues to exclude the native spike. [CLI architecture decision](../adr/007-cli-source-contract.md)

## 3. Supported command surface

`new FILE`, `inspect FILE [--json]`, `validate FILE [--json]`, `--help` and `--version` are available. Both read commands also accept `--json` before the file. Filenames beginning with a dash can follow the `--` separator. `new` supplies an Untitled Window with a valid, document-scoped `root` ID. [Command syntax](../specification/CLI.md#available-commands)

## 4. Example command invocations and results

| Command | Observed result |
| --- | --- |
| `tectui --version` | `tectui 0.1.0`, exit 0 |
| `tectui new blank.tectui` | `Created blank.tectui`, exit 0 in a fresh directory |
| `tectui inspect blank.tectui --json` | Envelope with status `ok` and the Window's authored document, exit 0 |
| `tectui validate blank.tectui --json` | Envelope with status `ok`, format version 1 and no diagnostics, exit 0 |
| `tectui validate bad.tectui --json` for a single opening brace | `invalid_document` with `DOC_JSON`, exit 1 |
| `tectui validate missing.tectui --json` | `io_error` with `FILE_IO`, exit 3 |

[Full JSON examples](../specification/CLI.md#examples)

## 5. Machine-readable output contract

JSON reads emit one UTF-8 object on stdout with a final newline. Envelope version 1 identifies the command, status, file operand, validated format version when known, and diagnostics. A successful inspection adds the canonical authored view with its ordered hierarchy, persistent IDs, application declarations, bindings, event mappings and optional extension data. The report omits widget defaults that were not authored. Diagnostics include code, severity, message, JSON pointer, node ID and source location where applicable. Output is deterministic for the same document and invocation, with platform detail in I/O messages. [JSON schema version 1](../specification/CLI.md#json-schema-version-1)

## 6. Exit status behavior

Exit 0 indicates success. Exit 1 covers invalid documents and creation conflicts. Exit 2 covers invalid invocations and uses human usage on stderr. Exit 3 covers I/O or platform failures. JSON mode for a recognized read command keeps stderr empty during ordinary command outcomes. A broken output stream prevents complete delivery and produces exit 3. Integration tests assert actual process codes and both streams. [Output and exit status](../specification/CLI.md#output-and-exit-status)

## 7. Creation and read-only guarantees

Creation reuses the V1 serializer and the M1-02 create-only file path, including staged publication, so an existing destination is preserved. Tests compare original bytes after refusals and inspect and validate canonical, noncanonical, malformed, unsupported and read-only documents without writes. The M1-02 persistence limits apply. Race-free concurrent editing, crash durability and custom ACL preservation are outside that guarantee. [File API](../specification/EDITING.md#save-save-as-and-conflicts)

## 8. Test results and reproduction commands

Each default-feature workspace run passed **43 tests** with zero failures and zero ignored tests. This includes 11 tests that invoke the CLI process and 32 core tests. The CLI tests cover valid creation and immediate reopen, overwrite refusal, invalid creation paths, Connection Form hierarchy and contract, optional extension payloads, input byte preservation, exact exit codes, invalid input and platform file errors. Verification used the M1-03 working tree based on `58a3bcb`. [Executable tests](../../apps/tectui-cli/tests/commands.rs)

On Windows, from the repository root

```powershell
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo +1.94.0 test --locked --workspace
cargo tree --locked --workspace -e normal,build
cargo build --locked -p tectui-cli
```

Inside WSL, run from the repository root with a writable ext4 directory for temporary files. The offline commands require the locked dependency cache.

```sh
unset DISPLAY WAYLAND_DISPLAY
export TMPDIR="$HOME"
findmnt -no FSTYPE -T "$TMPDIR"
cargo check --locked --offline --workspace --all-targets
cargo test --locked --offline --workspace
cargo tree --locked --offline --workspace -e normal,build
```

## 9. Platform verification

| Environment | Evidence |
| --- | --- |
| Windows 11 Pro for Workstations build 26300, x86_64 MSVC, Rust/Cargo 1.100.1 and 1.94.0 | File tests ran on NTFS. An exclusive handle reliably caused the CLI's read to fail with exit 3. The source bytes remained intact. |
| Ubuntu 26.04.1 LTS under WSL2, x86_64 GNU, Rust/Cargo 1.97.1 | Ran headlessly as UID 1000 with temporary files on the distro's ext4 filesystem. The permission test exercised both blocked reads and blocked creation. The checkout itself was on the Windows-backed mount. |

This verifies the local CLI on the listed filesystems. The milestone provides no native Linux desktop or macOS evidence.

## 10. Dependency independence

The normal and build dependency graphs on Windows and Linux showed only the CLI, `tectui-core`, the already-locked Serde crates, and the existing support closure for file I/O and random IDs. `tempfile` is also a direct test dependency. There are no new external packages in the lockfile. The closure contains no Masonry, Studio, windowing, rendering, accessibility adapter, or mandatory async runtime dependencies.

## 11. Licensing status

The reusable framework retains MPL-2.0 and Studio retains the existing GPLv3 designation. MPL-2.0 is recommended for the standalone CLI pending explicit owner approval. Its Cargo package has `publish = false` and intentionally omits a license field. The owner decision must be recorded and reflected in package metadata and scoped source notices before distribution. [ADR 001](../adr/001-split-licensing.md) · [ADR 007](../adr/007-cli-source-contract.md)

## 12. Remaining limitations

Inspection requires valid source. `schema --json` is deferred to M5-01, when the shared registry gets a documented CLI schema projection. Existing-file edits, rendering, code generation and Studio remain later slices. Source validation checks resource path text and references. Actual asset containment and decoding still need implementation and separate verification.

## 13. M1 milestone exit assessment

M1 meets the documented exit criteria. The reference source loads and serializes deterministically, version errors are actionable, transactions support document editing with validated rollback and retained identity, and an actual executable creates, inspects and validates V1 source. Tests exercise creation, strict read-only behavior and persistence failure paths. There is no successor format requiring a migrator yet. CLI editing and Studio workflows remain unrun for the MVP gate. [Implementation plan](IMPLEMENTATION-PLAN.md#m1--portable-source-edits-and-cli-read-path) · [MVP traceability](ACCEPTANCE-TRACEABILITY.md)

## 14. Proposed next implementation task

Authorize a targeted M0 foundation follow-up before production M2. On the supported Windows candidate graph, prove the editable accessibility Name and off-screen state without default UIA values, including pan, resize and ancestor changes while preserving navigation and actions. Verify genuine IME in both standalone and hosted modes, including candidate placement under DPI and zoom, commit, cancel and focus transfer. Complete independent native Wayland, X11 and macOS runs for input, clipboard, accessibility and same-runtime preview. Review exact dependency pins, features, toolchain and license notices, then seek owner acceptance of ADRs 002–004. Masonry remains provisional pending those gates. M2-01 can then lower the validated Connection Form into the accepted native runtime under separate authorization. [M0 foundation acceptance conditions](M0-02-REPORT.md#final-foundation-acceptance-conditions)
