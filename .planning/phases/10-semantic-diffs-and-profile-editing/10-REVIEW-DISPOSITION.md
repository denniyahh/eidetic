---
phase: 10
review: 10-REVIEW.md
titles: json
findings:
  - id: CR-01
    severity: critical
    disposition: open
    title: "A conflicting retained version can be adopted as a unique value"
  - id: CR-02
    severity: critical
    disposition: open
    title: "Unobserved paths outside the scan can be reported as drift"
  - id: CR-03
    severity: critical
    disposition: open
    title: "A changed profile pin suppresses changes on the same target"
  - id: CR-04
    severity: critical
    disposition: open
    title: "Adoption restrictions erase supported drift explanations"
  - id: CR-05
    severity: critical
    disposition: open
    title: "Hypothetical mappings can advertise an impossible copy"
  - id: CR-06
    severity: critical
    disposition: open
    title: "Filtering by declaration key hides its mapping conflict"
  - id: CR-07
    severity: critical
    disposition: open
    title: "Promotion accepts a value the selected descendant never set"
  - id: WR-01
    severity: warning
    disposition: open
    title: "Declared copy does not charge source evaluation to the shared budget"
  - id: WR-02
    severity: warning
    disposition: open
    title: "CI can count ordinary tests as generated property coverage"
  - id: WR-03
    severity: warning
    disposition: open
    title: "The CI guard test runs every failure case but checks a random subset"
open: 10
total: 10
recorded: 2027-01-01T09:38:24.149Z
---

# Phase 10: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-01 | critical | open | - |
| CR-02 | critical | open | - |
| CR-03 | critical | open | - |
| CR-04 | critical | open | - |
| CR-05 | critical | open | - |
| CR-06 | critical | open | - |
| CR-07 | critical | open | - |
| WR-01 | warning | open | - |
| WR-02 | warning | open | - |
| WR-03 | warning | open | - |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
