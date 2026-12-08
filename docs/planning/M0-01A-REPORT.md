# M0-01A report — Masonry naming, clipping and IME

## Executive summary

**Recommendation — Conditionally viable.** The shared native hosting path remains intact. Windows UI Automation recognized the Username edit in both standalone and hosted mode when a disposable Masonry probe provided a semantic label association. Published Masonry 0.5.0 still lacks that association for its built-in editable TextArea. The Windows off-screen issue reproduced with AccessKit and winit alone. AccessKit 0.35.3's Windows provider leaves `IsOffscreen` unsupported, and UIA supplies its default `False`. Genuine IME composition and independent Linux and macOS verification remain blocked by the available environments.

## Native IME

**BLOCKED** in both modes for real composition initiation, intermediate text, candidate selection, commit, cancellation, caret and candidate placement, focus transfer during composition, and behavior at designer zoom and non-unit native DPI. The Windows user profile exposed only US keyboard `0409:00000409`. The tested Windows window scale was 96 DPI. No Japanese or Chinese composition profile was available on this desktop. The WSLg guest is a separate test path and supplied no validated composition environment.

The headless probe observed a caret rectangle move and grow after applying 125% camera zoom and pan with 150% simulated display scale. Synthetic preedit stayed out of the committed value, cancellation preserved the value, and leaving Preview handed focus to the shell without adding preedit to the value. These are tests of the runtime and its signals. Native clipboard and ordinary typing also passed. Use the [manual Windows IME procedure](../../spikes/runtime-m0/README.md#genuine-windows-ime) for candidate-window and native composition evidence.

## Accessible naming

The original form adds a visible Username label as a sibling and supplies its string as the input placeholder. In Masonry 0.5.0, the inner TextArea owns the actual Edit node. Its accessibility hook sets the placeholder and publishes editable text metadata. It offers no public label or `labelled_by` setter for that node. The current host delegates tree publication to Masonry's winit runner. Painting a sibling label and using a placeholder do not emit a relation. [Published TextArea source](https://docs.rs/crate/masonry/0.5.0/source/src/widgets/text_area.rs) · [Masonry runner source](https://docs.rs/crate/masonry_winit/0.5.0/source/src/event_loop_runner.rs)

Three probes separate the causes.

- **Published stack:** In both spike modes, UIA Edit showed empty Name and HelpText `Username`. The small Masonry example reproduces the control structure with no TectUI code.
- **Direct provider:** A placeholder-only AccessKit node produced blank Name and populated HelpText. An otherwise comparable Edit with `labelled_by` pointing at the Username label produced Name `Username`. This isolates the Windows translation from the missing relation in Masonry.
- **Disposable semantic association:** The [local probe generator](../../spikes/runtime-m0/examples/try_masonry_label.py) added a constructor-only relation to a copy of TextArea and pointed it at the real sibling label. UIA recognized the actual Edit by the Name `Username` in both hosts. The native checks also passed focus, typing, clipboard, keys, pointer, Invoke, and Design isolation in that build. This verifies the integration direction without adopting a patched runtime. [Named-run evidence](../../spikes/runtime-m0/evidence/m0-01a/named-windows-procedure.txt)

Preferred correction is a supported upstream association on the Edit node, exposed through TextInput or its TextArea. The spike's normal dependency graph still uses released Masonry 0.5.0. The temporary probe has no effect on the canonical manifest or registry sources.

## Accessibility clipping

Windows UIA `IsOffscreen` should be true for a fully clipped element that can be brought back into view. A partially clipped element can retain its full UIA BoundingRectangle and remain on-screen. Visibility and keyboard/programmatic reachability are separate. [UIA property identifiers](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-automation-element-propids) · [Provider BoundingRectangle](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationcore/nf-uiautomationcore-irawelementproviderfragment-get_boundingrectangle)

The authored form starts at 480×320 logical units. The Button's layout box is derived from Flex, with no authored absolute button rectangle. At 125% zoom the initial Connect box is approximately x=655–766 in client logical units. The effective visible box is the intersection with the viewport clip. The accessibility adapter receives transformed bounds in physical window coordinates, the clip metadata remains on the viewport, and the Windows provider translates its reported rectangle into screen coordinates. It uses the transformed full box. The test reports the provider's raw property result separately from the client's default.

| Case | Effective visibility and evidence | UIA `IsOffscreen` |
| --- | --- | --- |
| Visible, hosted at 1060×650 | Full zoomed button inside the clip. Native pointer, keyboard, and UIA Invoke each submit once. | Unsupported, default False agrees with visibility. |
| Partial clip at 915×550 | Viewport right edge x=717. Button retains a visible region and its full UIA rectangle. Headless partial-clip pointer activation works in the visible region. | Unsupported, default False agrees with visibility. |
| Full clip at 850×550 | Viewport right edge x=652, left of the button's start. Tab still focuses Connect, Enter and UIA Invoke reach it, and headless pointer hits outside the clip cannot activate it. | **FAIL**, unsupported, default False disagrees with full clipping. |
| Restored host, then panned in Design | An actual right-drag shifted the bounds. Preview reported the shifted full screen rectangle, although it was fully clipped. Headless cases also cover zoom and pan at simulated 150% DPI. | **FAIL**, unsupported, default False after pan. |

The [AccessKit-only probe](../../spikes/runtime-m0/examples/accesskit_uia.rs) reproduces the unsupported property with an explicit clipping parent and no Masonry. The Windows provider's property list omits `UIA_IsOffscreenPropertyId`. With defaults suppressed, the client sees `NotSupported` for all cases. The clip metadata and correct transformed bounds from Masonry exclude bad canvas transforms as the cause of this observed property failure. The proof retains clipped nodes and keyboard actions. A future Windows adapter correction needs to compute off-screen state through relevant clipping ancestors and raise change notifications for actual visibility transitions, while preserving navigation and supporting bring-into-view behavior as applicable. [Windows provider source](https://docs.rs/crate/accesskit_windows/0.35.3/source/src/node.rs) · [Direct probe results](../../spikes/runtime-m0/evidence/m0-01a/accesskit-uia.txt) · [Native trace](../../spikes/runtime-m0/evidence/m0-01a/hosted.log)

## Classification and remaining risks

| Issue | Classification | Impact |
| --- | --- | --- |
| Real composition and mixed native DPI | **Environment limitation** | Missing verification, with no observed Masonry failure. |
| Username Name with published TextArea | **Missing upstream capability** in Masonry. The original fixture lacked a relation and placeholder usage could not supply one. | Upstream API or a small supported integration change is needed before accessibility acceptance. The proof shows a feasible correction using existing widget and provider behavior. |
| Windows UIA off-screen reporting | **Missing upstream capability** in AccessKit Windows, producing a behavioral defect for fully clipped cases. | Upstream maintenance risk and an accessibility acceptance blocker on this pinned adapter. The independent reproduction isolates it from editor layout and input. A separate platform result is needed before inferring behavior on AT-SPI or macOS. |
| Independent native Linux Wayland, Linux X11, macOS | **Environment limitation** | BLOCKED. WSLg is a Linux guest with a host display bridge and does not satisfy native input, compositor or assistive technology verification on separate platforms. |

The findings leave accessibility and native platform gates open. They do not establish an architectural incompatibility with one retained runtime for execution and Preview. No dependency fork has been adopted. The proof uses a temporary copy to determine what a small upstream change can accomplish, and the AccessKit issue still needs its own supported provider change or upgrade.

## Regression and platform verification

- Windows 11 x64 build 26300, Vulkan on NVIDIA RTX 4090, native scale 96 DPI, Rust 1.100.1. Both released-stack modes completed the native procedure, with the expected documented UIA gaps. Both temporary label-probe modes also completed the run with Name `Username`. [Windows regressions](../../spikes/runtime-m0/evidence/m0-01a/windows-procedure.txt)
- The four prior headless tests and two new tests cover rendering and layout parity, pointer routing and capture, clipped hits, native-agnostic accessibility tree bounds, synthetic composition separation, and retained focus and selection. See the [build and test evidence](../../spikes/runtime-m0/evidence/m0-01a/windows-build-and-test.txt).
- All six headless tests also passed on Ubuntu under WSL2 with display environment variables removed. That rerun did not exercise native compositor input. [WSLg test log](../../spikes/runtime-m0/evidence/m0-01a/wslg-tests.txt)
- The original [M0-01 report](M0-01-REPORT.md) and original Windows and WSLg evidence are preserved. Compile, headless and native results retain their individual scope. No foundation selection or MVP acceptance follows from these results.

**Next decision for review.** Confirm a supported Masonry label relation and an AccessKit Windows clipping path, and obtain a real IME run with an enabled composition profile and non-unit native display scale. Keep the foundation decision open pending that evidence. M0-02 requires separate authorization.
