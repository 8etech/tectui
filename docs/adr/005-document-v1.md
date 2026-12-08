# ADR 005 — Portable V1 source and validation boundary

- Status — M1-01 implementation approved as the working document foundation
- Date — 2026-12-07
- Scope — Editable JSON, portable built-in metadata and headless loading

## Decision

Use a single portable core crate for the authored model, built-in registry, parser and validator. Use Serde for typed record decoding and output. A bounded structural pass verifies JSON structure, duplicate decoded member names, version and record shapes before typed decoding. Keep structural and semantic errors distinct. A validated wrapper exposes read-only authored data and canonical bytes. A consumer cannot obtain that wrapper by constructing unchecked model records.

Use one Window root with an optional linear container. Node identity uses document-unique opaque ASCII tokens. Child and argument lists are ordered. Layout has a dedicated record with bounded integer logical lengths and grow weights. Registry metadata supplies property types, defaults, child rules, legal binding directions, action payload fields and editor labels. Leave authored values unchanged and normalize omitted versus explicit syntax defaults only where the format declares them equivalent.

Use string and bool application declarations. Action arguments select named state or a field from the mapped event's typed payload. The runtime will define when to read values and dispatch actions. Preserve optional namespaced extension data, including nested JSON and exact numeric values. Reject required extension namespaces until an implementation can honor them. Limit resources to named declarations with lexically portable relative paths. The later resolver must enforce containment against the actual filesystem.

## Alternatives and tradeoffs

- A generic JSON object tree followed by conversion to Rust structs is simpler to ingest. An ordinary map decode can silently collapse duplicate fields and lose the first occurrence. The structural pass checks every object, including opaque extension data, and records diagnostic locations. Layering typed decoding over the structural scan costs another pass over bounded input.
- A permissive typed reader would ease experimentation with formats. Strict core records make typos, invalid versions and unsupported semantics actionable. The reader rejects Serde's alternative positional record and tagged-object spellings where V1 requires named records and plain strings. Extensions supply a separate place for safely preserved unrecognized data.
- Letting a widget backend define the source schema would reduce the amount of upfront metadata. A portable registry lets Studio and the CLI share validation and inspection metadata with whichever runtime is selected.
- Fractional authored lengths and expression-based bindings could represent more cases. The V1 form fits bounded integer logical lengths, typed sources and explicit directions. Layout measurement, fractional DPI behavior and binding execution need separate evidence.

## Follow-up

Review the ID generation policy with editing commands in M1-02. Revisit limits with representative large documents, add migrations when a successor format needs them, and verify resource resolution, geometry and accessibility semantics in later slices. Any change to accepted V1 meaning or canonical output needs a compatibility decision. The runtime foundation, native preview hosting and dependency ADRs retain Proposed status.

[V1 specification](../specification/DOCUMENT.md) · [M1-01 implementation and evidence](../planning/M1-01-REPORT.md)
