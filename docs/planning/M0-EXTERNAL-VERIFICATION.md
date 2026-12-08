# M0 external verification and foundation closure

Masonry remains preferred and ADRs 002–004 remain Proposed. The descendant notification defect has an isolated experimental correction. Foundation approval still requires the supported dependency graph, native scale and genuine IME runs, and independent Wayland, X11 and Apple Silicon macOS evidence. This procedure packages those results for review. The portable M1 components are outside the experiment.

## Prepare the same build on each host

Use Git, Python 3.10 or later, Cargo, Rust **1.100.1**, and the native build tools for your machine. Use a dedicated verification checkout. Start each run from the repository root. Share the exact Git revision and the reported **spike source SHA-256** with other testers. If verifying a working tree with local changes, transfer the same spike files. The source digest covers the spike manifest, lockfile, runtime source, tools and procedures, with LF normalization for text. It is checked again before interactive runs.

`prepare` uses the checked-in Cargo.lock and verifies the native Rust host triple. It copies two fixed crate sources into the run directory using their published source revisions. These are Masonry 0.5.0 at `f6fd36d7086ec0bbb434dc39ffe66d000a42c753` and AccessKit Windows 0.35.3 at `6d0a5fef47a2b4a4395b8689eb6db9d35874f7f8`. It enables the semantic label and descendant notification patches and checks that resolved package versions, features and license metadata match the released graph for the target. On Unix the Windows override is staged from the same source and does not build into the application. The isolated copies and binaries stay in the run directory.

The first run may fetch the locked crates. Add `--offline` only when both the current target and Windows crate sources are already cached. Add `--expect-source HEX` using the digest from the reference run when preparing the other systems. A mismatched digest fails preparation. The tool prints the digest on success and records it in `source.json`.

## Windows x86_64

Use native x64 Windows, MSVC Build Tools with the Desktop development with C++ workload, an unlocked interactive desktop, and a working GPU driver. Set up Microsoft Japanese IME or Microsoft Pinyin as a composing profile. Choose the scaled display as primary for the scripted window placement. The automation uses the mouse, keyboard and clipboard for the fixture, so let it finish before interacting with the desktop.

Run the following for each configured display scale. Change both occurrences of `100` to `125` or `150` for the other runs. Set the scale in Windows before starting, and make each run directory new.

```powershell
rustup toolchain install 1.100.1-x86_64-pc-windows-msvc --profile minimal
$tool = 'spikes/runtime-m0/verification/verify.py'
$run = 'spikes/runtime-m0/target/verify-windows-100'
python $tool prepare $run --platform windows --scale 100
python $tool windows-checks $run
python $tool run $run --mode standalone
python $tool run $run --mode hosted
# Complete the two CSV files after the manual checks.
python $tool archive $run "$run.zip"
```

`windows-checks` runs the direct UIA transitions and the actual native keyboard, pointer, clipboard and accessibility procedures. It checks the measured OS DPI against the requested scale. A wrong measured scale yields BLOCKED if the procedures otherwise pass. A successful `run` reports only the observed backend, a frame and scale for that launch. Neither command marks the manual checklist or IME as passed.

### Windows manual visibility and IME

1. In standalone, verify the actual Edit Name is **Username**, toggle Remember to change the visible caption to **Account name**, and toggle again to restore it. Use Inspect, Accessibility Insights, or the supplied UIA script to record the same Edit ID and value across changes. Repeat in hosted Preview. The candidate fixture uses the checkbox to trigger a label update so the tab order stays the same.
2. In hosted mode use View and Toggle zoom. At 100% and 125% canvas zoom, compare Connect's screen bounds with the viewport. At 125% canvas zoom, try widths around 1060, 915 and 850 logical units to reach visible, partial and full clipping. Compare the viewport and element bounds if the window manager gives a different result. With UIA defaults suppressed, expect false for visible and partial, true for full. Verify exactly one event on entering full clipping and one on restoration for the same Connect. Check Tab, Enter and UIA Invoke while clipped. In Design, right-drag to pan, then enter Preview and query the transformed state. Design removes the form from ordinary assistive interaction. The direct ancestor probe measures pan events on a continuously exposed node.
3. For IME, focus the Edit, enter `seed ` in direct input, activate Hiragana and type `nihon`. Observe genuine intermediate composition, move the caret within it, open the candidate list, select `日本` and confirm. Invoke Connect and verify `seed 日本` in the trace. With Pinyin use a known candidate such as `中文` from `zhongwen` and record that expected result instead. Start a second composition, cancel with Escape and verify it adds no committed text.
4. Repeat in standalone at OS scale 100%, 125% and 150%. Repeat in hosted Preview at each OS scale with 100% and 125% canvas zoom, then with pan added in Design. Position the caret mid-value, move it and observe the candidate popup relative to the actual caret. Retain screenshot or video evidence where available, together with `frame_state`, `os_ime` and action logs. In standalone move focus to Remember during composition. In hosted mode switch to Design during composition. Record what committed or cancelled and where focus went. Clipboard paste and synthetic text do not satisfy these rows.

