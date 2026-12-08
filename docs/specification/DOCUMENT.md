# Editable interface document

Version 1 is implemented for the M1-01 headless slice. The format is pre-1.0. Changes that affect valid files or their meaning require documentation and an explicit compatibility decision. The [Connection Form fixture](../../crates/tectui-core/tests/fixtures/connection-form.tectui) is the canonical example. [Governing requirements](../../AGENTS.md)

## Document shape

A file is one UTF-8 JSON object. Core records use named fields and reject unknown fields and duplicate object members. JSON object order has no input semantics. Version 1 rejects comments and trailing commas. Omitted fields below use their stated defaults. Explicit `null` is accepted inside arbitrary extension data.

| Root field | Meaning |
| --- | --- |
| `version` | Required integer `1`. Other integer versions are unsupported. |
| `name` | Required display name. Nonblank, up to 256 UTF-8 bytes. |
| `interface` | Optional declaration object with optional `properties` and `actions` maps. Empty by default. |
| `resources` | Optional map of resource keys to objects with a required relative `path`. Empty by default. |
| `root` | Required Window node. |
| `extensions` | Optional map of namespaced extension entries. Empty by default. |

A node has required `id` and `type`, an optional nonblank display `name` up to 256 UTF-8 bytes, and optional `layout`, `properties`, `bindings`, `events` and `children`. Empty layout and collections are the defaults. Children are ordered. Persistent IDs contain 1–64 ASCII letters, digits, underscores or hyphens, and are unique and case-sensitive within a document. The spelling is opaque to readers. Renames and moves preserve identity. Display names, positions and runtime handles carry no persistent identity.

Application property names, action names and resource keys are case-sensitive ASCII identifiers up to 64 bytes. They start with a letter or underscore and continue with letters, digits or underscores. An application property declaration is the string `"string"` or `"bool"`. An action declaration is an object with an optional ordered `arguments` list of those type names. An omitted list has zero arguments. The document declares a contract; it contains no executable actions or live application values.

## Registry and layout

The portable registry is available to Rust consumers through `tectui_core::registry`. It provides stable type, property, and event identifiers, schema types and defaults, child rules, supported directions, create/inspect labels and categories.

| Type | Allowed children | Literal properties and defaults | Events and typed payload fields |
| --- | --- | --- | --- |
| Window | Zero or one Row or Column, root only | `title` empty, `width` 480, `height` 320, optional `icon` resource key and `background` color | None |
| Row, Column | Any number of non-Window built-ins | Optional `background` color | None |
| Label | None | `text` empty, optional `color` | None |
| Button | None | `text` empty, optional `color` | `clicked` with no payload |
| TextInput | None | `value` and `placeholder` empty, optional `labelled_by` ID of a Label and `color` | `changed` with string `value` |
| Checkbox | None | `text` empty, `checked` false, optional `color` | `changed` with bool `checked` |

Window initial sizes are integer logical units in 1–16,384. Colors are strings with six or eight hexadecimal digits following `#`, in RRGGBB or RRGGBBAA order. Source color spelling is preserved. A TextInput label reference uses the Label's persistent ID even when the label text itself is bound. Native provider support for that relation has its own acceptance requirements.

Row and Column may specify `padding`, `gap`, and cross-axis `align` under `layout`. Lengths are unsigned integer logical units in 0–16,384. The proposed defaults for runtime lowering are zero padding and gap and `start` alignment. The alignment enum also accepts `center`, `end`, and `stretch`. Any non-root widget may specify integer `grow` weight 0–100, default 0, for extra space along its parent's linear axis. Constraints `min_width`, `max_width`, `min_height`, and `max_height` apply to any widget, using the same logical range. Default minimum is zero and absent maximum expresses no authored upper bound. Minimum cannot exceed maximum. Studio transforms and runtime measurements are outside the source.

## Bindings and mappings

A binding is keyed by the target widget property and contains a required application `property` name. Omitted `mode` defaults to `one_way`. The string `two_way` must be explicit and is legal only for TextInput `value` and Checkbox `checked`. Those two properties also accept one-way bindings. Other one-way targets are `title`, `text`, and `placeholder` where present in the registry. The app and widget types must match. A property cannot have both a literal and a binding. Source defaults are metadata and are never materialized during a round trip.

