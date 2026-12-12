---
phase: 04
review: 04-REVIEW.md
titles: json
findings:
  - id: CR-01
    severity: critical
    disposition: open
    title: "Init marks every committed managed file as a project-only override, so push from any fresh clone never publishes anything"
  - id: WR-01
    severity: warning
    disposition: open
    title: "Project-override markers can never be cleared"
  - id: WR-02
    severity: warning
    disposition: open
    title: "`ude sync status` says \"ready to push\" for a project-only override that push always skips"
  - id: WR-03
    severity: warning
    disposition: open
    title: "The TypeSafe gate sends a project-only `.agents/AGENTS.md` to the external API and can stop the whole push over a file push would skip"
  - id: WR-04
    severity: warning
    disposition: open
    title: "The scratch scripts mishandle a `refs/remotes/...` base ref that the boundary check accepts"
  - id: IN-01
    severity: info
    disposition: open
    title: "`sync-personal-env.sh auto` prints an error on every push when `GSD_PERSONAL_WORKSPACE` is unset"
  - id: IN-02
    severity: info
    disposition: open
    title: "SPEC claims pull \"never replaces the override with the template\""
  - id: IN-03
    severity: info
    disposition: open
    title: "Test-only `detect_for_project` keeps the old type chain and reads the host home"
  - id: IN-04
    severity: info
    disposition: open
    title: "Duplicated words in the `RenderFailure::describe` doc comment"
  - id: IN-05
    severity: info
    disposition: open
    title: "The global config location is documented as `~/.config`, but macOS reads `~/Library/Application Support`"
open: 10
total: 10
recorded: 2026-12-12T14:06:22.814Z
---

# Phase 04: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-01 | critical | open | - |
| WR-01 | warning | open | - |
| WR-02 | warning | open | - |
| WR-03 | warning | open | - |
| WR-04 | warning | open | - |
| IN-01 | info | open | - |
| IN-02 | info | open | - |
| IN-03 | info | open | - |
| IN-04 | info | open | - |
| IN-05 | info | open | - |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