## Independent native Linux Wayland

Use a logged-in native Wayland desktop on x86_64 or AArch64. Install the distro's native C/linker and pkg-config tools and the Wayland, XKB and graphics runtime required by winit and the selected renderer. Configure a desktop clipboard, a composing input engine such as IBus/Mozc or Fcitx, and the desktop's AT-SPI service with Accerciser or Orca. Record the compositor and engine versions in the run observations. Use `loginctl show-session "$XDG_SESSION_ID" -p Type -p Remote` where available and confirm a native Wayland session. `wayland-info` can confirm the server and outputs.

```sh
rustup toolchain install 1.100.1 --profile minimal
tool=spikes/runtime-m0/verification/verify.py
run=spikes/runtime-m0/target/verify-native-wayland
python3 "$tool" prepare "$run" --platform wayland
python3 "$tool" run "$run" --mode standalone
python3 "$tool" run "$run" --mode hosted
# Complete the two CSV files after the manual checks.
python3 "$tool" archive "$run" "$run.zip"
```

The runner clears `DISPLAY` for the Wayland launch and checks `platform_backend=wayland` from the actual winit display handle. Confirm that the reported GPU backend draws both windows. Run the shared manual checks below, including native clipboard, real input method, AT-SPI focus and action, and a non-unit compositor scale where available.

## Independent native Linux X11

Sign into a native **Xorg** desktop. Confirm session type `x11` with `loginctl` where available, and use `xdpyinfo` to record the display server. Use the distro's native C/linker and pkg-config tools, X11/XKB runtime and graphics libraries, and configure the input method and AT-SPI client on this session. If the loader reports missing libraries, record the actual names and distro packages, then rerun using a fresh directory. An XWayland connection in a Wayland session supplies separate smoke evidence and does not satisfy this case.

```sh
rustup toolchain install 1.100.1 --profile minimal
tool=spikes/runtime-m0/verification/verify.py
run=spikes/runtime-m0/target/verify-native-x11
python3 "$tool" prepare "$run" --platform x11
python3 "$tool" run "$run" --mode standalone
python3 "$tool" run "$run" --mode hosted
# Complete the two CSV files after the manual checks.
python3 "$tool" archive "$run" "$run.zip"
```

The runner refuses WSL and a mismatched Linux session type, removes Wayland display variables for the launch, and checks `platform_backend=x11`. The X11 handle alone cannot distinguish Xorg from XWayland. Record independent desktop and server confirmation explicitly, alongside the graphics backend and actual scale.

## Native Apple Silicon macOS

Use a logged-in Aqua session on an Apple Silicon Mac with Xcode Command Line Tools. `uname -m` should report `arm64` and Rust's native host should be `aarch64-apple-darwin`. Verify a Retina screen's scale and configure Japanese or another real composing input source. Use Accessibility Inspector or VoiceOver for native names, focus, bounds and activation. If the chosen inspector or automation client requests access, grant it to that client under System Settings → Privacy & Security → Accessibility. Screen Recording permission is relevant only if the capture tool requests it. Note any grant and client used in the observations.

