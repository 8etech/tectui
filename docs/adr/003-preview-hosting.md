# ADR 003 — Preview hosting

- Status — Proposed
- Date — 2026-12-07
- Related work — F-07, M2, M4

## Proposed decision

Use the same retained widget implementations, text measurement, layout and rendering for standalone, Design and Preview. In the provisional Masonry design, mount the runtime as a subtree under a clipped viewport in one native host. Standalone uses the same runtime constructor directly. Studio owns selection, overlays and authoring gestures. Preview uses an isolated sample state and mock actions. [M0-01](../planning/M0-01-REPORT.md)

## Host boundary

Use a concrete host integration for viewport layout size, camera zoom/pan, mode, stable-ID geometry/hit tests and focus handoff. Keep native handles and render objects in the implementation. Document logical layout size, camera/clip and native DPI separately. The runtime owns live text, focus, event and accessibility state. In Design, Studio handles editing gestures and suppresses app actions. In Preview, the actual live widgets receive native input and expose accessibility. Application source and persistent documents stay outside these transient interactions.

## Alternatives and tradeoffs

A foreign shell using an offscreen texture could reuse the renderer but needs explicit focus, clipboard, IME, accessibility and event ownership across trees. Investigate it only for a concrete shell requirement. A separate native preview window can help diagnosis and cannot replace the in-canvas requirement. Same-tree hosting limits integration work but shares the runtime's native platform limitations and couples the private shell host to upstream APIs.

## Acceptance and revisit conditions

Existing Windows evidence covers zoom, pan, clipping and keyboard/clipboard paths. Confirm real composition, candidate positions, accessibility mode and clip behavior, and independent native environments before accepting the host integration. Revisit if shell requirements or upstream APIs break this boundary. [M0-02 native matrix](../planning/M0-02-REPORT.md#native-verification-matrix)

The M0-03 Windows candidate verified native reads at both 100% and 125% canvas zoom and retained keyboard and UIA actions on a clipped control. Native DPI remained 96. Ancestor-only clip change delivery and real composition in the hosted viewport still require verification. [M0-03 hosted evidence](../planning/M0-03-REPORT.md#4-accessibility-clipping-resolution-status)
