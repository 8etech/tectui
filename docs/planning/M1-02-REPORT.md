# M1-02 — Edit and safely persist V1 documents

## 1. Executive summary

M1-02 is complete for project-owner review. The headless document session applies typed edits and transactions, supports undo/redo and dirty tracking, and saves validated V1 documents. Verification on Windows NTFS and Linux ext4 exercised replacement, reopening, and failure recovery. The session refuses a detected stale overwrite and can save pending edits to an unused path.

## 2. Editing engine architecture

`tectui_core::edit` owns the authoritative source through an immutable `ValidatedDocument` snapshot. A transaction works on a private copy of the existing model. It reuses the V1 registry, strict reader, semantic validator and canonical serializer. The editing feature is default-on and can be disabled for headless loading alone. File operations live inside the session's persistence module. [Editing API](../specification/EDITING.md) · [ADR 006](../adr/006-editing-and-persistence.md)

## 3. Supported operations

The API supports insertion, subtree removal and duplication, reparenting, reordering and display-name changes. Callers can set or clear typed widget literals, restore defaults by removing overrides, and replace authored layout fields. Application properties and actions can be declared, changed, removed and renamed. Bindings and event mappings can be set or removed. All operations target stable IDs or named declarations.

## 4. Transaction and validation semantics

`apply` is a one-operation transaction. A batch applies up to 256 edits in order. Local checks cover IDs, targets, indexes, registry members, supported literals, direction, arity and resource limits. Hierarchy, layout consistency, cross-document references and global source limits are checked before commit. Incomplete intermediate state stays inside the batch. Final validation diagnostics use canonical paths and stable codes, with no fabricated source locations. Local failures also report the zero-based operation index. Failed edits leave source, history and dirty state intact.

## 5. Persistent identity behavior

Editing, moving and renaming preserve the node ID. Insert takes a caller-provided fresh ID. A transaction reserves original and newly used IDs even if those nodes are removed during the batch. Duplication gives every copied node a fresh, collision-checked ID generated from 128 bits of OS randomness. Undo and redo restore the exact committed IDs and order. Save and reopen preserve those IDs in the source.

## 6. Undo/redo implementation and tradeoffs

The session keeps up to 32 prior or redo snapshots in total, plus the current snapshot and a separate saved reference. A transaction that changes canonical bytes adds one entry. A new change discards the redo branch. An empty, failed or byte-equivalent transaction preserves it. Oldest history is evicted on overflow. Using immutable shared snapshots makes restoration independent of inverse-command logic and retains the authored tree and bytes per snapshot. The history cap bounds retained source bytes to roughly 32 MiB of canonical history plus model allocations and the current and saved states. Each transaction clones and validates one candidate, so a large document costs more to edit.

## 7. Referential integrity policy

No binding or mapping is implicitly dropped when its declaration changes. Renames, deletions and retyping can commit when the transaction explicitly repairs affected values, such as a binding target or typed action argument. Deleting a referenced Label requires an explicit repair. Duplication remaps a built-in node reference when its target was copied, preserves references outside the copy, and retains links to the shared application contract. The linked-subtree fixture tests both directions. [Linked subtree](../../crates/tectui-core/tests/fixtures/linked-subtree.tectui)

## 8. Dirty-state tracking

Dirty state compares canonical content to the saved snapshot, even when that snapshot has left undo history. A newly created session is dirty. An undo that restores saved bytes clears dirty state. A redo or new branch is dirty when its content differs from the saved state. Failed operations and saves preserve it. Successful Save As updates both the saved snapshot and the current source path without clearing history.

## 9. Save and replacement guarantees

A validated session stages canonical bytes in a unique file beside the destination, writes and syncs the staged file, and then publishes the file. The existing source is never opened for truncation. Canonical no-op saves compare the baseline and skip any write. Saving valid noncanonical source explicitly normalizes it. Save As requires a fresh destination, including at publication time. Temporary files were removed after injected partial writes, source conflicts, create-only collisions and a real Windows replacement failure.

