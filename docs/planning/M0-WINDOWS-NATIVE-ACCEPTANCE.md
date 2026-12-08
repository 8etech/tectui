# M0 Windows native acceptance

Tested December 8, 2026 on the Windows experimental candidate. This report follows the [external verification procedure](M0-EXTERNAL-VERIFICATION.md).

## Tested environment

| Item | Observed value |
| --- | --- |
| Revision | `58a3bcb74e304b215e672aef9302c0a55554435b` with existing modified and untracked work. The archive includes the initial Git status. |
| Candidate source SHA-256 | `71415f7777f17801558ac22f8d81288c6c26be8bd94f7a3923a14eb7c49c4cb7` |
| OS and compiler | Windows 11 Pro for Workstations x86-64, build `26300`. Rust and Cargo `1.100.1`, `x86_64-pc-windows-msvc`. |
| Desktop and graphics | Native Windows desktop, NVIDIA GeForce RTX 4090, Windows driver `32.0.16.2147`, Vulkan through wgpu. Primary display 2560×1440 and secondary display 1920×1080. |
| Runtime dependencies | Masonry and `masonry_winit` `0.5.0`, winit `0.30.13`, wgpu `30.0.2`, Vello `0.12.1`, Parley `0.12.0`, AccessKit `0.25.2`, `accesskit_consumer` `0.39.3`, `accesskit_windows` `0.35.3`. Full resolved graph in each run's `dependencies.json`. |
| Experimental overrides | Masonry label relation from `f6fd36d7086ec0bbb434dc39ffe66d000a42c753`. AccessKit Windows clipping queries and descendant events from `6d0a5fef47a2b4a4395b8689eb6db9d35874f7f8`. |
| Input method | Microsoft Japanese IME via Windows Text Services, `imjptip.dll` `10.0.26100.9818`. Foreground Japanese keyboard language ID `0x0411` during composition. |

## DPI, input and accessibility

Windows Settings changed the primary display scale before each run. The native procedures read each window DPI, and the app reported the same scale in `frame_state`. Designer zoom independently changed from `1.0` to `1.25`. Native screenshots show the standalone form and the hosted viewport in Design and Preview, including selected, zoomed, partially clipped, fully clipped and panned states. Text and focus indicators were readable at each scale. The Design selection outline aligned with the selected Connect control. The native pointer procedure selected the control in Design and dispatched its action in Preview.

| Windows scale | Window DPI | Initial standalone client, physical pixels | Initial hosted client, physical pixels | Japanese IME |
| --- | ---: | ---: | ---: | --- |
| 100% | 96 | 480×320 | 1060×650 | PASS in standalone and hosted |
| 125% | 120 | 600×400 | 1325×813 | PASS in standalone and hosted |
| 150% | 144 | 720×480 | 1590×975 | PASS in standalone, hosted and panned hosted |

The native input procedures resized the standalone form to 720×480 logical units and verified pointer hit testing, forward and reverse traversal, focus, Unicode clipboard editing, Enter and UIA Invoke. An additional Computer Use test resized the standalone client through the Windows Size menu from 480×320 to 502×331 at 96 DPI. Each pointer, keyboard and UIA activation delivered one exact fixture payload. In hosted Preview, the viewport resized independently, and the zoomed form held its logical layout across clipping transitions. The native Design right-drag changed Preview geometry. Fully clipped Connect remained in keyboard traversal and could still be activated with Enter and UIA Invoke.

In each mode, native UIA exposed the Edit name `Username`. Toggling Remember changed it to `Account name` and back, preserving the Edit value and runtime ID. Actual hosted queries returned `IsOffscreen=False` when fully visible and partially clipped and `True` when fully clipped, with the same nonempty provider bounds retained for the window-resize sequence. The direct ancestor-only probe produced cumulative notification counts `0, 1, 2, 3, 4, 4`, with one stable target and zero duplicate, unaffected-sibling or no-op events. A separate hosted resize produced exactly `False→True` then `True→False` for the same Connect. Per-scale `uia.json` preserves the measured bounds, values, runtime IDs and event counts alongside the raw UIA logs.

The first 150% automated run timed out at hosted UIA discovery of the Preview ribbon control after the standalone and direct notification probes passed. The supplemental hosted run at the same DPI completed the full UIA procedure. A separate rerun of the unmodified native procedure passed in both modes at 144 DPI with exit code zero. The archive preserves the first failure and the rerun. The initial discovery timeout remains an unexplained repeatability issue.

## Hosted Preview discovery reliability follow-up

On December 8, 2026, ten fresh hosted processes ran sequentially with the pinned Windows binary (SHA-256 `68ea39f5e8c0635b2c49d48ea0230bc3f3b576505458cd054716fc58041323bd`) and a fresh PowerShell STA UIA client per run. Every window reported 144 DPI and its first app frame reported scale `1.5`. Each run checked for a prior fixture process before launch. The follow-up targeted the hosted startup path independently of the preceding standalone and direct-probe stages in the original run.

The diagnostic copy used the original window ownership check, `FromHandle` before the first geometry wait, raw descendant search for the name `Preview`, 50 ms polling interval and eight-second deadline. It recorded UTC time, process and window identity, phase timings and query counts. Supplemental tree queries and screenshots ran after the first discovery result. On success, the procedure invoked View and Preview through native UIA and verified the visible Connect control and the app's Preview frame. The ten runs used one launch each with no reruns or extended discovery deadline.

| Cohort | First-attempt discovery | Eventual verification |
| --- | ---: | ---: |
| Original 150% acceptance | 0/1 | 1/1 on the unmodified rerun |
| Ten targeted cold launches at 150% | 10/10 (100%) | 10/10 (100%) |

