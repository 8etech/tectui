# ADR 001 — Runtime and Studio licensing

- Status — Accepted by the project owner
- Date — 2026-12-07
- Scope — Project licensing boundary and dependency direction

## Decision

TectUI runtime libraries and reusable framework libraries use MPL-2.0. TectUI Studio uses GPLv3. MPL-covered libraries may be used by Studio. They must remain usable independently and cannot depend on GPL-covered Studio-specific code.

Creating an application or interface document with TectUI does not by itself attach a TectUI license to that output. Copying or redistributing covered source or binaries carries the applicable license obligations. This decision leaves GPLv3-only versus GPLv3-or-later, the standalone CLI, and documentation licensing open.

## Context and alternatives

The owner chose file-level copyleft for reusable framework code and GPLv3 for the visual authoring application. A single GPL license for all new components would give the runtime a different embedding policy from the one the owner established. A single MPL license would remove the distinct Studio policy. The ownership and terms of existing code and third-party assets still govern any reuse.

## Structure and application

Keep the existing root GPLv3 license text. Store the official MPL-2.0 text in [LICENSES](../../LICENSES/MPL-2.0.txt). New M0-01 experimental source is marked MPL-2.0, including its disposable mock host. The host is a test fixture for native embedding. The GPL policy applies to the production Studio application when it is introduced. Use scoped package metadata and file notices for new code. Existing contribution notices and license files retain their terms.

MPL §3 governs shipping covered source and executables. Review §3.3 and the presence of any MPL Exhibit B notice before distributing a combined work with GPL Studio. Inspect dependency and asset notices for the actual release target. Do not infer their terms from this repository's package metadata. [MPL 2.0](https://www.mozilla.org/en-US/MPL/2.0/) · [Mozilla FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) · [GPLv3](https://www.gnu.org/licenses/gpl-3.0.html)

## Revisit conditions

Record follow-up decisions when CLI, documentation, or the GPL designation is settled. Escalate an observed dependency or distribution incompatibility to the owner. The split remains the governing policy.
