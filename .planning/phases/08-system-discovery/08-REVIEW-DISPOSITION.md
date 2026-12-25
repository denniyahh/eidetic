---
phase: 08
review: 08-REVIEW.md
titles: json
findings:
  - id: CR-01
    severity: critical
    disposition: fixed
    title: "`rpm-ostree` reports `complete` while requested package changes are dropped"
  - id: WR-01
    severity: warning
    disposition: fixed
    title: "Linked Homebrew formulae are skipped in a `complete` row, and the gap is not documented"
  - id: WR-02
    severity: warning
    disposition: fixed
    title: "`resolve_tool` accepts home executables when the home is unknown or `HOME` is different"
  - id: WR-03
    severity: warning
    disposition: fixed
    title: "`--root` is resolved on the main thread without a time limit"
  - id: IN-01
    severity: info
    disposition: fixed
    title: "`systemctl` exit 1 with rows counts as `complete`"
  - id: IN-02
    severity: info
    disposition: fixed
    title: "A refused tool is reported as `provider-missing`"
  - id: IN-03
    severity: info
    disposition: fixed
    title: "Every working directory error is `access-denied`"
  - id: IN-04
    severity: info
    disposition: fixed
    title: "The property guard cannot notice a missing target"
open: 0
total: 8
recorded: 2026-12-25T03:57:42.894Z
---

# Phase 08: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-01 | critical | fixed | 08-REVIEW-FIX.md |
| WR-01 | warning | fixed | 08-REVIEW-FIX.md |
| WR-02 | warning | fixed | 08-REVIEW-FIX.md |
| WR-03 | warning | fixed | 08-REVIEW-FIX.md |
| IN-01 | info | fixed | 08-REVIEW-FIX.md |
| IN-02 | info | fixed | 08-REVIEW-FIX.md |
| IN-03 | info | fixed | 08-REVIEW-FIX.md |
| IN-04 | info | fixed | 08-REVIEW-FIX.md |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
