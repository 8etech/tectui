# ADR 006 — Validated transactions and guarded file publication

- Status — Implemented for M1-02, submitted for maintainer review
- Date — 2026-12-08
- Scope — Portable edit API and local document persistence

## Decision

Keep editing in `tectui-core` behind a default-on `editing` feature. Read-only users can disable it. A session accepts typed operations on an isolated document candidate, then runs the existing V1 structural and semantic validator before exposing the result. Store immutable snapshots in bounded in-memory history. Compare canonical bytes for document changes and dirty state. Compare raw bytes against the last opened or written source for external changes. Snapshot equality and external freshness answer different questions.

Leave declaration and external node reference repairs explicit. Allocate duplicate IDs from an OS random source and check for collisions in the transaction. Remap only known node references internal to a copied subtree. Use Save for a baseline-checked existing source and Save As for create-only publication. Stage and sync a same-directory temporary file before replacing the existing file or publishing a new name. Retain the original session state on any returned file error.

## Alternatives and tradeoffs

- Inverse commands would reduce memory for small edits, but each command would need exact restoration of deleted nodes, ordering and relationships. Snapshots simplify restoration and limit history to 32 entries. Large transactions pay for a model copy, serialization and validation.
- Validating all references after each operation would block related edits such as renaming a declaration and repairing its consumers. Validate the final candidate while checking operation targets, literal shapes and structural safety during staging.
- Tracking modification time or size alone can miss edits. Exact byte comparison fits the existing 1 MiB document limit and detects formatting changes too. It treats byte-identical replacements as equivalent.
- Rewriting the live file through an open handle can expose partial output or corrupt it on write failure. Same-directory staging keeps successful publication separate from writing. Use `tempfile` for exclusive temporary paths and platform replacement, and `getrandom` for independent duplicate IDs. An OS lock or cooperative protocol could narrow races among participating writers. M1-02 performs a second check immediately before replacement and documents the remaining time-of-check race.

## Evidence and follow-up

Tests exercised replacement and failures on Windows NTFS and Linux ext4 under WSL2. File syncing and same-directory replacement address staged data and ordinary visibility. Directory syncing, complete preservation of file metadata, race-free concurrent editing and crash durability require separate design and evidence. Studio's draft UI and conflict-resolution flow remain open.

[Editing API](../specification/EDITING.md) · [Verification report](../planning/M1-02-REPORT.md)
