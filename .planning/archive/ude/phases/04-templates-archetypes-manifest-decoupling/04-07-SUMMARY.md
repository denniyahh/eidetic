---
phase: 04-templates-archetypes-manifest-decoupling
plan: 07
subsystem: init
tags: [rust, init, backup, staging, tdd, two-phase]

requires:
  - phase: 04-03
    provides: effective-config render context and render_str_checked diagnostics used by init's renders
  - phase: 04-04
    provides: the sync engine and staging transaction init now writes through
provides:
  - "init backs up an unrecorded, uncommitted managed file that differs from what it writes to <file>.ude-<UTC stamp>.bak and prints every backup (D-08)"
  - "two-phase init: plan_init does every read, render, required-template check, symlink check and the missing-tracked scan with no write; apply_init_plan makes backups, then directories, then one StagedTransaction (D-10)"
  - "gitignore.repo ignores *.ude-*.bak (D-09)"
  - "init::{utc_backup_stamp, create_backup, nearest_existing_dir, InitAction, InitRecord, InitReport, InitPlan, InitInputs, ApplyReport, plan_init, apply_init_plan, MANAGED_RELS}"
affects: [04-08, 04-09, 04-10, init, sync]

actuals:
  tokens: 20800
  tasks: 3
  commits: 5
plan_head_before: 6243ac2630a27a514647ed0153344e772b300d4c
plan_head_after: 4c0b47fecbbf211db1a544a92952ae04f8d059da

tech-stack:
  added: []
  patterns:
    - "Plan/apply split: a pure planner returns an Eq plan; the applier is the only writer"
    - "Backups are created with create_new and a -1..-99 suffix, before any directory or staged write; a pre-commit failure removes them"
    - "State records are planned as intents (InitRecord) and applied at save time, because record_file stamps the current time"

key-files:
  created:
    - src/init.rs
  modified:
    - src/main.rs
    - templates/projects/generic/gitignore.repo
    - tests/e2e_lifecycle.rs

key-decisions:
  - "A file init must write whose template is missing is now an error (D-10 required assets), including .gitignore with no existing file and the MemPalace stage template under --mempalace."
  - "The git identity for the render context is read from the nearest existing directory, because the project directory no longer exists before the write phase."
  - "InitPlan holds state records as intents, not a ready ProjectState, so planning twice yields equal plans."
  - "Written scripts take their mode from staging's file_mode_for (an existing file keeps its bits plus exec bits; a new one gets 0755), replacing the unconditional chmod 0755."

patterns-established:
  - "assert_tree_unchanged(root, before, context) in e2e tests reports added, removed and changed paths instead of dumping two byte maps"

requirements-completed: [TMPL-02]

coverage:
  - id: D1
    description: "Re-init over a differing, unrecorded, uncommitted managed file keeps a timestamped backup beside it, names it in the output, and writes the template; identical content gets no backup"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_backs_up_modified_unrecorded_file"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_writes_template_over_uncommitted_file_when_template_exists"
        status: pass
      - kind: unit
        ref: "src/init.rs#init::tests::test_create_backup_never_overwrites"
        status: pass
      - kind: unit
        ref: "src/init.rs#init::tests::test_utc_backup_stamp_rows"
        status: pass
    human_judgment: false
  - id: D2
    description: "Every init refusal (missing template, render failure, unreadable .gitignore or committed file, failed backup) exits 2 and leaves the project byte-identical"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_preflight_failure_writes_nothing"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_refuses_unreadable_gitignore"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_refuses_unreadable_committed_file_without_template"
        status: pass
      - kind: unit
        ref: "src/init.rs#init::tests::test_plan_init_classifies_paths"
        status: pass
    human_judgment: false
  - id: D3
    description: "A recorded file is never written or backed up by re-init (D-07), and init has no --force flag (D-11)"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_reinit_recorded_file_gets_no_backup"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_has_no_force_flag"
        status: pass
    human_judgment: false
  - id: D4
    description: "Backups are ignored by the shipped .gitignore (D-09)"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_backs_up_modified_unrecorded_file"
        status: pass
    human_judgment: false

duration: 22min
completed: 2026-12-12
status: complete
---

