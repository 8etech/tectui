# System architecture

Status: proposed boundaries. See [AGENTS.md](../../AGENTS.md) and [the decision register](../adr/README.md).

## Logical components

```mermaid
flowchart LR
    Studio[Studio shell and overlays] --> Editor[Editing engine]
    CLI[CLI] --> Editor
    Editor --> Model[Document model and schema]
    CLI --> Compiler[Validator and compiler]
    Model --> Compiler
    Compiler --> IR[Validated representation]
    IR --> Runtime[Retained runtime]
    IR --> Generator[Binding generator]
    Generator --> App[Rust application]
    App <--> Runtime
    Studio --> Host[Preview host]
    Host --> Runtime
    Runtime --> Platform[Layout, widgets, rendering, OS]
```

Arrows describe data and service use, not mandatory Cargo crate edges. Compiler and runtime may share a lower-level representation. The editor must not be required by deployed apps.

| Layer | Owns | Must not own |
| --- | --- | --- |
| Document/schema | Persistent nodes, types, metadata, serialization | GPU or OS handles, widget interaction state |
| Editing engine | Transactions, undo/redo, mutation rules | Rendering, app actions, Studio-only panel state |
| Compiler | Diagnostics, lowering, contract generation | UI event loop, mutable editor session |
| Runtime | Live instances, focus, events, binding updates | Source file mutation, editor history |
| Platform/rendering | OS integration, drawing, text, accessibility adapters | Business logic or document versioning |
| Studio | Selection, ribbon, preview lifecycle, inspector | Independent widget implementations |
| CLI | Local command dispatch, I/O, diagnostics | Duplicate validation and editing rules |
| Application | Business state, effects, handlers | Editor internals or renderer implementation details |

## Lifecycle and state

Document load: parse with limits, validate structural and semantic constraints, resolve approved resources, lower into a validated representation, instantiate runtime nodes and register bindings. Report errors before executing application actions. On teardown detach event sources and pending work from the destroyed UI instance.

Use three distinct identity/state domains: persistent document node IDs, runtime instance IDs, and declared application property/action names. Runtime instance identity is not an on-disk node ID when a definition is instantiated repeatedly. Selection and undo history live in the editor session. Application values are never serialized back to the document as a side effect of input.

The runtime should maintain a retained tree, mark invalidated layout/render/accessibility state and schedule frames on demand. Avoid polling idle interfaces. UI mutation occurs on the UI thread or appropriate event-loop context. Background work transfers typed updates through an explicit bridge; closing a window invalidates stale update targets.

## Layout and rendering

Parent containers own layout. Separate measure and arrange where the chosen foundation allows. Use logical units and an explicit device scale. Minimum size, preferred size, available space, text wrapping, overflow, and clipping rules must be defined before broad widget expansion. The initial row/column contract should support flexible sizing, spacing, padding, alignment and min/max constraints. The runtime exposes resolved geometry and hit testing to Studio and tests. It must not expose arbitrary renderer internals as the durable public API.

Use the same layout, measurement, widget behavior and paint implementation in Studio and the app. Preview may use a different surface or host window; document any platform-dependent differences and demonstrate that geometry and input semantics remain equivalent.

## Transactions and validation

Editor commands operate on stable IDs. A transaction either applies completely or leaves the original document unchanged. Validate resulting model invariants, emit affected IDs/paths and update dirty/history state only on success. Continuous drag feedback is transient until committed. Undo/redo restores semantic document state, including references, not just rendered geometry. The CLI uses the same command implementation and validation pipeline without an interactive history requirement.

Define structural errors separately from repairable authoring diagnostics: the editor can display an unbound action during a draft if explicitly supported, but invalid deployable contracts must not compile. Make the strict/draft policy explicit, not a hidden permissive mode.

## Public boundary and dependencies

Keep runtime foundation types out of serialized schemas and public application contracts. Public API exposes supported operations, typed values and events. Do not create speculative backend interfaces unless a real use case or feasibility spike demonstrates the need. A small internal adapter is preferable to either widespread dependency leakage or an elaborate universal abstraction.

The reusable framework and runtime use MPL-2.0. The production Studio application uses GPLv3 and may depend on framework code. Framework libraries stay independent of Studio-specific code. [ADR 001](../adr/001-split-licensing.md)

Use a Cargo workspace with headless document/editor/compiler code. Introduce crate splits only when they protect a real dependency boundary. The runtime must build without Studio, and document validation must be possible without a window system or GPU. Confirm via Cargo feature/dependency inspection and builds, not diagram claims.

## Error and trust boundaries

Treat files, assets, extension metadata and supplied values as untrusted. Bound document depth, sizes, counts and resource decoding; reject unsafe paths and network loading by default. Never execute a project's build scripts, dynamic libraries or action handlers merely to display the document. Avoid storing secret application values in diagnostics or preview data. Distinguish application handler failures, document errors, unsupported widgets and platform failures.

## Open decisions

Runtime foundation, preview hosting approach, actual crate split, type-model representation, layout defaults, compilation strategy, asynchronous queue design and resource limits remain unresolved until the planning/spike process. Record alternatives and evidence; do not claim this document specifies concrete Rust signatures.
