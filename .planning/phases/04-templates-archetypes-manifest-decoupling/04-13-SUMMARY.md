---
phase: 04-templates-archetypes-manifest-decoupling
plan: 13
subsystem: sync
tags: [sync, init, project-overrides, state, tdd, gap-closure]

requires:
  - phase: 04-templates-archetypes-manifest-decoupling
    provides: "project-only marks in .ude/state.json and push skipping them (04-09); init marks only kept files that differ from the render, kept_differs (04-11)"
provides:
  - "ProjectState::clear_project_override; ProjectState::remove_file also drops the mark"
  - "PullReport.cleared_overrides: ude sync pull clears the mark of every marked In Sync or Upstream Modified file, inside the staged state transaction"
  - "InitReport.cleared_overrides: re-init clears the mark of a recorded file whose bytes match the render (CRLF-insensitive)"
  - "Output line '<file>: matches the shared template again; no longer a project-only override' from pull and init"
affects: [04-14, 04-15, phase-04-verification]

actuals:
  tokens: 6483
  tasks: 3
  commits: 6

plan_head_before: fb20d47017f4667130c1b07ced523d7b68bba89f
plan_head_after: a209333626ae2683360aface5550eb32784e5b67

tech-stack:
  added: []
  patterns:
    - "A project-only mark has a lifecycle: set where a file differs from the render, cleared by pull, re-init or the end of tracking once it no longer differs"

key-files:
  created: []
  modified:
    - src/sync/state.rs
    - src/sync/mod.rs
    - src/init.rs
    - src/main.rs
    - tests/e2e_lifecycle.rs

key-decisions:
  - "Pull clears a mark only for In Sync and Upstream Modified files (the file equals, or is overwritten with, the render); Locally Modified, Merged, Conflicted, Local Deleted, Missing Upstream and Overridden keep it (D-26)"
  - "A pull whose only change is a cleared mark still stages and commits .ude/state.json; with nothing to clear the early return keeps state.json byte for byte"
  - "remove_file drops the mark, which covers every end-of-tracking caller without touching them (WR-01)"
  - "Re-init skips a recorded file that is absent, unreadable or not a regular file, has no template or fails to render: the mark stays and init does not fail"
  - "Status and push never clear a mark; .ude/state.json stays at version 3 with no new field"

patterns-established:
  - "Clearing state for a file happens in the same staged state transaction as the file writes, committed after them (D-05)"

requirements-completed: [TMPL-02]

coverage:
  - id: D1
    description: "Stale clone: init marks a committed script equal to an older render; push is refused while marked; after git pull brings the render, ude sync pull prints the clearing line, the mark is gone, and an edit publishes; source templates untouched"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_stale_clone_override_clears_after_pull"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_pull_merges_into_kept_override"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_clone_init_edit_push_publishes"
        status: pass
    human_judgment: false
  - id: D2
    description: "Pull clears marks exactly for In Sync and Upstream Modified files; Locally Modified, Merged and Conflicted keep them; an unmarked In Sync pull leaves state.json byte for byte; Upstream Deleted ends the mark with the record; state version stays 3"
    requirement: TMPL-02
    verification:
      - kind: unit
        ref: "src/sync/mod.rs#test_pull_clears_override_rows"
        status: pass
      - kind: unit
        ref: "src/sync/state.rs#test_remove_file_drops_override"
        status: pass
    human_judgment: false
  - id: D3
    description: "Re-init clears the mark of a recorded file equal to the render (LF or CRLF), keeps it when the file differs, has no template or is absent, and still plans Skip for the file; e2e clone re-init clears and the next edit publishes, with a control re-init that keeps the mark"
    requirement: TMPL-02
    verification:
      - kind: unit
        ref: "src/init.rs#test_plan_init_clears_matching_override"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_reinit_clears_override_once_file_matches"
        status: pass
    human_judgment: false
  - id: D4
    description: "Full gate green"
    verification:
      - kind: other
        ref: "cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test (594 unit passed, 1 ignored; 185 e2e passed)"
        status: pass
    human_judgment: false

duration: 8min
completed: 2026-12-12
status: complete
---

# Phase 4 Plan 13: Self-Clearing Project-Only Marks Summary

**A project-only mark now lasts only while its file differs from the shared render (D-26, WR-01). `ude sync pull` clears it for files it leaves equal to the render, re-init clears it for recorded files that match the render again, and ending tracking drops it. Pull and init print `<file>: matches the shared template again; no longer a project-only override`. A stale clone becomes publishable once the team's update arrives (D-31).**

## Performance