```sh
xcode-select -p
rustup toolchain install 1.100.1-aarch64-apple-darwin --profile minimal
tool=spikes/runtime-m0/verification/verify.py
run=spikes/runtime-m0/target/verify-apple-silicon
python3 "$tool" prepare "$run" --platform macos
python3 "$tool" run "$run" --mode standalone
python3 "$tool" run "$run" --mode hosted
# Complete the two CSV files after the manual checks.
python3 "$tool" archive "$run" "$run.zip"
```

Expect `platform_backend=macos` and an actual scale in each mode's log. Exercise the native keyboard and pointer paths, system clipboard, candidate window placement at Retina scale, and accessibility action delivery in standalone and Preview.

## Shared manual checklist

Use each generated row once per run and mode. Use fixture text only. Logs intentionally include the actual Unicode/IME payload for comparison.

| Row | Procedure and acceptance observation |
| --- | --- |
| `*-DISPLAY` | Record native session, backend and adapter. Resize the standalone form from approximately 480×320 to 720×480 and toward its minimum. Resize the hosted form and host window independently. Compare the logged logical size, framebuffer size and effective scale. |
| `*-INPUT` | Use pointer and Tab/Shift+Tab between Edit, Remember and Connect. Enter and edit ASCII and a Unicode fixture such as `Zoë 日本🙂`. Copy and paste via the desktop clipboard. Activate Connect by pointer and keyboard and observe exactly one correct payload per action. |
| `*-A11Y` | In the native accessibility client find the actual Edit, verify name changes and preservation of value and identity where exposed, and inspect checkbox/button roles, focus and bounds. Invoke Connect from the client and match the native action to one submit event. |
| `*-IME` | With the configured engine, compose and select `日本` or an explicitly recorded equivalent. Record preedit, candidate selection, committed text and cancellation without a change to the committed value. Transfer focus during preedit to Remember or Design, and record the native outcome and next submit value. |
| `*-CARET` | Start composition with the caret mid-string, move within the text, observe the actual candidate popup and record its anchor relative to the caret. Repeat in hosted Preview with a panned 125%-zoom canvas and at non-unit OS scale where available. |
| `HOSTED-CANVAS` | In Design select the same mapped widget, right-drag to pan, then zoom and resize. Check overlay selection and no submit. In Preview verify correct hit mapping and that clipped parts cannot be clicked. |
| `HOSTED-CLIP-EVENTS` | Compare visible, partial, full and panned cases with the native accessibility client. On Windows record raw property, bounds and expected notifications; on Unix record the actual AT-SPI or AppKit visibility and action observations. Preserve tree and focus evidence. |

The spike logs `platform_backend`, graphics adapter/backend, `frame_state` with logical/physical sizes, scale, mode, zoom, translation, focused widget ID and submit count, plus widget and viewport bounds, UIA or OS actions and `os_ime` lifecycle events. Display and geometry observations are evidence of actual native behavior. They do not substitute for manual candidate-window placement, screen-reader behavior or composition checks.

## Record and package evidence

Fill `observations.csv` with the desktop/compositor, input engine, actual scale, graphics backend/driver, and accessibility client and permissions. If an observation is unavailable, state why. Fill each `checklist.csv` status and observation yourself. Use **PASS** for observed matching behavior, **FAIL** for a mismatch, **BLOCKED** for unavailable prerequisites, and **SKIP** for a nonapplicable or unexercised check with a reason. Include enough detail to tie the outcome to a trace, screenshot or native client observation. Empty manual results prevent archive creation.

The archive includes curated run metadata, dependency versions and features, automated results, approved logs, tester CSVs and a SHA-256 member inventory. To include a reviewed, cropped fixture screenshot, append `--image path/to/fixture.png` to `archive`. Start with the generated allowlist. It excludes the source copies, binaries, dependency cache, OS environment dump and raw scratch files. Common local path prefixes and credentials embedded in HTTP user-info are redacted from text, but review your notes and any screenshot for personal data or secrets before sharing. Provide a recording separately if needed for IME timing. The archive is written locally and does not overwrite an existing ZIP.

## Notification defect and production remediation