# Phase 4 Plan 07: Safe re-init with backups and a two-phase pre-flight Summary

**Init now copies a modified, unrecorded file to `<file>.ude-<UTC YYYYMMDDTHHMMSSZ>.bak` (create_new, `-1`..`-99` on collision) before replacing it. It plans every read, render and refusal in `init::plan_init` with no write, then applies the plan through backups, directories and one `StagedTransaction`. A failure before the commit leaves the tree byte-identical.**

## Performance

- **Duration:** about 22 min
- **Started:** 2026-12-12T11:54Z
- **Completed:** 2026-12-12T12:16Z
- **Tasks:** 3 (Task 1 tracer, Tasks 2 and 3)
- **Files modified:** 4 (1 created)

## Accomplishments

- **Backups (D-08, D-09).** `utc_backup_stamp` formats a UTC stamp with Hinnant's `civil_from_days`, with no time crate. `create_backup`:
  - opens with `OpenOptions::create_new(true)` and tries `-1`..`-99` when the name is taken;
  - refuses a symlinked target or parent;
  - copies the original's permission bits;
  - removes a half-written backup.
  Init prints `✓ Backed up <rel> to <backup>` for each backup. `gitignore.repo` ignores `*.ude-*.bak`.
- **Two-phase init (D-10).** `plan_init` runs every pre-flight step with no write:
  - `committed_paths`;
  - the symlink checks, which now include each `<rel>.ude-<stamp>.bak` target;
  - a required-template check for every file it will write;
  - every render through `render_str_checked`, kept-ancestor renders included;
  - the reads of the existing `.gitignore`, committed files and files it would replace;
  - the missing-tracked `scan_project`.

  `apply_init_plan` then works in this order:
  1. It makes the backups. A failed backup removes the earlier ones.
  2. It creates the project and scaffold directories, recording which ones it created.
  3. It stages every write, including the kept `.gitignore` Graphify append, through one `StagedTransaction` with `file_mode_for`, and commits.
  4. It registers git config and saves `state.json`.

  A failure in steps 2 or 3 before the commit drops the transaction and removes this run's directories and backups. A failed commit keeps the backups.
- **Init arm.** The Init arm in `src/main.rs` now only resolves the path, loads config and state, resolves the type, builds the context, plans, applies and reports. Existing message strings are kept. The old helpers `materialize_template`, `render_and_write`, `set_executable` and `set_executable_if_written` are deleted.
- **Todo folded.** The todo "Make init refusals happen before any file is written" is folded in. The unreadable-`.gitignore` and unreadable-committed-file refusals now leave `snapshot_tree` unchanged.

## Task Commits

1. **Task 1 (RED): failing backup tests** - `c5adce3` (test)
2. **Task 1 (GREEN): back up modified unrecorded files before init writes** - `dfec7de` (feat)
3. **Task 2 (RED): failing pre-flight and no-write tests** - `e995e4a` (test)
4. **Task 2 (GREEN): plan every init read and refusal before the first write** - `023db59` (feat)
5. **Task 3: pin plan_init classification and planner purity** - `4c0b47f` (test)

Commit ledger: `git rev-list --count 6243ac2..HEAD` = 5 at SUMMARY time.

## Files Created/Modified

- `src/init.rs` (new):
  - backup helpers;
  - `InitAction`, `InitRecord`, `InitReport`, `InitPlan` (`backups()`), `InitInputs`, `ApplyReport`;
  - `plan_init`, `apply_init_plan`, `nearest_existing_dir`, `MANAGED_RELS`;
  - unit tests `test_utc_backup_stamp_rows`, `test_create_backup_never_overwrites` and `test_plan_init_classifies_paths`.
- `src/main.rs`: `pub mod init;`. The Init arm is reduced to plan/apply/report. The dead write helpers and their unit test `test_set_executable_reports_errors` are removed.
- `templates/projects/generic/gitignore.repo`: `# UDE init backups of replaced local files` and `*.ude-*.bak`.
- `tests/e2e_lifecycle.rs`:
  - new tests: `test_init_backs_up_modified_unrecorded_file`, `test_init_preflight_failure_writes_nothing` (rows a, b and c, each with a negative control), `test_init_has_no_force_flag` and `test_reinit_recorded_file_gets_no_backup`;
  - new helpers: `backups_in`, `any_backups`, `is_backup_stamp`, `init_rust` and `assert_tree_unchanged`;
  - extended refusal tests.

