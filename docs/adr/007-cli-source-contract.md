# ADR 007 — CLI source commands and output contract

- Status — Implemented for M1-03, submitted for maintainer review
- Scope — Read-first command-line interface and output compatibility

## Decision

Use one small workspace binary for local source commands. Reuse `DocumentSession::open` for strict file reads and the shared create-only save path for a validated V1 blank template. The root starts as a Window with one document-scoped ID. Keep the CLI separate from the editing, rendering and platform semantics it consumes.

Expose CLI JSON envelope version 1 independently from the source format. Keep machine diagnostics in an explicit CLI projection of core diagnostics. Embed the canonical authored document as the successful inspection payload. A JSON-mode read returns one result for accepted invocations, including document and file errors. Reject malformed invocations with human usage on stderr and exit 2. Preserve exit 1 for failed document or creation operations and 3 for I/O and platform failures.

## Alternatives and tradeoffs

- A permissive inspection path could display broken documents, but it would need a distinct recovery contract to distinguish partial data from valid authored source. Both read commands use the strict loader.
- Separate JSON structures for every document field could isolate CLI consumers from future V1 changes but would duplicate ordering and defaults. The versioned envelope explicitly nests the documented source format.
- A command parser dependency could help when the command surface grows. The current fixed grammar uses native OS paths and a small number of accepted forms. `schema --json` moves to M5-01, where its public shape can be verified alongside registry inspection.

## Licensing recommendation

Recommend MPL-2.0 for the standalone CLI because it directly supports the reusable framework. ADR 001 leaves the CLI designation to the owner. The package is private in Cargo and intentionally omits a license field. After an owner decision, record the designation and apply the corresponding package metadata and source notices before distribution. [Split licensing policy](001-split-licensing.md)

[CLI contract](../specification/CLI.md) · [Implementation report](../planning/M1-03-REPORT.md)
