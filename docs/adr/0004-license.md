# ADR 0004 · Apache-2.0

Status: accepted.

Context: the project should be open source, encourage integrations and retain clear attribution.

Options: Apache-2.0 permits proprietary modifications and commercial redistribution under attribution and license conditions, with an express patent grant. MPL-2.0 adds file-level copyleft for covered files when distributed. AGPL-3.0 adds strong copyleft and source-offer obligations for users interacting remotely with modified covered programs.

Decision: Apache-2.0 for VOID's original source. It suits reuse of the core and integration with independently installed browser processes. Review licenses again before bundling engines or network components. Sing-box has a GPL-family license and needs integration-specific review before distribution.

Consequences: downstream source changes may remain private under Apache-2.0. External Chromium, Firefox, WebKitGTK and future VPN components retain their own licenses and notices. Distributions must account for each included component separately.
