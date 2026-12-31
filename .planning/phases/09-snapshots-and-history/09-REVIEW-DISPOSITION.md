---
phase: 09
review: 09-REVIEW.md
titles: json
findings:
  - id: CR-01
    severity: critical
    disposition: fixed
    title: "Published rpm-ostree captures can fail their own decoder"
  - id: CR-02
    severity: critical
    disposition: fixed
    title: "A moved project root can prove removal at its old label"
  - id: CR-03
    severity: critical
    disposition: fixed
    title: "Executable reselection inside one directory advances complete history"
  - id: WR-01
    severity: warning
    disposition: fixed
    title: "Catalog-size rejection leaves a body on every retry"
  - id: WR-02
    severity: warning
    disposition: fixed
    title: "Existing-capture naming needs different uncertainty recovery advice"
  - id: CR-04
    severity: critical
    disposition: fixed
    title: "Nested project roots outside home retain an incorrect label proof after relocation"
open: 0
total: 6
recorded: 2026-12-31T03:38:59.218Z
---

# Phase 09: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-01 | critical | fixed | 09-REVIEW-FIX.md (not in the current review) |
| CR-02 | critical | fixed | 09-REVIEW-FIX.md (not in the current review) |
| CR-03 | critical | fixed | 09-REVIEW-FIX.md (not in the current review) |
| WR-01 | warning | fixed | 09-REVIEW-FIX.md (not in the current review) |
| WR-02 | warning | fixed | 09-REVIEW-FIX.md (not in the current review) |
| CR-04 | critical | fixed | 09-REVIEW-FIX.md (not in the current review) |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
