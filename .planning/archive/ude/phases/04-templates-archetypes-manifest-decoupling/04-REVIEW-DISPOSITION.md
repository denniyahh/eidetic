---
phase: 04
review: 04-REVIEW.md
titles: json
findings:
  - id: WR-05
    severity: warning
    disposition: open
    title: "A mark on a file with no state record cannot be set again, and status offers a route that refuses"
  - id: WR-06
    severity: warning
    disposition: open
    title: "Route lines and the `--publish` confirmation promise publication for files push never publishes"
  - id: IN-01
    severity: info
    disposition: open
    title: "`sync-personal-env.sh auto` prints an error on every push when `GSD_PERSONAL_WORKSPACE` is unset (carried over, still open)"
  - id: IN-03
    severity: info
    disposition: open
    title: "Test-only `detect_for_project` keeps the old type chain and reads the host home (carried over, still open)"
  - id: IN-04
    severity: info
    disposition: open
    title: "Duplicated words in the `RenderFailure::describe` doc comment (carried over, still open)"
  - id: IN-05
    severity: info
    disposition: open
    title: "The global config location is documented as `~/.config`, but macOS reads `~/Library/Application Support` (carried over, still open)"
  - id: IN-06
    severity: info
    disposition: open
    title: "`--take-template` and `--project-only` ignore `sync.exclude`"
  - id: IN-07
    severity: info
    disposition: open
    title: "A take-template failure after the backup does not say what is already on disk"
  - id: IN-08
    severity: info
    disposition: open
    title: "A genuine project-only override keeps both `ude sync status` and `ude sync push` at exit 1 for good"
  - id: IN-09
    severity: info
    disposition: open
    title: "The base-ref shape check still accepts `refs/heads/<branch>` and prints a misleading fetch hint"
  - id: IN-10
    severity: info
    disposition: open
    title: "The doc comment for `open_sync_templates` is attached to `user_config_dir`"
  - id: CR-01
    severity: critical
    disposition: fixed
    title: "Init marks every committed managed file as a project-only override, so push from any fresh clone never publishes anything"
  - id: WR-01
    severity: warning
    disposition: fixed
    title: "Project-override markers can never be cleared"
  - id: WR-02
    severity: warning
    disposition: fixed
    title: "`ude sync status` says \"ready to push\" for a project-only override that push always skips"
  - id: WR-03
    severity: warning
    disposition: fixed
    title: "The TypeSafe gate sends a project-only `.agents/AGENTS.md` to the external API and can stop the whole push over a file push would skip"
  - id: WR-04
    severity: warning
    disposition: fixed
    title: "The scratch scripts mishandle a `refs/remotes/...` base ref that the boundary check accepts"
  - id: IN-02
    severity: info
    disposition: fixed
    title: "SPEC claims pull \"never replaces the override with the template\""
open: 11
total: 17
recorded: 2026-12-12T18:08:29.109Z
---

# Phase 04: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| WR-05 | warning | open | - |
| WR-06 | warning | open | - |
| IN-01 | info | open | - |
| IN-03 | info | open | - |
| IN-04 | info | open | - |
| IN-05 | info | open | - |
| IN-06 | info | open | - |
| IN-07 | info | open | - |
| IN-08 | info | open | - |
| IN-09 | info | open | - |
| IN-10 | info | open | - |
| CR-01 | critical | fixed | 04-11 (338947e, bb216fa); re-review reproduced the clone scenario (not in the current review) |
| WR-01 | warning | fixed | 04-13, 04-14 (ac8b120, 18854cc, a209333, da8cc74); residual gap tracked as WR-05 (not in the current review) |
| WR-02 | warning | fixed | 04-15 (741cfa3); wording follow-up tracked as WR-06 (not in the current review) |
| WR-03 | warning | fixed | 04-15 (ed36a2f) (not in the current review) |
| WR-04 | warning | fixed | 04-12 (78b3cf7), issue #17; residual tracked as IN-09 (not in the current review) |
| IN-02 | info | fixed | 04-15 (f6fbb7f) (not in the current review) |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
