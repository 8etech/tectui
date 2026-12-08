# Rust application contract and bindings

M1-01 implements the source declarations, binding directions and action mapping checks. Execution semantics and the Rust application API remain proposals. [V1 document specification](DOCUMENT.md#bindings-and-mappings) · [AGENTS.md](../../AGENTS.md)

## Contract

The source document declares named properties and actions with explicit value types. This is the only public bridge required between presentation and business logic. A Rust application can load and implement that contract without constructing widgets, knowing their internal IDs, or linking editor code. The document cannot call an arbitrary Rust method, shell command or network endpoint; it may request only explicitly registered actions.

For MVP, support string and bool application state and typed action arguments, with other primitive types added only as required. Specify type names, integer/numeric representation, absence, defaults and conversion behavior in the accepted schema. No arbitrary Rust type serialization or reflection is needed. State values in the preview must satisfy the same contract as real application values.

## Ownership and initialization

The application state store owns the authoritative values. On instantiation, supply validated initial values before exposing interactive widgets, or use explicitly documented schema defaults. Reject missing required values, wrong types and missing required action registrations with actionable diagnostics. A preview uses an isolated sample store and mock handlers. Transient widget state such as focus, composition buffer and cursor remains separate.

For the initial API, actions are named, registered handlers with a documented argument list. Define whether a handler is optional or required; do not silently ignore an unregistered required action. Optional actions, if supported later, must have explicit semantics. Do not log secret values by default.

## Binding modes

| Mode | Semantics |
| --- | --- |
| One-way (default) | Store to widget property; app updates invalidate dependent widget properties |
| Two-way (explicit) | Store to widget and eligible user edits back to the store, only where the registry permits it |

No implicit coercions. The MVP does not need arbitrary formulas, dynamic evaluation, or expressions that invoke functions. Event arguments may refer to declared state properties and, where explicitly typed by the widget schema, event payload fields. Typed literals may be supported if useful. Prefer a minimal fixed set of argument sources.

For the reference form, entering `alice` in the input updates `username`; clicking Connect evaluates the declared arguments from the current committed store and delivers `connect("alice")` once. A later app update to `status` updates the label. The checkbox synchronizes `remember`. Programmatic updates to widget values must not masquerade as user gestures or recursively trigger the same two-way write. Define handling for editing/commit timing, IME composition, validation, equality suppression and cursor preservation. The acceptance form must demonstrate that clicking submit reads the latest committed text, not a stale value.

## Update and event ordering

Proposed MVP transaction: deliver an input event to the target widget; collect and validate resulting state writes; commit them on the UI context; evaluate named action arguments against committed state; dispatch action; propagate resulting updates; invalidate layout/render/accessibility as required. Avoid reentrant mutation and nested action dispatch by queuing updates according to a documented ordering. Failed updates leave previous valid state intact. Multiple unrelated writes should be batchable when it improves consistency.

A handler must not block the GUI event loop. Provide a thread-safe sender or equivalent scheduling mechanism for workers to submit typed updates. Document closure lifetimes, ownership and what happens if a window or application closes before an update arrives. Do not require an async executor in document or compiler crates. The runtime may integrate with applications using different async models. Errors must be surfaced through a documented error path, not swallowed or represented as fabricated success values.

## Dynamic and typed interfaces

Implement a minimal runtime loading path before committing to public code generation syntax. The dynamic path validates values and handlers at runtime. The eventual generated interface maps the same contract to Rust types, setters/getters as appropriate and action registration. Both paths must share the same underlying semantics. Generated bindings are derived artifacts, not manually maintained sources.

Illustrative desired ergonomics:

```rust
tectui::include_ui!("connection.tectui");
// Exact API is intentionally undecided.
// Generated contract exposes typed properties and connect(String).
```

Prefer build-time generated code or another deterministic integration that gives clear diagnostics. Changes to layout, color, labels and widget identity must not change the public contract unless they modify declared properties/actions. Renaming an action or changing argument types is a contract change. Define escaping/collision handling between document identifiers and Rust identifiers. Never overwrite user-authored Rust files. Generated code must not evaluate document-supplied executable source.

## Acceptance and failure cases

Test initial state, invalid state type, missing required property/handler, action arity/type mismatch, input-to-store and store-to-input, action exactly once, latest committed values, equality suppression, no synthetic click on programmatic update, asynchronous status update, destroyed window updates, isolated mock preview, and layout-only changes preserving the generated contract. A typed-path compile-pass and compile-fail fixture should be added once generated bindings exist. If code generation is deferred beyond the first dynamic runtime slice, explicitly schedule its completion or document any maintainer-approved MVP scope decision.
