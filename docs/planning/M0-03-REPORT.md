# M0-03 — Runtime foundation gate closure

## 1. Executive summary

**Blocked pending external verification.** Masonry remains the preferred candidate. A disposable Windows build proved live accessible naming for the real Edit and correct raw UIA off-screen reads for the tested viewport. An ancestor-only clipping transition exposed a separate gap in property-change notifications. A supported production dependency configuration, genuine IME, non-unit native DPI and independent native Wayland, X11 and macOS evidence remain outstanding. ADRs 002–004 remain Proposed.

## 2. Changes since M0-02

- Rechecked the relevant released crates and upstream source heads. The locked versions remain the latest non-yanked releases in the audited set. No supported label relation on the editable Masonry node or Windows off-screen property implementation was found in those releases or the inspected main sources. [Upstream and environment inventory](../../spikes/runtime-m0/evidence/m0-03/environment-and-upstream.txt)
- Extended the existing isolated provider example to change only a clipping ancestor, and added a UIA subscription with a positive control. The combined candidate reuses the real form and changes the visible label via a test-only action. The base spike manifest and lock retain the released dependency graph. [Candidate construction](../../spikes/runtime-m0/examples/m0_03/build_candidate.py) · [Provider reproduction](../../spikes/runtime-m0/examples/accesskit_uia.rs)
- Added two headless relation-lifecycle tests and rechecked native standalone and hosted behavior at 96 DPI. The production core and CLI retained the 43-test baseline and their headless dependency boundary. [Windows regressions](../../spikes/runtime-m0/evidence/m0-03/windows-regressions.txt)

## 3. Accessible naming resolution status

Masonry `TextArea<true>` owns the Edit, so a supported fix belongs on that widget. The candidate adds constructor and retained mutation methods for an optional label widget ID. The accessibility hook emits AccessKit's existing `labelled_by` relation. Relation changes request an accessibility update without reconstructing the Edit. The separate Label still owns its displayed text. No backend ID enters the V1 document model. [Published TextArea](https://docs.rs/crate/masonry/0.5.0/source/src/widgets/text_area.rs) · [Audited upstream TextArea](https://github.com/linebender/xilem/blob/07621435189ae95f8cb0513066d745ef700b1774/masonry/src/widgets/text_area.rs)

In native Windows standalone and hosted Preview, the actual UIA Edit Name changed **Username → Account name → Username** when the visible label was changed and restored. The Edit retained its UIA runtime ID and Unicode value. The direct provider reproduced the difference between a correctly associated name and placeholder-only HelpText. Headless tests also cleared and restored the semantic relation on the same Edit in each host. Fresh UIA Name reads are verified. Edit Name-change notification delivery for a label-only update is still a separate test for the supported dependency graph. [Windows candidate output](../../spikes/runtime-m0/evidence/m0-03/windows-candidate.txt) · [Headless lifecycle tests](../../spikes/runtime-m0/examples/m0_03/candidate_tests.rs)

**Classification — demonstrably remediable upstream limitation.** The integration needs a released or otherwise explicitly accepted public Masonry API. The isolated extension shows how small that API can be.

## 4. Accessibility clipping resolution status

UIA defines a completely clipped control that can be brought back as off-screen and allows a partially visible control with a usable point to remain on-screen. A partially clipped control can retain its full screen bounds. Clipping is independent of other windows covering the app. The provider must not delete a control merely because it can be panned out of view. [UIA property identifiers](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-automation-element-propids) · [Provider bounding rectangle](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationcore/nf-uiautomationcore-irawelementproviderfragment-get_boundingrectangle)

The released direct provider still returned `NotSupported` for the raw property in all three cases. The candidate adds the property to the Windows adapter and intersects transformed bounds with the bounds of every clipping ancestor. For this spike's axis-aligned rectangles and translation/scale transforms, the result distinguishes visible, partial and fully clipped geometry. It leaves the full rectangle and navigation semantics in place. General affine clipping, zero-area and missing bounds policy, and native window visibility states need review before adopting the behavior provider-wide. [Released direct probe](../../spikes/runtime-m0/evidence/m0-03/accesskit-released.txt) · [Audited adapter source](https://github.com/AccessKit/accesskit/blob/6d0a5fef47a2b4a4395b8689eb6db9d35874f7f8/adapters/windows/src/node.rs)

| Case | Windows result on the candidate, defaults suppressed |
| --- | --- |
| Visible at 100% canvas zoom | Boolean false, with full Connect bounds inside the viewport. |
| Visible at 125% canvas zoom | Boolean false, with measured transformed bounds. |
| Partial clip at 125% after resizing the host | Boolean false. The full width stayed 111 screen pixels and 63 screen pixels fell inside the viewport. |
| Full clip at 125% after resizing the host | Boolean true. The full rectangle remained available. Tab, Enter and UIA Invoke still reached Connect. |
| Full clip after native Design right-drag pan at 125% | Boolean true. The full screen rectangle moved outside the viewport. |
| Direct provider, ancestor-only clip update | The same child returned true → false → true with unchanged runtime ID and full bounds. |
| Native DPI change | **BLOCKED.** Both installed displays were configured at 100%. Harness tests exercised 150% simulated scale, including the retained tree and geometry. |

