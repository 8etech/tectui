# CLI and automation contract

Status: proposed command surface. Exact spelling may change before stabilization; do not document unimplemented commands as available.

## Goals

Allow a developer or coding agent to inspect, validate and modify the authoritative document without opening Studio. The CLI is a local process, not a service. It invokes shared document, editing and compiler APIs and performs no independent mutation or validation logic.

## Initial commands

| Command | Purpose | Milestone |
| --- | --- | --- |
| `tectui new FILE` | Create valid minimal source, refuse overwrite by default | M1 |
| `tectui inspect FILE --json` | Return hierarchy, properties, contract, format version | M1 |
| `tectui validate FILE --json` | Strict validation with diagnostics | M1 |
| `tectui schema --json` | Expose registered widget and contract metadata | M1 or M5 |
| `tectui insert FILE --parent ID --type TYPE --id ID` | Insert using editor transaction | M5 |
| `tectui set FILE ID PROPERTY VALUE` | Set a schema-typed literal | M5 |
| `tectui bind FILE ID.PROPERTY PROPERTY_NAME` | Establish explicit supported binding | M5 |
| `tectui render FILE --output FILE.png` | Render through the real runtime where supported | M5 |
| `tectui generate-bindings FILE` | Produce derived Rust API | M3 or M5 |

Plan additional edit operations such as remove, move and explicit event mapping using the same commands as Studio. Support a structured transaction input or patch API when a series of edits must be atomic; do not execute arbitrary scripts. No requirement to implement every CLI feature in M1.

## Output and errors

Human-readable output by default, machine-readable mode for automation. In machine-readable mode stdout contains only the documented JSON payload; progress and unrelated logs go to stderr or are suppressed. Proposed stable exit conventions: 0 success, 1 validation/operation failure, 2 invalid invocation, 3 I/O or platform failure. Decide exact codes and output version before stabilizing automation. Diagnostics carry code, severity, path/node and message. Avoid sensitive data in logs.

A CLI edit should read the existing file, validate appropriate preconditions, construct a transaction, validate the result, check for stale external edits, then atomically save. A failed command must leave the previous file intact. Prefer a dry-run or patch output for bulk edits. Do not mutate on inspect, validate, schema or render. Do not silently accept unknown property names or coerce an incompatible literal. Specify a typed value syntax (for example explicit JSON) so `false`, `"false"`, and numeric values are unambiguous. Do not execute project actions or fetch network assets when rendering.

## Headless procedures

A library test harness is separate from the shell interface but uses the same runtime. Provide fixture loading, node lookup, state read/update, synthetic input, focus/geometry inspection, observed action events and screenshot capture where feasible. Semantic clicks are useful for deterministic tests but do not replace coordinate hit testing or native input tests. Record platform/backend limitations. Return a nonzero result when a requested capability is unavailable rather than outputting a placeholder screenshot or success.

## Compatibility

Version machine-readable output and document supported commands and feature flags. Add tests for exit codes, JSON-only stdout, invalid invocation, no overwrite, invalid mutation rollback, deterministic output, and Studio/CLI equivalence. Do not require MCP, a network daemon, remote service or agent-specific runtime to operate the framework.