## Changed test expectations (traced to D-08 / D-10)

| Test | Change | Reason |
|------|--------|--------|
| test_init_writes_template_over_uncommitted_file_when_template_exists | Also expects one `scripts/check-in-container.sh.ude-*.bak` holding the old script | D-08 |
| test_init_refuses_unreadable_gitignore, test_init_refuses_unreadable_committed_file_without_template | Also assert the tree is unchanged by the refusal | D-10 (todo test-first step) |
| test_init_exits_2_when_it_cannot_read_or_compare (read row) | Used to assert the template write happened before the refusal. It now asserts `mise.toml` keeps its fixture bytes and the tree is unchanged | D-10: the read is part of the pre-flight |
| test_init_exits_2_when_a_git_step_fails (missing-template part) | Init with `new-worktree.sh`'s template missing now exits 2, naming it, with the tree and git config untouched. The include-order passes run with the template restored, and the script now exists | D-10 required assets |
| test_reinit_keeps_open_conflict_with_no_ancestor | The setup used a missing template to leave the hook unrecorded. It now asserts that init exits 2 with an untouched tree, then reaches the same no-ancestor state by dropping the hook's record from `state.json`. The conflict assertions are unchanged | D-10 required assets |

## Decisions Made

- See `key-decisions` in the frontmatter. In short:
  - A missing template for a file init must write is an error.
  - The git identity is read from the nearest existing directory.
  - The plan carries state-record intents.
  - Scripts take their mode from staging.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Render context lost the project's git identity for a new project directory**
- **Found during:** Task 2 (full-suite run, `test_push_skips_edit_over_static_template_with_logic`)
- **Issue:** `TemplateContext::build` runs `git config --get user.email` with the project directory as cwd. Directory creation now happens after planning, so for a new project that lookup failed and fell back to `developer@example.com`.
- **Fix:** Added `init::nearest_existing_dir`. The Init arm builds the context from the nearest existing ancestor, and git discovery resolves the same config from there.
- **Files modified:** src/init.rs, src/main.rs
- **Verification:** the consumer-email assertion passes, and so does the full suite.
- **Committed in:** 023db59

**2. [Rule 3 - Blocking] Flaky tree snapshot from git's detached auto-maintenance**
- **Found during:** Task 2 (parallel runs)
- **Issue:** the fixture's `git commit` starts `git maintenance --auto` in the background. Its transient `.git/objects/maintenance.lock` made `test_init_refuses_unreadable_committed_file_without_template` fail about once in four parallel runs ("removed .git/objects/maintenance.lock").
- **Fix:** the test sets `maintenance.auto false` and `gc.auto 0` in the fixture repository before its commit.
- **Files modified:** tests/e2e_lifecycle.rs
- **Verification:** 5 consecutive parallel runs of `test_init_ test_reinit_ test_push_` (54 tests each) all passed. Before the fix, 1 of 4 runs failed.
- **Committed in:** 023db59

**3. [Plan shape] InitPlan holds record intents instead of a ready state**
- **Issue:** `ProjectState::record_file` stamps `now_timestamp()`. A plan that held the final state could therefore differ between two runs, which would break Task 3's equal-plans row.
- **Fix:** `InitPlan` keeps the prior state (with the rendered project type set) plus `records: Vec<(PathBuf, InitRecord)>`. The applier builds the final state at save time.
- **Committed in:** 023db59

**4. [Cleanup] Dead write helpers removed**
- `materialize_template`, `render_and_write`, `set_executable` and `set_executable_if_written` have no callers once staging writes every file with its mode. They are deleted, together with `test_set_executable_reports_errors`, which only exercised them. `rendered_template` stays: init uses it for the MemPalace stage file.

---

**Total deviations:** 2 auto-fixed (1 Rule 1, 1 Rule 3), 1 plan-shape adjustment, 1 cleanup.
**Impact on plan:** all were needed for correctness or test reliability. No scope creep.

## TDD Gate Compliance

