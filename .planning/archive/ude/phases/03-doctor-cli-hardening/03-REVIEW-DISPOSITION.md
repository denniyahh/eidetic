---
phase: 03
review: 03-REVIEW.md
titles: json
findings:
  - id: CR-01
    severity: critical
    disposition: fixed
    title: "TypeSafe eligibility and approval refer to different file snapshots"
  - id: CR-02
    severity: critical
    disposition: open
    title: "Reinitialization replaces staged hook content"
  - id: CR-03
    severity: critical
    disposition: fixed
    title: "Local push accepts PR mode and updates templates directly"
  - id: CR-04
    severity: critical
    disposition: fixed
    title: "Doctor passes hooks with a single unresolved Git index entry"
  - id: CR-05
    severity: critical
    disposition: fixed
    title: "Disk warnings hide hook index failures"
  - id: CR-06
    severity: critical
    disposition: fixed
    title: "Doctor accepts a different effective hook path"
  - id: CR-07
    severity: critical
    disposition: fixed
    title: "Global signing checks miss included values and valid Git booleans"
  - id: CR-08
    severity: critical
    disposition: open
    title: "Init registers the wrong include for nonstandard Git directories"
  - id: CR-09
    severity: critical
    disposition: fixed
    title: "Doctor rejects an otherwise valid signer file because of comment encoding"
  - id: WR-01
    severity: warning
    disposition: open
    title: "Init saves its ledger before a required comparison can fail"
  - id: WR-02
    severity: warning
    disposition: open
    title: "Loopback curl test can hang and uses inherited curl configuration"
  - id: WR-03
    severity: warning
    disposition: open
    title: "Agent-rule diagnostics say force is the only publication path"
  - id: WR-04
    severity: warning
    disposition: fixed
    title: "Impossible-state guard for transformed TypeSafe UTF-8"
  - id: CR-10
    severity: critical
    disposition: fixed
    title: "Valid Git index descendants reported as malformed"
  - id: WR-05
    severity: warning
    disposition: open
    title: "Remote progress can announce success before publication is confirmed"
open: 6
total: 15
recorded: 2026-12-11T12:03:43.996Z
---

# Phase 03: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-01 | critical | fixed | - (rechecked at fc68a3a, fix 48f5efa, fcf3f38, aaff96f and b6e0072) |
| CR-02 | critical | open | - |
| CR-03 | critical | fixed | - (rechecked at fc68a3a, fix f163ab2) |
| CR-04 | critical | fixed | - (rechecked at fc68a3a, fix 203a4bc) |
| CR-05 | critical | fixed | - (rechecked at fc68a3a, fix 654fc12) |
| CR-06 | critical | fixed | - (rechecked at fc68a3a, fix c5b9a16) |
| CR-07 | critical | fixed | - (rechecked at fc68a3a, fix a2d68da) |
| CR-08 | critical | open | - |
| CR-09 | critical | fixed | - (rechecked at fc68a3a, fix 688c54e) |
| WR-01 | warning | open | - |
| WR-02 | warning | open | - |
| WR-03 | warning | open | - |
| WR-04 | warning | fixed | - (rechecked at fc68a3a, fix 48f5efa) |
| CR-10 | critical | fixed | - (rechecked at fc68a3a, fix aa2c3e9) |
| WR-05 | warning | open | - |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