All ten found Preview on the first UIA query. The discovery wait took 16–27 ms, starting 709–1037 ms after the harness launch marker. Each Design and Preview tree snapshot contained one enabled Preview button. The raw tree also exposed the button's label as a Text element named `Preview`. The original name-only search is less specific than a role-based lookup, but the duplicate name does not explain an empty discovery result. No lookup or readiness change was justified by this run.

The original failed process returned a native UIA window root, received `InitialTreeRequested` and logged two rendered Design frames, beginning at app elapsed time 627 ms. The successful unmodified rerun also logged `InitialTreeRequested` before its first frame. The harness waits for geometry, which establishes rendering progress. Masonry handles the accessibility request separately and publishes a tree through the AccessKit adapter during redraw. The failed log records the request and geometry but has no descendant snapshot or successful tree publication marker. The remaining possibilities include harness root or tree readiness and the timing of provider initialization or publication. The evidence cannot distinguish them. The finding is an **unresolved intermittent observation**. No verification or candidate code was changed to address it.

The follow-up archive contains the instrumented procedure, per-run timing and UIA snapshots, logs and an active Preview screenshot for every run. Initial Design screen captures were withheld during the batch when the fixture failed the screen capture visibility check. A separately labeled Computer Use reference captured the initial Design window and the visible Preview state after clicking the ribbon control. This reference is outside the ten-run success rates. There was no new timeout to inspect or capture. The original archive is embedded byte-for-byte in the updated `review.zip`, alongside both original 150% hosted startup logs.

After the follow-up, both displays returned to 100% with the original resolutions and foreground input remained U.S. English (`0x0409`). The test fixture and Display settings were closed.

## Native IME procedure

In each mode, click the visible TextInput and activate Japanese with `Alt+Shift` where needed. Enter Hiragana mode with `Ctrl+Caps Lock`. Type the physical keys `n i h o n`, observe visible preedit and suggestions, then use `Space` twice to display conversion candidates and select `二本`. Use `Up`, then `Enter`, to commit `日本`. Type `k a`, then `Escape`, to cancel. Type `k a` again and click Remember outside the candidate panel to transfer focus. Activate Connect and verify one submission of `日本`, UTF-8 `e697a5e69cac`. For the panned hosted run, activate the clipped Connect using `Tab` and `Enter` after moving focus to Remember.

All six standard runs showed visible intermediate text, native suggestions and conversion candidates, selection changes, commitment, cancellation and focus transfer. The app logged Winit `os_ime Enabled`, nonempty `Preedit`, `Commit("日本")`, then empty preedit and empty commit for cancellation and focus loss. The committed value survived both operations. At 144 DPI, one immediate standalone capture showed the candidate panel still visible during the focus transition. The settled capture and delivered payload showed the panel dismissed and no uncommitted text added.

The popup appeared adjacent to the active composition in both modes at all three Windows scales. At 120 DPI in hosted Preview, the popup moved horizontally when composition began after a sixteen-character Latin prefix. At 144 DPI, the candidate window followed the 125%-zoomed hosted field after a native horizontal pan of about 285 logical units. In that panned run the text remained editable, cancellation and focus transfer preserved the committed value, and keyboard submission delivered `日本` to the preview fixture. These are observations of the tested Microsoft Japanese IME and viewport configurations.

## Regression suites and retained evidence

The completed per-DPI checklists contain **36 PASS, 0 FAIL, 0 BLOCKED and 0 SKIP**. The initial automated failure at 150% is recorded separately under the original attempt.

- Production `cargo fmt --all -- --check`, `cargo check --locked --workspace --all-targets`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and `cargo test --locked --workspace` passed. Tests reported **43 passed, 0 failed, 0 ignored**. The production dependency tree is in the regression log.
- Experimental `verify.py prepare --platform windows --scale <100|125|150> --expect-source <fingerprint> --offline` compiled the locked binaries and examples. Candidate tests reported **8 passed, 0 failed, 0 ignored** in each preparation.
- `verify.py windows-checks` ran the checked-in UIA scripts. A copy of the native test procedure added screenshot checkpoints for the unzoomed, zoomed, partial and panned states. The 150% screenshot run held the already-panned fixture open for interactive IME. All IME input came from Computer Use keyboard and pointer interaction. Native screenshots are unedited client-area captures. `verify.py archive` packaged each per-DPI checklist, observations, build metadata, raw logs and screenshots. The outer archive retains descriptive screenshot paths, per-DPI archives and manifests, the 150% repeat runs and the system restoration record.

## System restoration and scope

Windows Settings added the Japanese input profile and official language features Basic typing, Japanese Supplemental Fonts and Japanese OCR. The installation screen grouped those components under required features. The Windows servicing inventory confirms those three feature families on the machine. Optional display-language pack, handwriting, text-to-speech and speech recognition were deselected. English (United States) remains first in the preferred language list. The default input override remains unset. Display and regional culture remain `en-US` with United States region.

The primary and secondary displays were restored to 100% with their original resolutions, and foreground input was restored to U.S. English (`0x0409`). The Japanese IME remains installed for regression testing. Test applications were closed.

This work covers the Windows candidate on the tested hardware, graphics backend and Japanese IME. Live cross-monitor DPI transitions and other IMEs were outside the tested matrix. Independent native Wayland, X11 and Apple Silicon macOS, supported production dependencies, and maintainer foundation approval remain open. ADRs 002–004 remain Proposed. M2 remains gated.
