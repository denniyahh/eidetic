---
phase: 04-templates-archetypes-manifest-decoupling
plan: 09
subsystem: sync
tags: [rust, sync, init, state, push, tdd, schema-version]

requires:
  - phase: 04-07
    provides: two-phase init (plan_init / apply_init_plan) and the KeepCommitted / KeepGitignore actions the override marking reads
  - phase: 04-08
    provides: the re-init behaviour this plan builds on
provides:
  - "ProjectState.project_overrides: BTreeSet<String> (omitted when empty) with mark_project_override / is_project_override"
  - "plan_init marks every committed-kept file and the kept .gitignore (with or without gitignore.repo) as a project-only override (D-13)"
  - "PushResult::Success.skipped_overrides; push prints '<file>: kept by init as a project-only override, never published' and exits 1"
  - "CURRENT_STATE_VERSION = 3 with an in-memory 2-to-3 load migration; v1 migrates straight to 3; newer and version 0 files are refused"
  - "docs/SPECIFICATION.md §3.2 Sync State: project_overrides, the version rules, and the pre-version-3 kept-file limitation"
affects: [04-10, sync, init, state.json]

actuals:
  tokens: 6410
  tasks: 3
  commits: 4
plan_head_before: cc2ff5fae59d318cd9c5ccf1a0ccd05a1ffc05ab
plan_head_after: 11946f71fac991b1c66dacbf2246313f84b580b2

tech-stack:
  added: []
  patterns:
    - "A schema change that older binaries would silently drop is a version bump; older versions migrate in memory on load and the file is only rewritten by the next save (Phase 1 D-07)"
    - "Push skips a class of files through a dedicated PushResult::Success list that main.rs counts in other_skips (D-10 skip pattern)"

key-files:
  created: []
  modified:
    - src/sync/state.rs
    - src/sync/mod.rs
    - src/main.rs
    - src/init.rs
    - tests/e2e_lifecycle.rs
    - docs/SPECIFICATION.md

key-decisions:
  - "Task 2 resolved by operator (Dennis Kim): v3. .ude/state.json moves to version 3 for project_overrides; a version 2 file migrates on load with no user action, and a file newer than the binary is refused with the 'written by a newer ude ... upgrade ude' error, never reset (Phase 1 D-07)."
  - "Init marks only files it keeps in this run (KeepCommitted, KeepGitignore); has_record is unchanged, so an override still has its normal files record and pull keeps merging into it."
  - "An override is skipped by push for an edit, a new file and a deletion alike, so push never creates a shared template from a kept file."

patterns-established:
  - "Version constants per schema (RAW_HASH_STATE_VERSION = 1, FINGERPRINT_STATE_VERSION = 2) with one load arm each"

requirements-completed: [TMPL-02]

coverage:
  - id: D1
    description: "Push never publishes a file init kept: it prints the override line, leaves gitignore.repo byte-identical, still publishes an ordinary edit in the same push, and exits 1"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_push_skips_init_kept_override"
        status: pass
    human_judgment: false
  - id: D2
    description: "With gitignore.repo absent, push does not create the shared template from the kept .gitignore and exits 1 with the override line"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_keeps_uncommitted_gitignore_when_template_is_absent"
        status: pass
    human_judgment: false
  - id: D3
    description: "Override markers survive save and load; an empty set is not serialized"
    requirement: TMPL-02
    verification:
      - kind: unit
        ref: "src/sync/state.rs#sync::state::tests::test_project_overrides_roundtrip"
        status: pass
    human_judgment: false
  - id: D4
    description: "state.json version 3: a version 2 file loads as version 3 with every record unchanged and is not rewritten by the load; the next save writes 3; v1 migrates to 3; versions 4, 99 and 0 are refused without touching the file"
    requirement: TMPL-02
    verification:
      - kind: unit
        ref: "src/sync/state.rs#sync::state::tests::test_state_v2_loads_as_v3"
        status: pass
      - kind: unit
        ref: "src/sync/state.rs#sync::state::tests::test_load_future_version_errors"
        status: pass
      - kind: unit
        ref: "src/sync/state.rs#sync::state::tests::test_migrate_v1_content_record"
        status: pass
    human_judgment: false
  - id: D5
    description: "Pull still merges upstream template changes into a kept override (or writes a .conflict sidecar), never replaces it, and keeps the override marker"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_pull_merges_into_kept_override"
        status: pass
    human_judgment: false
  - id: D6
    description: "docs/SPECIFICATION.md documents project_overrides, the push skip with exit 1, pull merging, the version 3 rules and the pre-version-3 kept-file limitation"
    verification: []
    human_judgment: true
    rationale: "Prose accuracy against the shipped behaviour; no test reads the specification"