An event mapping is keyed by a supported widget event and contains an `action` name and optional ordered `arguments`. An argument is an object with exactly one of `property` (a declared application property) or `event` (a field on that event's registry payload). The order, length and types must match the action signature. The contract has no expressions or arbitrary writes between application properties. A two-way binding is one synchronization pair against the application store; there is no authored expression graph that can form a dependency cycle. Runtime initialization, feedback suppression, action dispatch and composition timing are separate from parsing. [Binding specification](BINDINGS.md)

## Extensions and resources

An extension key is a lowercase dotted namespace, such as `org.example`. Segments start with an ASCII lowercase letter and can continue with lowercase letters, digits and hyphens, with no trailing hyphen. An entry contains required `data` with any JSON value within the stated limits and an optional boolean `required`, default false. The built-in portable core understands no extension namespaces. It preserves optional payloads as opaque data and rejects any required entry. Core fields cannot be injected from extensions.

Resources are declarations. A typed resource property names a declared key. The lexical policy allows relative paths made of slash-delimited segments of ASCII letters, digits, underscores, hyphens and periods. A path is at most 512 bytes and a segment at most 128. Empty segments, leading or trailing dots in segments, traversal, drives, backslashes, colons, URLs, encoded escapes, and Windows device stems such as CON, AUX, NUL, COM1 and LPT1 are rejected. No assets are opened. A later filesystem resolver must enforce root containment against symlinks, junctions and races before opening any file.

## Input limits and diagnostics

| Limit | Value |
| --- | --- |
| Source and canonical output size | 1,048,576 bytes each |
| Nested JSON containers | 48, with the root counted |
| JSON values | 16,384, counting containers and scalars, excluding property names |
| Decoded object key, decoded string value | 128 and 65,536 UTF-8 bytes respectively |
| Escaped JSON pointer | 1,024 UTF-8 bytes |
| Nodes | 1,024 |
| Arguments in a declaration or mapping | 16 |

Use `parse(&[u8])` for a structurally checked `ParsedDocument` and `validate()` to obtain a `ValidatedDocument`. `load(&[u8])` performs both and preserves the stage in `LoadError`. Parsed and validated wrappers expose read-only source references. Canonical bytes are available from a validated document. No filesystem, renderer, external library, network, or application action is invoked by the core.

Structural parsing returns the first diagnostic. Semantic validation collects errors where it can continue safely and sorts by escaped JSON pointer then code. Each diagnostic has a stable code, severity, message, JSON pointer, optional node ID, and optional one-based line and byte column. The empty pointer denotes the document. Semantic locations usually point to the start of the corresponding source value. Missing fields and errors with no source span may lack an exact location. Message wording is for humans and may change.

| Codes | Meaning |
| --- | --- |
| `DOC_UTF8`, `DOC_JSON`, `DOC_DUPLICATE_KEY` | Invalid encoding, invalid JSON grammar, or a repeated decoded object name |
| `DOC_VERSION_UNSUPPORTED`, `DOC_UNKNOWN_FIELD`, `DOC_SCHEMA` | Unsupported integer format version, unrecognized core field, or mismatched source shape/type |
| `DOC_LIMIT`, `DOC_SERIALIZE` | Input/representation exceeds a limit, or canonical serializer failed |
| `DOC_NAME`, `DOC_SYMBOL`, `DOC_NODE_ID`, `DOC_DUPLICATE_ID` | Invalid display name, contract/resource key, persistent ID, or reused ID |
| `WIDGET_ROOT`, `WIDGET_UNKNOWN`, `WIDGET_CHILD_COUNT`, `WIDGET_CHILD_TYPE` | Unsupported root, unknown widget, or illegal child count/type |
| `PROP_UNKNOWN`, `PROP_TYPE`, `PROP_VALUE`, `PROP_LABEL_REFERENCE` | Invalid widget property, primitive type, literal value, or Label ID reference |
| `LAYOUT_FIELD`, `LAYOUT_RANGE` | Layout field unavailable in that context or a value/range is invalid |
| `BIND_LITERAL_CONFLICT`, `BIND_DIRECTION`, `BIND_PROPERTY_UNKNOWN`, `BIND_TYPE_MISMATCH` | Conflicting literal, invalid direction, missing state reference, or incompatible source type |
| `EVENT_UNKNOWN`, `ACTION_UNKNOWN`, `ACTION_ARGUMENT_COUNT`, `ACTION_ARGUMENT_REFERENCE`, `ACTION_ARGUMENT_TYPE` | Unsupported event, missing action, incompatible argument count, source, or type |
| `EXTENSION_NAMESPACE`, `EXTENSION_REQUIRED`, `RESOURCE_PATH_UNSAFE`, `RESOURCE_UNKNOWN` | Invalid extension name, unsupported required extension, unsafe relative path, or unresolved resource key |

## Canonical output and compatibility

Output uses UTF-8, two-space indentation, LF line endings and one final LF. Record fields use fixed schema order, visible in the canonical fixture. Map keys sort lexically, including maps nested in opaque extension data. Ordered child, argument and extension arrays retain order. Optional empty collections, empty layout/interface, default `one_way` mode and false `required` are omitted. Explicit authored widget or layout values are retained even if they match defaults. JSON strings may be re-escaped and numerically equivalent tokens may normalize. Opaque JSON numbers retain their numeric value without conversion through a floating-point type.

A canonical document is byte-stable across load/write/load/write and preserves persistent IDs and references. Noncanonical input may normalize when explicitly serialized by the caller. There is no V0 reader and no automatic migration. Supported future migrations must be explicit. The byte-based parser and serializer perform no filesystem I/O. The editing feature provides transactions, history, file saves and external change checks through a separate API. [Editing and persistence](EDITING.md)
