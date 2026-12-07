# Editable interface document

Status: proposed v1 semantic baseline; exact syntax is not frozen. Governing requirements: [AGENTS.md](../../AGENTS.md).

## Model

The editable `.tectui` file is UTF-8 JSON, not generated Rust. One root window is sufficient for the MVP. The document declares a format version, display name, application interface contract and ordered node tree. Each node has a persistent identifier, a registered widget type, optional display name, typed literal properties, children where allowed, property bindings and event mappings. Layout configuration belongs to container/child properties as defined by widget metadata. Resource references are logical or document-relative, never absolute machine paths.

Persistent IDs are opaque and unique within a document. The editor generates them, preserves them on moves, renames and save/reopen, and assigns fresh IDs when duplicating nodes. Do not use a display name, tree index or geometry as identity. The exact ID encoding is an open ADR. A future reusable component may have scoped definition IDs and separate instance identities; do not pre-implement a component system for the MVP.

## Illustrative fixture

The following is a candidate shape for the Connection Form. The validator and registry must agree on exact property names, allowed values and required fields before the schema is declared stable. No runtime implementation is implied.

```json
{
  "version": 1,
  "name": "Connection Form",
  "interface": {
    "properties": {
      "username": "string",
      "remember": "bool",
      "status": "string"
    },
    "actions": {
      "connect": {"arguments": ["string"]}
    }
  },
  "root": {
    "id": "window",
    "type": "Window",
    "properties": {"title": "Connection Form", "width": 480, "height": 320},
    "children": [
      {
        "id": "form",
        "type": "Column",
        "properties": {"padding": 16, "gap": 8},
        "children": [
          {"id": "prompt", "type": "Label", "properties": {"text": "Username"}},
          {"id": "username_input", "type": "TextInput", "bindings": {"value": {"property": "username", "mode": "two_way"}}},
          {"id": "remember_check", "type": "Checkbox", "properties": {"text": "Remember username"}, "bindings": {"checked": {"property": "remember", "mode": "two_way"}}},
          {"id": "connect_button", "type": "Button", "properties": {"text": "Connect"}, "events": {"clicked": {"action": "connect", "arguments": [{"property": "username"}]}}},
          {"id": "status_label", "type": "Label", "bindings": {"text": {"property": "status", "mode": "one_way"}}}
        ]
      }
    ]
  }
}
```

Fixture initial values may be provided by Rust or an explicit preview fixture. They are not automatically persisted from a live UI. A real implementation must define default/required initialization and the optional-value policy as specified in BINDINGS.md.

## Registry and types

The shared registry describes stable widget identifiers, property types/defaults, writable and bindable flags, supported binding directions, event payload types, child constraints and editor metadata. The registry drives validation, Studio and CLI inspection. MVP value types should be limited to what the fixture requires plus necessary numeric layout values, colors and enums. Reject non-finite or out-of-range numbers and implicit lossy conversions. Validate enum values. Define null/absence distinctly if null is supported. Styling may initially be explicit typed properties; do not invent a CSS cascade before a styling ADR.

For a bound property, define a single source of truth. The proposed MVP rule is to reject a simultaneous literal and binding for the same property instead of silently choosing precedence. Unbound properties use the authored value or the schema default. The compiler resolves defaults without mutating the source merely to fill them in.

## Structural and semantic checks

- Parse UTF-8 JSON strictly; reject duplicate object keys rather than silently collapsing them, unsupported versions, invalid core fields and over-limit inputs.
- Require one valid root and unique IDs; preserve order of child arrays; enforce allowed parent/child kinds and child count rules.
- Require registered types, known properties, valid literals and legal layout dimensions.
- Resolve all property/action references and ensure matching types, permitted directions and argument arity.
- Reject detectable binding cycles, unsupported required extensions and unsafe resource references.
- Distinguish document errors from absent application implementation at runtime and incomplete draft editing state.

Diagnostics should include stable code, severity, human message, JSON-pointer-like path, node ID where known, and location where available. Sort diagnostics consistently. Proposed examples: DOC_VERSION_UNSUPPORTED, DOC_DUPLICATE_ID, PROP_UNKNOWN, BIND_TYPE_MISMATCH, ACTION_UNKNOWN, RESOURCE_PATH_ESCAPE. Exact codes are to be stabilized before external automation relies on them.

## Editing and persistence

Canonical serialization is deterministic: fixed field ordering, stable ordering for unordered maps, preserved ordered children, consistent whitespace and final newline. Define a canonical formatting rule and test serialize/parse/serialize byte equality. Opening and saving an already canonical valid document with no edits should be byte-identical. Noncanonical imports may normalize on explicit save; report that behavior. An edit should preserve unrelated data and safe extension metadata. Do not save transient geometry, editor state, undo history, runtime values or credentials.

Commands validate their preconditions and resulting model; failed operations leave data and history untouched. A removal that invalidates references must be rejected or resolved in an explicit composite transaction. Draft states may be temporarily invalid semantically, but must remain structurally safe; distinguish draft saving from strict compilation/CLI validation. Document the policy before allowing such states. Atomic writes use a temporary file in the target directory and platform-appropriate replacement, with clear errors and preservation of the prior valid file on failure. Consider external file modifications and stale edit conflicts; never overwrite them silently.

## Compatibility and extensions

Require explicit format version. A supported migration creates a validated new representation and does not overwrite the old source without explicit save. Unknown core semantics fail rather than degrade silently. Define an extension namespace and how required versus optional extensions are declared; preserve optional unknown data on supported round trips. Extensions are data, not permission to execute code. Reject unknown required widgets/extensions. Keep schema fixtures and migration tests versioned. Initial pre-1.0 changes are allowed with documented migration/compatibility effects, not silent breakage.

## Assets and deployment

Only approved local relative asset references in MVP, with containment checks that account for symlink escapes. No automatic network loading. Bound file count/size and decode work. A compiled or embedded representation may be produced for shipping the Rust application, but is derived from the editable document. A self-contained archive with assets is deferred until the source model is stable. Specify its resource policy before implementation.

## Required tests

Canonical round trip, no-op save, ordering, rename/move identity, duplicate identity regeneration, rejected invalid transaction, reference repair/removal, unsupported version, duplicate keys/IDs, invalid properties, binding mismatch, optional extension preservation, unsafe assets, save failure and migration when the second version is introduced. Add golden fixture tests for the registry/format once accepted.