duration: 31min
completed: 2026-12-12
status: complete
---

# Phase 4 Plan 9: Kept-Override Publish Guard Summary

**Files init keeps over the shared template are recorded as project-only overrides in a version 3 `.ude/state.json`; `ude sync push` skips them with exit 1, pull still merges into them, and older ude binaries refuse the file instead of dropping the markers.**

## Performance

- **Duration:** about 31 min wall clock, including the operator wait at the Task 2 checkpoint
- **Started:** 2026-12-12T12:46:33Z (first recorded test run, Task 1 RED)
- **Completed:** 2026-12-12T13:18Z
- **Tasks:** 3 (Task 2 was a decision checkpoint with no commit)
- **Files modified:** 6

## Accomplishments

- Push can no longer publish a file init kept, with or without its template (T-04-25 mitigated). It names each skipped file, publishes the rest and exits 1.
- `.ude/state.json` is version 3. Version 1 and 2 files migrate on load with no user action. A newer file is refused and never reset (T-04-26 mitigated).
- Pull merging into a kept override is now covered by a test, including that the override marker survives the pull.
- docs/SPECIFICATION.md gains §3.2 Sync State and notes in §2.2 (init), §2.3 pull and push.

## Task Commits

1. **Task 1 (RED): failing tests for pushing files init kept** - `547d16e` (test)
2. **Task 1 (GREEN): never publish files init kept over the shared template** - `fb0980c` (fix)
3. **Task 2: state version decision** - no commit (checkpoint:decision, resolved by the operator: v3)
4. **Task 3 (RED): failing tests for state version 3 migration** - `daea8fb` (test)
5. **Task 3 (GREEN): bump state.json to version 3 to guard override markers** - `11946f7` (fix)

Commit ledger: `git rev-list --count cc2ff5f..HEAD` = 4 at SUMMARY time. Every commit references issue #14.

## Files Created/Modified

- `src/sync/state.rs`: `project_overrides` set and accessors, `CURRENT_STATE_VERSION = 3`, `FINGERPRINT_STATE_VERSION` load arm, `test_project_overrides_roundtrip`, `test_state_v2_loads_as_v3`, v1 migration tests now expect version 3
- `src/sync/mod.rs`: `PushResult::Success.skipped_overrides`; `push_updates` moves an override's edit, new file or deletion there; `test_scan_after_v1_migration_in_sync` expects a saved version 3
- `src/main.rs`: Push arm prints the override line and counts it in `other_skips` (exit 1)
- `src/init.rs`: `plan_init` marks `KeepCommitted` and `KeepGitignore` paths as overrides
- `tests/e2e_lifecycle.rs`: `test_push_skips_init_kept_override`, `test_pull_merges_into_kept_override`, push step in `test_init_keeps_uncommitted_gitignore_when_template_is_absent`, version 3 in `test_cli_e2e_init_and_sync_lifecycle`
- `docs/SPECIFICATION.md`: `project_overrides`, the version rules and the known limitation

## Decisions Made

- Task 2 resolved by operator (Dennis Kim): v3.
- The 2-to-3 migration only sets the version in memory. The records load unchanged and `project_overrides` defaults to empty. The file on disk changes only on the next save.

## TDD Gate Compliance

RED evidence is the nextest JUnit report, checked with `gsd-tools check tdd-red-evidence`. The records are in `.gsd/tdd-evidence/04-09/` (git-ignored). Every record returned `RED_EVIDENCE_OK`.

- **Task 1 RED** (`547d16e`), three records:
  - `task1-e2e-push-skip-red`: the control passed (the ordinary edit to `check-in-container.sh` published). The test then failed on the byte-identity assertion: push overwrote `gitignore.repo` with the kept file and exited 0.
  - `task1-e2e-template-absent-red`: the init, status and pull steps passed. The new push step failed because push created `gitignore.repo` from the kept file.
  - `task1-unit-red`: failed on `loaded.is_project_override(".gitignore")` against the no-op stub, after the empty-set serialization checks passed.
  - Semantic assessment: each target ran and failed on its planned assertion. There was no build or fixture fault.
  - **GREEN** (`fb0980c`): all three pass. Tracer gate (interactive, end-of-phase, automated-only verify): the Task 1 verify tests were re-run in this continuation before Task 3 (the push-skip and template-absent e2e tests, and the roundtrip in the `state::` run). All passed.