UIA `IsOffscreen` reflects whether the control is fully outside the effective viewport. Visible to partially visible keeps the same Boolean and should produce no event. A false ↔ true transition changes the property of the affected descendant even if the updated data belongs only to an ancestor. The existing AccessKit Windows update handler compares properties only for nodes reported as updated. This explains the M0-03 fresh reads with zero descendant notifications. Clipped controls still belong to the accessible tree and can remain operable. [UIA property semantics](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-automation-element-propids) · [UIA events](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-eventsoverview)

The isolated adapter records old Boolean values for affected nodes and old subtrees whose clip, transform or ancestry changed. After the tree update, it resolves each retained included node and compares its derived Boolean once. It uses one emission path for direct and inherited changes. The existing full bounds and tree navigation remain intact. This prototype handles the spike's axis-aligned clip and pan/zoom path. Provider-wide affine clipping, native window visibility, complex graft changes and performance on large visible trees need review. The correction keeps the existing experimental Masonry label API.

Prefer a supported Masonry label association and AccessKit Windows release that supplies both reads and dependent notifications. Verify compatible published releases on the pinned runner once available. If an upstream contribution is needed, the focused descendant regression and the label lifecycle test can accompany separate authorized proposals. A temporary production pin would require explicit owner approval, exact revisions, preserved license notices, coordination across Masonry and AccessKit dependencies, reruns on all native targets and an exit condition when supported versions pass. The spike's copies do not establish a permanent fork.

## Available verification

On Windows 11 x86_64 at 96 DPI, six direct ancestor-only steps produced the expected event counts of **0, 1, 2, 3, 4, 4**. The partial and no-op steps left the Boolean unchanged. Entering and leaving full clipping by resizing the clip and by moving the content ancestor produced four total events for one stable target, with no duplicate or sibling events observed. Actual hosted window resizing separately produced exactly one off-screen and one on-screen notification for the same Connect. Native keyboard traversal, Enter, UIA Invoke, live Edit names, Unicode clipboard, and a Design right-drag that changed the Preview geometry passed through the Windows procedure. [Direct notifications](../../spikes/runtime-m0/evidence/m0-external/notifications.log) · [Hosted and standalone native results](../../spikes/runtime-m0/evidence/m0-external/windows-native.log)

The Windows candidate passed eight headless tests, and the production workspace passed its 43-test suite. The unpatched spike passed six tests on Windows and headless WSL2. The prepared Windows reference run observed 96 DPI in both modes. No additional manual desktop checklist was run for that archive. Its manual rows explicitly record skipped or blocked observations. Native Linux and macOS procedures are prepared for external testing. The WSL2 Wayland preparation test returned BLOCKED as intended. [Reference run metadata](../../spikes/runtime-m0/evidence/m0-external/automated.json) · [Tested source fingerprint](../../spikes/runtime-m0/evidence/m0-external/source.json)

## Blocker register

| Requirement | Status | Closure evidence |
| --- | --- | --- |
| Supported Masonry editable label association | Experimentally verified. Production dependency open. | Supported API with real Edit Name and rename/restore in both hosts. |
| Windows UIA clipping and descendant events | Experimentally corrected for the tested geometry. Production dependency open. | Supported adapter, exact notifications on transitions, stable identity, bounds and action regressions. |
| Genuine native composition and candidate placement | Microsoft Japanese IME verified on Windows in both modes. Independent platform evidence pending. | Preedit, candidate selection and placement, commit, cancel and focus transfer. [Windows results](M0-WINDOWS-NATIVE-ACCEPTANCE.md) |
| Native DPI | Windows verified at 100%, 125% and 150%. One hosted UIA discovery timeout passed on rerun. Independent platform scale evidence pending. | Reported Windows DPI, frame scales, candidate placement and native accessibility geometry. [Windows results](M0-WINDOWS-NATIVE-ACCEPTANCE.md) |
| Independent native Wayland, X11 and Apple Silicon macOS | Blocked pending external machines. | Completed checklists and review archives, one per platform/backend. |
| Foundation decision | Open. ADRs 002–004 Proposed. | Review supported pins and full native evidence, then obtain separate approval. |

M2 remains gated on foundation acceptance. [M0-03 evidence and prior decision](M0-03-REPORT.md)