[Hosted bounds and action evidence](../../spikes/runtime-m0/evidence/m0-03/windows-candidate.txt) · [Direct ancestor-only evidence](../../spikes/runtime-m0/evidence/m0-03/accesskit-ancestor.txt)

**Notifications remain open.** On two ancestor-only transitions, the UIA client received both ancestor Name changes and zero descendant `IsOffscreen` notifications in a three-second observation window. The current adapter computes property changes when the consumer reports an updated node. When an ancestor alone changes, the clipped descendant's own data may be unchanged. A supported correction needs invalidation for affected descendants when a clipping ancestor changes clip, transform or ancestry. Compare old/new effective visibility and enqueue one event per actual child transition. Include unaffected-sibling and no-op controls in that regression. Fresh reads are demonstrably remediable. Dependent notification propagation remains an unresolved upstream limitation. [Notification control and result](../../spikes/runtime-m0/evidence/m0-03/accesskit-notifications.txt)

## 5. Native IME verification

**BLOCKED** for real initiation, intermediate composition, candidate selection, caret and candidate-window placement, commit, cancellation and focus transfer in both hosts. The available desktop exposed only `en-US` keyboard profile `0409:00000409`. Both monitors were at 100% OS scale. Unicode clipboard and native keyboard paths passed. Synthetic composition tests ensure preedit stays separate from committed state and exercise caret transforms but provide no IME acceptance evidence. No new input profile or machine-global display scale was configured. [Environment observations](../../spikes/runtime-m0/evidence/m0-03/environment-and-upstream.txt)

Use a configured Japanese IME or equivalent composing engine. The procedure specifies the input sequence, exact committed text, focus switches, 125% hosted pan/zoom, actual scale checks and candidate-window evidence. [Native procedure](../../spikes/runtime-m0/examples/m0_03/NATIVE-VERIFICATION.md)

## 6. Native platform verification matrix

| Environment | Observed result | Still required |
| --- | --- | --- |
| Native Windows 11 x64 build 26300, NVIDIA RTX 4090 Vulkan, driver 621.47 | Candidate standalone and hosted windowing, resize, rendering, 100%/125% canvas zoom, pointer, focus, Unicode clipboard, native UIA property reads and Invoke passed at 96 DPI. Design did not submit. A 10-second idle sample in each mode showed no redraws. | Supported dependencies, dependent UIA notifications and real desktop IME at tested native scales. |
| Ubuntu 26.04.1 under WSL2 | Reran portable and spike headless tests with display variables unset. Earlier WSLg first-frame records remain separate. | This session supplies no independent native compositor or assistive technology results. |
| Independent native Linux Wayland | **BLOCKED.** No independent Wayland desktop available for this run. | Same-tree window/renderer, resize, input, clipboard, AT-SPI and native IME. |
| Independent native Linux X11 | **BLOCKED.** No independent Xorg desktop available for this run. | Same checks under Xorg with native X11 development and accessibility services. |
| Native macOS | **BLOCKED.** No native Mac desktop available for this run. | Native launch, rendering, focus, clipboard, accessibility actions, Retina behavior and native IME in both hosts. |