- **Task 3 RED** (`daea8fb`), record `task3-unit-red`: `test_state_v2_loads_as_v3` failed on the version assertion (`left: 2, right: 3`) at src/sync/state.rs:521. The four `test_migrate_v1_*` tests, now expecting version 3, failed on their version assertion in the same way.
  - Semantic assessment: it failed on the planned assertion against `CURRENT_STATE_VERSION = 2`. There was no build or fixture fault.
  - `test_pull_merges_into_kept_override` passed on its first run. It pins pull behaviour that already existed (see Deviations), so it has no RED evidence.
  - **GREEN** (`11946f7`): all 15 `state::` tests and the three plan e2e tests pass.
- Each `test(04-09)` commit comes before its `fix(04-09)` commit. There are no REFACTOR commits.

## Verification

- `cargo nextest run --no-tests=fail --bin ude state::`: 15 passed.
- `cargo nextest run --no-tests=fail --test e2e_lifecycle test_pull_merges_into_kept_override test_push_skips_init_kept_override test_init_keeps_uncommitted_gitignore_when_template_is_absent`: 3 passed.
- Full gate: `cargo fmt --check` exit 0. `cargo clippy --workspace --all-targets -- -D warnings` exit 0 (checked on its own, not through a pipe). `cargo test`: bin ude 585 passed and 1 ignored; e2e_lifecycle 179 passed. Exit 0.
- `cargo nextest run --no-tests=fail --no-fail-fast`: 764 passed, 1 skipped. Exit 0.
- `git config --local --list` was the same before and after the e2e runs, and `git status` shows only the pre-existing unrelated changes.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Two more tests pinned the saved state version at 2**
- **Found during:** Task 3 full gate
- **Issue:** `sync::tests::test_scan_after_v1_migration_in_sync` (src/sync/mod.rs) and `test_cli_e2e_init_and_sync_lifecycle` (tests/e2e_lifecycle.rs) asserted `"version": 2` in the saved file. The plan's interface notes listed only the src/sync/state.rs tests.
- **Fix:** both now expect version 3, the planned behaviour.
- **Files modified:** src/sync/mod.rs, tests/e2e_lifecycle.rs
- **Verification:** the full `cargo test` and nextest runs above pass.
- **Committed in:** `11946f7`

### Operator-visible narrowing (known limitation)

A file kept by an init that ran before this phase already has a state record. Re-init never writes or re-records a recorded file (D-07), so that file never gets the override marker and push can still publish it. This narrows the folded todo "Never publish files that init kept over the shared template" for projects that were initialized before this phase. The limitation was presented to the operator together with the Task 2 decision. The operator replied "v3", with no separate acknowledgement text. docs/SPECIFICATION.md §3.2 ("Known limitation") says the same. No follow-up todo was requested or created.

### Pin test with no RED

`test_pull_merges_into_kept_override` passed when it was first written. Pull already merged into a file that has a normal files record, and Task 1 left `has_record` unchanged. The test pins that behaviour, as the plan title says ("pin the pull behaviour"). Its precondition (init recorded the kept `.gitignore` as an override) and its post-pull marker check tie it to this plan.

---

**Total deviations:** 1 auto-fixed (Rule 1), 1 operator-visible limitation (documented as planned), 1 pin test with no RED.
**Impact on plan:** the version-pinning test updates follow directly from the operator's v3 decision. No scope creep.

## Issues Encountered

- `test_typesafe_http_status_gate` failed once in a full `cargo test` run. It passed when run alone and in both later full runs (`cargo test` and nextest). It is unrelated to this plan, so it is logged in deferred-items.md and was not investigated further.

## Open Questions for the Operator

- Projects initialized before this phase can still publish files their earlier init kept (see the limitation above). You did not ask for a follow-up todo, and none was created. Do you want one, for example a re-init option that marks already-recorded kept files as overrides?

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Ready for 04-10. A project's `.ude/state.json` is written as version 3 on its next save, and older ude builds then refuse it until they are upgraded (T-04-27, accepted).

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-12*

## Self-Check: PASSED

- Commits found in HEAD ancestry: 547d16e, fb0980c, daea8fb, 11946f7
- Files present: src/sync/state.rs, src/sync/mod.rs, src/main.rs, src/init.rs, tests/e2e_lifecycle.rs, docs/SPECIFICATION.md
- Acceptance greps pass: project_overrides (state.rs, SPECIFICATION.md), skipped_overrides (mod.rs, main.rs), mark_project_override( (init.rs), fn test_push_skips_init_kept_override, CURRENT_STATE_VERSION: u32 = 3
