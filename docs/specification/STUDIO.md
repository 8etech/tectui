# TectUI Studio: visual authoring environment

Status: proposed interaction requirements. AutoCAD is the inspiration for tool organization, not a visual identity to copy.

## Workspace

```text
+------------------------------------------------------------------+
| File / Save / Undo / Redo                       document title   |
| Home | Insert | Layout | Appearance | Bindings | Events | View    |
| [Common tools] [Selected context] [Relevant commands] [Preview]  |
+----------------+-------------------------------+-----------------+
| Object tree    | Design canvas                 | Inspector       |
| Window         |                               | Properties      |
|   Column       |   [ Actual runtime preview ]  | Layout          |
|     Label      |   [ Editor overlay         ]  | Bindings        |
|     TextInput  |                               | Events          |
|     Button     |                               |                 |
+----------------+-------------------------------+-----------------+
| Diagnostics / Action log / status / zoom                          |
+------------------------------------------------------------------+
```

The ribbon is the primary discoverability mechanism. Do not replace it with a single enormous widget sidebar or a menu-only interface. Prioritize frequently used commands, visible grouping, labels, keyboard shortcuts and clear selection-dependent availability. Contextual panels adapt to the selected object. Avoid copying AutoCAD assets or branding. Panel docking/customization and a command line can wait until the core workflow works.

## Ribbon requirements

| Tab | MVP tools | Later tools |
| --- | --- | --- |
| Home | Select, duplicate, delete, undo/redo, common insert commands | Clipboard across documents, selection filters |
| Insert | Window-appropriate controls, row/column containers | Components, assets, custom widget catalog |
| Layout | Reorder, move to container, spacing, padding, alignment, size constraints | Grid, anchors, distribution and relational constraints |
| Appearance | Supported literal text/color properties and schema defaults | Theme/style editor, tokens, visual states |
| Bindings | Declare properties, inspect types, map widget properties | Advanced typed expression tooling if approved |
| Events | Declare actions, map events, choose typed argument sources | Richer event schemas |
| View | Design/Preview, zoom/fit, diagnostics, panel visibility | Multiple viewports, advanced inspectors |

Only show tools that work, or clearly mark unavailable functionality. All persistent operations share editor commands. Metadata can describe labels, shortcuts, applicability and invocation; do not hardcode a separate mutation implementation per toolbar. Validate commands at execution even if UI availability predicates were wrong.

## Core editing behavior

New creates a valid empty window or default container. Open validates the document and shows diagnostics; failure preserves the current session. Save/Save As uses the canonical serializer and atomic file replacement. Prompt on dirty close or destructive document switch. Detect external modifications before overwriting and offer safe explicit resolution; no silent lost updates. Undo/redo spans persistent edits, not zoom, hover or selection. Dirty state should compare to the saved history position or saved semantic revision, including undo back to saved state.

M1-02 provides the headless session that Studio will use. Save checks the source baseline and Save As is create-only. Studio still needs to connect its controls, draft interactions, and conflict messages to that API. [Editing and persistence API](EDITING.md)

Selection is shared between canvas, hierarchy, inspector and contextual ribbon. Selecting an off-canvas or hidden node through the hierarchy must remain possible. MVP can support single selection first; multi-selection is required when an operation actually exposes it. In multi-selection, mixed property values must be indicated, not collapsed to one value until a user explicitly edits them. Use stable node IDs for tree and canvas synchronization.

Drag/insert tools use the parent container's layout rules. For a column, dragging a child changes order or parent; it must not assign absolute pixel positions. Show insertion targets and valid drop indicators. Invalid drops leave the document unchanged. Resize handles should change supported dimensions or constraints, not introduce unsupported geometry. Pointer feedback is transient; commit one undoable operation when the gesture ends. Escape cancels. Keyboard alternatives must exist for core operations.

## Inspector and contract editing

Populate editable properties, allowed value types, defaults and events from the shared registry. Show useful validation near the affected field and in diagnostics. Distinguish authored, default and bound values. Binding creation lists only compatible properties and allowed directions. Action mapping lists declared actions and compatible argument sources. Changing or removing a declaration with existing references must be rejected or performed as an explicit transaction with a clear impact summary. Do not require editing JSON manually to complete the MVP workflow.

## Preview

Design mode renders the actual runtime but intercepts canvas gestures for selection, movement and resizing. Interactive preview routes pointer/keyboard events to real widgets. Use an independent sample state store and mock actions with a visible log. Switching modes does not save live values or invoke real application handlers. Preview reset restores declared fixture values and clears transient state. The editing overlay is never distributed as part of application widgets.

Define behavior for invalid drafts: show actionable diagnostics and, if a last-known-good preview is retained, visibly mark it stale. Never present a stale preview as the current document. Preserve selection on unrelated edits where practical; rebuilding a small preview tree is acceptable initially if fidelity and isolation are preserved.

## Accessibility and responsiveness

Studio itself must support usable keyboard focus/navigation, meaningful names for primary controls and visible disabled/selected states. Account for desktop scaling and smaller window sizes. Ribbon overflow must not make required tools unreachable. Preview scaling should not alter the authored logical dimensions. Test input coordinate transforms, scrolling, zoom and resize with the chosen runtime foundation.

## MVP demonstration

Starting from a new document, a tester uses actual ribbon tools to insert a layout and all reference controls, configures labels, creates bindings and an action, rearranges a control using visual input, performs undo/redo, previews with mock data, saves and reopens. A CLI change is then visible after reopen. Record both UI actions and actual document/runtime outcomes. A mock editor shell or a functional command inaccessible from its intended controls does not satisfy this demonstration.
