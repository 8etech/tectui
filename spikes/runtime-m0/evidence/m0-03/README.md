# M0-03 evidence index

- [Environment and upstream inventory](environment-and-upstream.txt) records Windows and Rust versions, available input and DPI settings, published versions, source revisions and inspected upstream heads.
- [Released provider](accesskit-released.txt) records raw UIA property support and the clipped action on published AccessKit.
- [Candidate provider](accesskit-ancestor.txt) records visible, partial and full reads plus descendant identity through an ancestor-only update.
- [Candidate subscriptions](accesskit-notifications.txt) add observed property-change notifications, with ancestor Name changes as the positive control.
- [Native Windows candidate procedure](windows-candidate.txt) and [runtime trace excerpt](native-trace.txt) record hosted and standalone input, naming, visibility and action evidence.
- [Windows regressions](windows-regressions.txt) record the workspace and both spike graphs. [Dependency comparison](dependency-diff.txt) shows the two isolated overrides.
- [WSL2 workspace run](wsl-headless.txt) includes the initial offline spike cache miss. The [successful locked spike retry](wsl-spike-headless.txt) records the six headless tests.

[M0-03 report](../../../../docs/planning/M0-03-REPORT.md) · [Reproduction and native verification](../../examples/m0_03/NATIVE-VERIFICATION.md)