The operation has a single publication step for existing-file replacement on the tested volumes. Data is synced before publication. Parent-directory metadata is not synced, so power-loss durability was neither promised nor tested. The OS may deny temporary cleanup after termination or certain filesystem errors. [Save API and guarantees](../specification/EDITING.md#save-save-as-and-conflicts)

## 10. External modification conflict handling

The session compares exact raw source bytes from open or save against live bytes. Formatting-only changes count. Source removal, changed bytes and non-file replacement return `FILE_CONFLICT`. The overwrite path repeats the comparison immediately before replacement and also checks the permission snapshot collected during the save. A byte-identical replacement has equivalent content for this policy. The final check and OS replacement are separate operations, so a concurrent writer can still modify or replace the path in that interval. Conflicts preserve all local state and can be resolved by deliberately reopening or choosing a fresh Save As path. There is no automatic merge or force-overwrite operation.

## 11. Test results and reproduction commands

Verification used the M1-02 working tree based on `58a3bcb`. With default features each run passed **32 tests** across 4 unit, 11 document, 9 editing and 8 persistence tests. Each host exercised its filesystem-specific case. Zero tests failed or were ignored. With default features disabled, 12 document and validation tests passed on each host. Editing and persistence tests are excluded in that configuration.

| Environment | Verified commands and filesystem |
| --- | --- |
| Windows 11 Pro for Workstations build 26300, x86_64 MSVC, Rust/Cargo 1.100.1 | Windows verification commands below. File tests used the native NTFS temporary directory. |
| Same Windows host, Rust/Cargo 1.94.0 | `cargo +1.94.0 test --locked --workspace` on NTFS. |
| Ubuntu 26.04.1 LTS, x86_64 GNU under WSL2 kernel 6.18.58.1, Rust/Cargo 1.97.1 | Linux verification commands below. Both display environment variables were unset. Test files used ext4 under the Linux home directory. The checkout was on the Windows-backed mount. |

Windows, from the repository root

```powershell
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo +1.94.0 test --locked --workspace
cargo test --locked --workspace --no-default-features
cargo tree --locked --workspace -e normal,build
cargo tree --locked --workspace --no-default-features -e normal,build
cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc
```

Linux, from the repository root inside WSL

```sh
unset DISPLAY WAYLAND_DISPLAY
export TMPDIR="$HOME"
findmnt -no FSTYPE -T "$TMPDIR"
cargo check --locked --offline --workspace --all-targets
cargo test --locked --offline --workspace
cargo test --locked --offline --workspace --no-default-features
cargo tree --locked --offline --workspace -e normal,build
cargo tree --locked --offline --workspace --no-default-features -e normal,build
cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-unknown-linux-gnu
```

Set `TMPDIR` to a writable Linux-native filesystem for this evidence. Test cases create isolated temporary directories. Offline commands require the locked dependency cache. [Editing tests](../../crates/tectui-core/tests/editing.rs) · [Persistence tests](../../crates/tectui-core/tests/persistence.rs)

## 12. Platform-specific filesystem limitations

On NTFS, successful save and reopen were verified, and a handle that denied delete sharing caused actual replacement failure. The original file and session survived, and the retry succeeded after closing the handle. On ext4, a previously open reader retained the old bytes after replacement, ordinary mode bits were kept, and a final symlink was rejected. An initial WSL attempt using the Windows-backed mount exposed different handle and mode behavior. The Linux result is for ext4 only.

Unix preservation covers ordinary permission bits. Windows replacement creates a file with creation permissions. File-specific ACLs, ownership, timestamps, hard-link relationships, alternate streams and extended attributes are outside the preservation contract. Path checks and same-directory staging assume a trusted destination directory. macOS, network filesystems and power interruption were outside this verification.

## 13. Dependency independence and licensing verification

The workspace still has one production crate. The default feature adds `getrandom` 0.4.4 and `tempfile` 3.27.0. The observed Windows support graph uses Windows filesystem bindings, and the Linux graph uses `rustix`, `linux-raw-sys` and `libc`. Both graphs, including build dependencies, are free of Masonry, Studio, Winit, Wgpu, Vello, AccessKit, native GUI libraries and mandatory async runtimes. The no-default-features graph on both hosts retains the M1-01 dependency list.

The package remains MPL-2.0 and new Rust files carry MPL-2.0 notices. The two new direct dependencies declare MIT or Apache-2.0. Cargo metadata confirms the package and dependency declarations. Studio's separate license and the M0 spike remain independent. [Cargo lockfile](../../Cargo.lock) · [ADR 001](../adr/001-split-licensing.md)

## 14. Remaining limitations and open decisions

History is session-local. The core supports strict committed documents with temporary incomplete state confined to a batch. Studio still needs its own form-level draft and conflict presentation. Resource paths retain the M1-01 lexical validation, with actual filesystem containment and decoding open. Save As leaves relative asset paths as authored. Masonry remains provisional, ADRs 002–004 remain Proposed, and accessibility, IME, native platform and full MVP verification retain their existing gates. [Acceptance traceability](ACCEPTANCE-TRACEABILITY.md)

## 15. Proposed M1-03 implementation task

After separate authorization, implement the read-first CLI as a headless consumer. Wire `new` to create a minimal validated V1 file with create-only publication. Wire `inspect` and `validate` to the shared reader and expose versioned machine-readable output with stable fields, diagnostics and exit behavior. Exercise the actual binary against valid, noncanonical, malformed and incompatible fixtures. Acceptance requires that read commands leave bytes untouched, `new` never clobbers an existing file, JSON stdout parses as documented, and I/O or validation failures use the documented stderr and exit paths. [M1-03 work item](IMPLEMENTATION-PLAN.md#m1--portable-source-edits-and-cli-read-path)