- **Duration:** about 8 min
- **Started:** 2026-12-12T16:46:32Z
- **Completed:** 2026-12-12T16:54:31Z
- **Tasks:** 3 (all TDD; Task 1 is the tracer)
- **Files modified:** 5

## Accomplishments

- `ProjectState::clear_project_override(&mut self, rel_path: &Path) -> bool` in `src/sync/state.rs`. The `mark_project_override` doc comment now says a mark means "differs from the shared render and is this project's own", set by init or by hand.
- `pull_updates` collects `clears`: every state with `project_override` whose status is `InSync` or `UpstreamModified`. `clears.is_empty()` joins the early-return condition. In pass 2, after the deletions and before staging, each mark is cleared in `project_state` and pushed onto `PullReport.cleared_overrides`. The state is committed after the file renames, so a failed pull clears nothing (T-04-40).
- `ProjectState::remove_file` removes the files record and the mark. That covers the pull deletions, the resolve deletion paths and the push ledger without changing them.
- `plan_init`, after the D-25 marking loop, checks each recorded, marked managed path. The file must be a regular file and readable, and `kept_ancestor` must return `Some`. If `kept_differs` is then false, the mark is cleared and the path goes onto `InitReport.cleared_overrides`. Every other case keeps the mark. Recorded files still get `InitAction::Skip`.
- The pull arm (after the applied line) and the init arm (after the kept-committed lines) print one line per cleared path.
- Issue #14 comment with `## Attribution` for WR-01 (fb0980c, author Dennis Kim with Claude Opus 5.5 co-author, missed safeguard): https://github.com/denniyahhco/universal-dev-env/issues/14#issuecomment-7655856836, posted 2026-12-12T16:47:17Z, before the first fix commit `ac8b120`.

## Hook Points as Built

| Where | Clears when | Keeps when |
|-------|-------------|------------|
| `ude sync pull` (`SyncEngine::pull_updates`) | the marked file is In Sync, or Upstream Modified (pull writes the render) | Locally Modified, Merged, Conflicted, Conflict Pending, Local Deleted, Missing Upstream, Overridden |
| `ProjectState::remove_file` | always: tracking ends (Upstream Deleted, Both Deleted, a published deletion, a resolved deletion conflict) | n/a |
| `ude init` re-run (`init::plan_init`) | a recorded, marked file whose bytes match the render (fingerprint, CRLF-insensitive) | the file is absent, unreadable or not a regular file, or it differs; the template is missing; the render fails |
| `ude sync status`, `ude sync push` | never | always |

Limit, as planned: a stale clone's own `ude sync pull` reads the older render as Locally Modified, because the fresh-clone init recorded the current render as the ancestor. So that pull neither updates the file nor clears the mark. The file reaches the render through a teammate's update arriving by `git pull` (tested here) or through `ude sync resolve <file> --take-template` (plan 04-14). After either, these hooks clear the mark.

## Task Commits