[Native trace](../../spikes/runtime-m0/evidence/m0-03/native-trace.txt) · [Commands and acceptance on independent desktops](../../spikes/runtime-m0/examples/m0_03/NATIVE-VERIFICATION.md#independent-native-linux)

## 7. Dependency remediation results

| Dependency | Released and candidate source | API, licensing and removal conditions |
| --- | --- | --- |
| Masonry | Published 0.5.0 source `f6fd36d7086ec0bbb434dc39ffe66d000a42c753`. Upstream main inspected at `07621435189ae95f8cb0513066d745ef700b1774`. Candidate keeps version 0.5.0 and applies a local additive API to that released source. | Apache-2.0. Retains existing constructors and widget/host behavior. Prefer a public upstream API. Remove the probe override when the supported graph provides the relation and passes native rename and regression checks. |
| AccessKit Windows | Published 0.35.3 source and upstream main `6d0a5fef47a2b4a4395b8689eb6db9d35874f7f8`. The local candidate keeps version 0.35.3 and registers the derived UIA property in the existing adapter. | MIT or Apache-2.0, with existing Chromium notices retained in copied sources. Rust APIs and existing provider bounds are unchanged. The candidate getter passes the tested viewport cases. Replace the override only after a supported adapter covers the reads, dependent notifications and remaining required native scenarios. |

AccessKit core 0.25.2, consumer 0.39.3, winit adapter 0.34.3, Masonry core/winit/testing 0.5.0 and all other resolved versions stayed on their locked versions. The manifest comparison changes exactly two package sources on Windows. No permanent fork is proposed. Any temporary production pin, upstream submission or change in distribution notices requires separate review and authorization. [Resolved dependency diff](../../spikes/runtime-m0/evidence/m0-03/dependency-diff.txt)

## 8. Regression test results

Verification used the working tree based on `58a3bcb`. No counted test failed or was ignored in the final runs.

| Environment | Suite | Passed |
| --- | --- | ---: |
| Windows x86_64 MSVC, Rust/Cargo 1.100.1 | Production workspace | 43 |
| Same Windows host | Released spike with both examples built | 6 |
| Same Windows host | Isolated two-override spike with both examples built | 8 |
| Ubuntu x86_64 WSL2, Rust/Cargo 1.97.1, ext4 temporary files | Offline production workspace | 43 |
| Same Ubuntu guest, Rust/Cargo stable 1.100.1 | Released spike headless with both examples built | 6 |

Windows `cargo fmt`, `cargo check --locked --all-targets`, Clippy with `-D warnings` and locked tests passed for the production workspace and both spike graphs. Windows spike tests used the existing MSVC C11 atomics compiler flags. Full normal/build Cargo trees for the production workspace remained free of native GUI and async runtime dependencies. An initial offline Linux spike invocation lacked the graphics dependency cache. The locked online retry supplied dependencies and passed. [Windows commands and regression results](../../spikes/runtime-m0/evidence/m0-03/windows-regressions.txt) · [WSL workspace and initial retry reason](../../spikes/runtime-m0/evidence/m0-03/wsl-headless.txt) · [WSL spike results](../../spikes/runtime-m0/evidence/m0-03/wsl-spike-headless.txt)

## 9. Outstanding blocker register

| Issue | Classification | Evidence needed to close |
| --- | --- | --- |
| Supported association on the editable Masonry widget | Demonstrably remediable upstream limitation | Production-eligible constructor/mutation API and verified real Edit name, updates and removal on the supported graph. |
| Supported Windows clip-aware UIA property reads | Demonstrably remediable upstream limitation | A supported provider configuration with observed default-suppressed reads and preserved bounds, tree and actions. |
| Ancestor-only off-screen property-change propagation | Unresolved upstream limitation | Positive UIA notifications on true/false transitions and no duplicates or no-op events, with supported propagation through the real host clip chain. |
| Real native IME in standalone and Preview | Environment verification blocker | Configured composing profile and evidence of initiation, preedit, candidate placement, commit, cancel and focus handoff. |
| Non-unit OS DPI for native candidate window and UIA geometry | Environment verification blocker | Actual DPI logs and checked native caret, viewport, bounds and visibility at supported OS scaling. |
| Independent native Wayland, X11 and macOS | Environment verification blocker | Each host/backend procedure with real desktop input, accessibility, clipboard, embedding and IME. |
| Native dependency and feature acceptance | Open decision after remediation | Review tested versions, targets, licenses and Rust minimum on the supported graph, then obtain maintainer acceptance. |

The experiment demonstrated no architectural incompatibility. Same-tree Windows retention, input and hosted behavior are verified at the tested scale. The failed ancestor-only notification probe is an upstream behavior gap, with fixes still to be evaluated.

## 10. ADR acceptance assessment

- **ADR 002 remains Proposed.** The candidate passed the Windows semantic reads and native operations tested here. The supported dependency, notification, real IME and independent platform gates remain open.
- **ADR 003 remains Proposed.** One tree preserved viewport geometry and Design/Preview isolation in the relevant checks. Genuine composition, native scaled interaction and independent native host evidence are required.
- **ADR 004 remains Proposed.** The portable closure and temporary patch isolation were verified. The actual production pins, feature matrix, platform checks and notices still require review on the supported graph.

[ADR 002](../adr/002-runtime-foundation.md) · [ADR 003](../adr/003-preview-hosting.md) · [ADR 004](../adr/004-dependency-containment.md)

## 11. Final foundation recommendation

**Blocked pending external verification.** Continue to prefer same-tree Masonry while the named gates are closed. The next evidence should come from supported dependency remediation and scheduled access to the required native environments. The current result supplies no basis to select an alternative foundation or to approve production work ahead of the existing hard gates. Neither the MVP gate nor standalone CLI licensing is changed.

## 12. Proposed first M2 implementation task

After foundation acceptance and separate authorization, implement **M2-01 — render a validated standalone Connection Form**. Lower the existing V1 fixture through a private backend module into retained native widgets, using the same constructor intended for Preview. Keep document IDs and portable properties at the boundary, with runtime handles internal. Accept the slice when the fixture launches natively, resize changes measured geometry at several logical sizes, clipped hit geometry agrees with the headless inspection path, and a local resource is opened only through bounded root-confined resolution. Record native prerequisites and test the missing, oversized and redirected resource cases. [M2-01 work item](IMPLEMENTATION-PLAN.md#m2--run-the-real-document-natively)
