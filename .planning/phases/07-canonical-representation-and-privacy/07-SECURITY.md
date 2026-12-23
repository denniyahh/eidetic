---
phase: "07"
slug: canonical-representation-and-privacy
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-23"
source_commit: 4825482af3c38fb7fefd251530311fd62bdf06bc
---

# Phase 07 Security

## Trust Boundaries

| Boundary | Checked input or output |
|---|---|
| Synthetic capture to comparison | Approved identity and revision vocabulary, bounded diagnostics, typed coverage and supported contract versions |
| Candidate to local retention sink | Approved identifier, explicit selection and applicable policy, supported text and clear sanitizer result |
| Safe record to export | Explicit intent, selected fields and additional redactions in one preview used by both renderers |
| Property workflow to test runner | Read-only access, pinned checkout, disabled credential persistence and bounded test run |

## Threat Register

| Threat | Severity | Disposition | Control and evidence | Status |
|---|---|---|---|---|
| T-07-01 | medium | mitigate | `compare_captures` checks both version axes before projection. `phase07_incompatible_contract` and the standalone contract property passed. | closed |
| T-07-02 | medium | mitigate | `project_capture` checks duplicate keys. `summarize_changes` uses complete coverage and keyed evidence. The significant-change tests and contract property passed. | closed |
| T-07-03 | medium | mitigate | `canonicalize` sorts checked records, preserves step order and encodes typed fields. The fixed encoding and generated equivalence checks passed. | closed |
| T-07-04 | high | mitigate | `project_capture` uses approved identifiers and bounded diagnostic codes. The sensitive projection and A9 witnesses cover the preimage, evidence, sink and reports. | closed |
| T-07-05 | high | mitigate | `retain_artifacts` checks selection, policy, type, text eligibility and the sanitizer before admitting bytes. The binary consent cases and retention property passed. | closed |
| T-07-06 | high | mitigate | `select_export` checks independent intent and selection and applies redaction before rendering. The binary export cases and export property passed. | closed |
| T-07-07 | medium | mitigate | `tests/phase07_properties.rs` compiles the shared model and report. The exact Cargo wildcard ran four tests, and an unmatched target failed. | closed |
| T-07-08 | medium | mitigate | The YAML contract check verified read-only permissions, the pinned checkout, disabled credential persistence, scope and timeout. | closed |
| T-07-SC | low | mitigate | All three plans used the unchanged Cargo manifest and lockfile. The host cached dependency check passed and the new workflow reused the existing checkout pin. | closed |

## Accepted Risks

None. Verification covers synthetic fixtures and the local workflow contract. Live collection and a scheduled hosted run have separate acceptance evidence.

## Security Audit Trail

| Date | Threats | Closed | Open | Scope |
|---|---:|---:|---:|---|
| 2026-12-23 | 9 | 9 | 0 | Planned register at ASVS level 1, with source and named local tests checked |

The independent review identified a missing unavailable coverage row and declaration-order dependence in canonical key sorting. Both are resolved at `4825482`. Their focused baseline/control and repaired results are recorded in [07-REVIEW-FIX.md](07-REVIEW-FIX.md).