1. **Task 1 (RED): stale-clone e2e** - `b7a9992` (test)
2. **Task 1 (GREEN): clear a mark once pull leaves the file in sync** - `ac8b120` (fix, Refs: #14)
3. **Task 2 (RED): pull clearing rows and remove_file row** - `51c9dcf` (test)
4. **Task 2 (GREEN): drop a mark when tracking ends** - `18854cc` (fix, Refs: #14)
5. **Task 3 (RED): re-init clearing rows and e2e** - `703268f` (test)
6. **Task 3 (GREEN): clear a mark at re-init when the file matches** - `a209333` (fix, Refs: #14)

No REFACTOR commits were needed.

## TDD Evidence

RED evidence comes from the nextest JUnit report (`target/nextest/default/junit.xml`), checked with `gsd-tools check tdd-red-evidence`. The records are in `.gsd/tdd-evidence/04-13/`, which is git-ignored (`git check-ignore` exit 0). Every record returned `RED_EVIDENCE_OK`.

- **Task 1 RED** (`b7a9992`), record `task1-e2e-red`: `test_stale_clone_override_clears_after_pull` passed every precondition first. The clone's init marked exactly `scripts/check-in-container.sh`. The control push exited 1 with the project-only override line and left the store unchanged. A's pull and B's `git pull --ff-only` put the render in place. The test then failed on the planned clearing-line assertion (tests/e2e_lifecycle.rs:8899): B's pull printed "No pending upstream updates to apply." and kept the mark. This reproduces WR-01.
- **Task 2 RED** (`51c9dcf`), two records:
  - `task2-pull-rows-red`: `sync::tests::test_pull_clears_override_rows`. Rows (a) to (f) passed after Task 1, as the plan said they might. Row (g) failed on the mark assertion (src/sync/mod.rs:6020) after its deletion and tombstone assertions passed.
  - `task2-remove-file-red`: `sync::state::tests::test_remove_file_drops_override` failed on its first assertion (src/sync/state.rs:447): `remove_file` kept the mark.
- **Task 3 RED** (`703268f`), two records:
  - `task3-unit-red`: `init::tests::test_plan_init_clears_matching_override`. In row (a) the `Skip` assertion passed, then the mark was still set (src/init.rs:1124). The "git ls-files failed" stderr line is expected, because the fixture has no `.git` by design.
  - `task3-e2e-red`: `test_reinit_clears_override_once_file_matches`. The control re-init kept the mark and printed no clearing line. The test then failed on the clearing-line assertion after the overwrite (tests/e2e_lifecycle.rs:8980).
  - Rows (b) to (e) of the unit test were not observed separately before GREEN, because the test stops at row (a). They pass after GREEN.
- **Tracer gate:** auto chain is active (`workflow._auto_chain_active` true). After `ac8b120`, Task 1's verify command was run (3/3 passed) before Task 2 started.
- **GREEN:** Task 2 verify passed 17/17 (`state::` plus both new tests). Task 3 verify passed 3/3 unit and 48/48 e2e (`test_init_`, `test_reinit_` and both named tests).

## Files Created/Modified

- `src/sync/state.rs`: `clear_project_override`, `remove_file` drops the mark, updated doc comments, `test_remove_file_drops_override`.
- `src/sync/mod.rs`: `PullReport.cleared_overrides`, clearing in `pull_updates`, the `override_fixture` helper, `test_pull_clears_override_rows`.
- `src/init.rs`: `InitReport.cleared_overrides`, clearing in `plan_init`, `test_plan_init_clears_matching_override`.
- `src/main.rs`: the clearing line in the pull and init arms.
- `tests/e2e_lifecycle.rs`: `test_stale_clone_override_clears_after_pull`, `test_reinit_clears_override_once_file_matches`.

## Decisions Made

- Re-init also requires a regular file (`symlink_metadata` is a file) before it reads and compares. A symlinked managed path keeps its mark. This is conservative and matches init's refusal to write through symlinks.
- Row (g) in the pull test asserts that `cleared_overrides` is empty and `deleted` names the file. The mark ends because tracking ends, not because the file matches, so the report does not call it cleared.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] The Task 3 RED commit declares `InitReport.cleared_overrides`**
- **Found during:** Task 3 RED
- **Issue:** The unit test reads `plan.report.cleared_overrides`. Without the field, the RED run is a build failure, which the classifier refuses as `build_failure`.
- **Fix:** `703268f` adds the field with its doc comment and no logic, so it is always empty. The test then failed on its mark assertion. The clearing logic and the output line arrived in `a209333`.
- **Files modified:** src/init.rs
- **Verification:** `task3-unit-red` returned `RED_EVIDENCE_OK` on an assertion failure.
- **Committed in:** `703268f`

**Total deviations:** 1 auto-fixed (Rule 3). **Impact:** none on behaviour. The test commit carries one inert field.

## Issues Encountered

- A bash-command-guard hook kept reporting GSD index drift: ROADMAP.md does not list 04-01..04-03-PLAN.md. This predates this plan and was left alone, as in 04-11 and 04-12.
- The project commit hook ran gitleaks on every commit and found no leaks.

## Repository Hygiene

- `git status --porcelain --ignored -- templates` is empty after all e2e runs and the full gate. Both new e2e tests use per-fixture template stores, and the stale-clone test snapshots `CARGO_MANIFEST_DIR/templates` before and after.
- The `git config --local --list` hash was identical before the first test run and after the full gate (`0a22ab1a...`).
- `git status --short` shows only the four pre-existing unrelated paths.
- `graphify update .` ran and reported the code graph current.

## Known Stubs

None.

## User Setup Required

None. No external service configuration is required.

## Next Phase Readiness

Ready for 04-14 (`ude sync resolve <file> --take-template`), which gives a clone acting alone a way to bring a file to the render so that these hooks clear its mark. WR-01 is closed by this plan; issue #14 stays open for the remaining WR-02/WR-03 follow-ups.

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-12*

## Self-Check: PASSED

- Files: src/sync/state.rs, src/sync/mod.rs, src/init.rs, src/main.rs, tests/e2e_lifecycle.rs FOUND; all five new test functions present
- Commits: b7a9992, ac8b120, 51c9dcf, 18854cc, 703268f, a209333 FOUND (ancestors of HEAD)
