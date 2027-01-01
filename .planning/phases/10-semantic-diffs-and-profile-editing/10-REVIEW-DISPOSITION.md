---
phase: 10
review: 10-REVIEW.md
titles: json
findings:
  - id: CR-08
    severity: critical
    disposition: fixed
    title: "An ambiguous or uncopyable alternative silently becomes a missing provider"
  - id: CR-09
    severity: critical
    disposition: fixed
    title: "Single-runtime probes still certify absence for names they never checked"
  - id: CR-10
    severity: critical
    disposition: fixed
    title: "Dependency validation can still make a selectable observation impossible to copy"
  - id: CR-01
    severity: critical
    disposition: fixed
    title: "A conflicting retained version can be adopted as a unique value"
  - id: CR-02
    severity: critical
    disposition: fixed
    title: "Unobserved paths outside the scan can be reported as drift"
  - id: CR-03
    severity: critical
    disposition: fixed
    title: "A changed profile pin suppresses changes on the same target"
  - id: CR-04
    severity: critical
    disposition: fixed
    title: "Adoption restrictions erase supported drift explanations"
  - id: CR-05
    severity: critical
    disposition: fixed
    title: "Hypothetical mappings can advertise an impossible copy"
  - id: CR-06
    severity: critical
    disposition: fixed
    title: "Filtering by declaration key hides its mapping conflict"
  - id: CR-07
    severity: critical
    disposition: fixed
    title: "Promotion accepts a value the selected descendant never set"
  - id: WR-01
    severity: warning
    disposition: fixed
    title: "Declared copy does not charge source evaluation to the shared budget"
  - id: WR-02
    severity: warning
    disposition: fixed
    title: "CI can count ordinary tests as generated property coverage"
  - id: WR-03
    severity: warning
    disposition: fixed
    title: "The CI guard test runs every failure case but checks a random subset"
open: 0
total: 13
recorded: 2027-01-01T10:59:22.306Z
---

# Phase 10: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-08 | critical | fixed | 10-REVIEW-FIX.md (not in the current review) |
| CR-09 | critical | fixed | 10-REVIEW-FIX.md (not in the current review) |
| CR-10 | critical | fixed | 10-REVIEW-FIX.md (not in the current review) |
| CR-01 | critical | fixed | 10-REVIEW-FIX.md (not in the current review) |
| CR-02 | critical | fixed | 10-REVIEW-FIX.md (not in the current review) |
| CR-03 | critical | fixed | 10-REVIEW-FIX.md (not in the current review) |
| CR-04 | critical | fixed | 10-REVIEW-FIX.md (not in the current review) |
| CR-05 | critical | fixed | 10-REVIEW-FIX.md (not in the current review) |
| CR-06 | critical | fixed | 10-REVIEW-FIX.md (not in the current review) |
| CR-07 | critical | fixed | 10-REVIEW-FIX.md (not in the current review) |
| WR-01 | warning | fixed | 10-REVIEW-FIX.md (not in the current review) |
| WR-02 | warning | fixed | 10-REVIEW-FIX.md (not in the current review) |
| WR-03 | warning | fixed | 10-REVIEW-FIX.md (not in the current review) |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