- **Task 1 RED** (`c5adce3`): `init.rs` stubs only (an empty stamp, an Err from create_backup). All four targets have nextest JUnit evidence in `.gsd/tdd-evidence/04-07/` (git-ignored), each `RED_EVIDENCE_OK`:
  - `task1-stamp-red`: failed on the `0` row, `""` vs `19700101T000000Z`.
  - `task1-backup-unit-red`: failed on the unwrap of the stub Err at the collision row.
  - `task1-backup-e2e-red`: init exit 0 and the In Sync assertion passed, then the backup count was 0 where 1 was expected. "custom" was lost.
  - `task1-container-backup-red`: the template-write assertion passed, then the backup count was 0.
  - Semantic assessment: each failed on the planned assertion, with no build or fixture fault.
- **Task 1 GREEN** (`dfec7de`): all four pass. Tracer gate (auto mode): the verify was re-run end to end and passed before expansion.
- **Task 2 RED** (`e995e4a`), with records:
  - `task2-preflight-red`: row (a) init exited 0 with the pre-push template deleted (expected 2).
  - `task2-gitignore-red`: the tree gained `.agents`, `.gitconfig`, `scratch`, `scripts` and `scripts/hooks` before the refusal.
  - `task2-committed-red`: every scaffolded file was written before the "Cannot read committed .gitconfig" refusal.
  - All three are `RED_EVIDENCE_OK`. Rows (b) and (c) of the pre-flight test were not reached in the RED run, because row (a) stops it first. They pass at GREEN with their negative controls.
- **Pins:** `test_init_has_no_force_flag` and `test_reinit_recorded_file_gets_no_backup` pin behaviour that already held (D-11, D-07). They passed on arrival. Each carries an in-test failing-direction control: the same command without `--force` succeeds, and removing `state.json` makes the same edit get a backup.
- **Task 2 GREEN** (`023db59`): all six listed tests pass.
- **Task 3** (`4c0b47f`): `test_plan_init_classifies_paths` is a characterization test of the finished planner, so it passed on arrival. Its failing control was a temporary mutation that forced backup-then-write for identical content. The test then failed, and the mutation was reverted before the commit.

## Verification

- `cargo nextest run --no-tests=fail --test e2e_lifecycle test_init_ test_reinit_`: 41 passed
- `cargo nextest run --no-tests=fail --bin ude init::`: 3 passed
- Task 2's six-test verify: 6 passed
- `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings`: exit 0
- `cargo test`: bin 582 passed and 1 ignored; e2e_lifecycle 174 passed
- Acceptance checks all PASS: `test -f src/init.rs`, `rg 'ude-\*\.bak' gitignore.repo`, `rg 'create_new\(true\)' src/init.rs`, `rg 'pub fn plan_init' src/init.rs`, `rg 'StagedTransaction::new\(' src/init.rs` and `rg 'init::plan_init\(' src/main.rs`
- After the e2e runs: TMPDIR is unset (system temp, outside the checkout). `git status` shows only the four pre-existing unrelated planning changes. `git config --local` holds only the expected remote, branch, gitflow and core keys.

## Issues Encountered

- `cargo` warns that the `walkdir` dependency is unused (the `unused_dependencies` manifest lint). This is pre-existing and out of scope. `walkdir` is used by the bin's code and tests.
- The bash guard reports ROADMAP plan-list drift for 04-01..04-03. This is pre-existing (also noted in 04-04).
- Edge outside this plan: a *kept* user `.gitignore` does not get the `*.ude-*.bak` rule. RESEARCH Pitfall 7 deferred this, so backups beside a project with its own `.gitignore` can appear as untracked files until the user ignores them.

## User Setup Required

None. No external service configuration is required.

## Next Phase Readiness

- Init is two-phase with backups. Plans 04-08..04-10 (kept-override state class, WR-02/WR-03/IN-01, central_repo for init) can add pre-flight checks to `plan_init` and writes to `apply_init_plan` instead of the Init arm.

## Self-Check: PASSED

- Files present: src/init.rs, src/main.rs, templates/projects/generic/gitignore.repo, tests/e2e_lifecycle.rs
- Commits reachable from HEAD: c5adce3, dfec7de, e995e4a, 023db59, 4c0b47f

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-12*
