---
phase: 04-templates-archetypes-manifest-decoupling
plan: 08
subsystem: init
tags: [rust, init, git, hooks, tdd, re-init]

requires:
  - phase: 04-07
    provides: two-phase init (plan_init / apply_init_plan) the three fixes extend
  - phase: 04-02
    provides: the D-23 type chain with an explicit --type first
provides:
  - "register_init_git_config(project, written_hooks: &[&str]): update-index --chmod=+x only for hooks written in this run (D-12 WR-03)"
  - "InitPlan::type_change (TypeChange { from, to, files }) and the init line 'Project type changed from <old> to <new>; these files change: <list>; run `ude sync pull` to apply.' with exit 1 (D-12 WR-02)"
  - "InitPlan::restore_exec: mode-only exec-bit restore for managed hooks init does not write (D-12 IN-01)"
  - "InitInputs::explicit_type"
affects: [04-09, 04-10, init, sync]

actuals:
  tokens: 4900
  tasks: 3
  commits: 6
plan_head_before: 04a1d5e55d662f85e1ba1965331f671e1433d383
plan_head_after: b82a8f4d96919a45e83357622f4d305ed377d88a

tech-stack:
  added: []
  patterns:
    - "Hook index registration is driven by the plan's own write actions (InitPlan::written_hooks), never by what exists on disk"
    - "A type change is detected by rendering each recorded file with a cloned context whose project_type is the recorded one"

key-files:
  created: []
  modified:
    - src/init.rs
    - src/main.rs
    - tests/e2e_lifecycle.rs

key-decisions:
  - "Hooks are registered in the git index only when this run wrote them; a recorded, kept or skipped hook is never passed to update-index (WR-03)."
  - "A type change exits 1 only when at least one recorded file renders differently; the hint line uses D-12's wording 'run `ude sync pull` to apply'."
  - "The exec-bit restore applies to every managed hook init does not write (recorded, committed-kept or kept-unmanaged) that is a regular file without the owner execute bit; mode from file_mode_for, no content write, no git call."

patterns-established:
  - "Mode-only repairs live in InitPlan as a path list and run after the staged commit, re-checking that each path is still a regular file"

requirements-completed: [TMPL-02]

coverage:
  - id: D1
    description: "Re-init never stages an uncommitted edit to a recorded hook; the first init still registers the hooks it wrote as 100755"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_reinit_does_not_stage_hook_edit"
        status: pass
    human_judgment: false
  - id: D2
    description: "An explicit --type that changes the recorded type records the new type, leaves recorded files alone, lists the files whose render changes with the pull hint and exits 1; a following sync pull applies the new type; the same type exits 0 with no hint"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_reinit_type_change_exits_1"
        status: pass
      - kind: unit
        ref: "src/init.rs#init::tests::test_type_change_lists_only_changed_renders"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_reinit_without_type_keeps_recorded_type"
        status: pass
    human_judgment: false
  - id: D3
    description: "Re-init restores a managed hook's lost executable bit (0644 to 0755) with its bytes and the git index unchanged; a 0600 mise.toml keeps its mode"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_reinit_restores_hook_exec_bit"
        status: pass
    human_judgment: false

duration: 17min
completed: 2026-12-12
status: complete
---

# Phase 4 Plan 08: Re-init side effects (WR-03, WR-02, IN-01) Summary

**Re-init now registers in the git index only the hooks it wrote in this run, reports an explicit `--type` change by naming the recorded files whose render changes and exiting 1 with "run `ude sync pull` to apply", and restores the execute bit of a managed hook that lost it without touching its content or the index.**

## Performance

- **Duration:** about 17 min
- **Started:** 2026-12-12T12:21Z
- **Completed:** 2026-12-12T12:38Z
- **Tasks:** 3 (Task 1 tracer, Tasks 2 and 3)
- **Files modified:** 3

## Accomplishments

- **WR-03.** `register_init_git_config` takes `written_hooks: &[&str]` and runs `git update-index --add --chmod=+x` only for those hooks. The `include.path` and `core.hooksPath` steps are unchanged. `apply_init_plan` passes `InitPlan::written_hooks()`: the hooks whose action is `Write` or `BackupThenWrite`.
- **WR-02.** `InitInputs` has a new `explicit_type` field, which the Init arm sets from `--type`. When it is given and the rendered type differs from `prior_state.project_type`, `plan_init` renders each recorded managed file twice through `kept_ancestor` (which calls `render_str_checked`): once with a clone of the context set to the recorded type, once with the new context. It stores the files whose renders differ in `InitPlan::type_change`. The recorded type is updated as before, and recorded files are still not written (D-07). After a successful apply with a non-empty list, init prints `  ! Project type changed from rust to node; these files change: mise.toml; run `ude sync pull` to apply.` and exits `EXIT_DRIFT`.
- **IN-01.** `plan_init` builds `InitPlan::restore_exec` with no write. It lists the managed hooks that the plan does not write and that exist as regular files without the owner execute bit, and checks each one with `refuse_symlink_under`. After the staged commit, `apply_init_plan` re-checks that each path is still a regular file, then sets its mode to `file_mode_for(rel, target)` (0644 becomes 0755). It never writes the file's content and never runs git for it.

## Task Commits

1. **Task 1 (RED): failing test for re-init staging a hook edit** - `72f9c73` (test)
2. **Task 1 (GREEN): register only hooks init wrote in this run** - `e28883c` (fix)
3. **Task 2 (RED): failing tests for re-init type change reporting** - `df9583b` (test)
4. **Task 2 (GREEN): report a re-init type change and exit 1** - `763d007` (fix)
5. **Task 3 (RED): failing test for re-init restoring a hook exec bit** - `15239bf` (test)
6. **Task 3 (GREEN): restore a managed hook's lost executable bit on re-init** - `b82a8f4` (fix)

Commit ledger: `git rev-list --count 04a1d5e..HEAD` = 6 at SUMMARY time. The GREEN commits reference issue #13.

## Files Created/Modified

- `src/init.rs`: `HOOKS_DIR`, `TypeChange`, `InitPlan::{type_change, restore_exec, written_hooks()}`, `InitInputs::explicit_type`, `lacks_owner_exec`, the type-change and exec-restore planning in `plan_init`, the mode restore in `apply_init_plan`, and the unit test `test_type_change_lists_only_changed_renders` with its `fixture_ctx` helper.
- `src/main.rs`: `register_init_git_config(project, written_hooks)`, `explicit_type` passed to `plan_init`, and the type-change line with `EXIT_DRIFT`.
- `tests/e2e_lifecycle.rs`: `test_reinit_does_not_stage_hook_edit`, `test_reinit_type_change_exits_1`, `test_reinit_restores_hook_exec_bit`, and an updated control in `test_reinit_without_type_keeps_recorded_type`.

## Changed test expectations (traced to D-12 WR-02)

| Test | Change | Reason |
|------|--------|--------|
| test_reinit_without_type_keeps_recorded_type | Its final control (`--type rust` after a node init) used `reinit_rust`, which asserts exit 0. It now asserts exit 1, and still asserts that the recorded type becomes `rust` | WR-02: the rust-to-node difference in the recorded `mise.toml` is now reported with exit 1 |

## Decisions Made

See `key-decisions` in the frontmatter.

## Deviations from Plan

### Auto-fixed Issues

None. No bug outside the plan was found.

### Plan-shape adjustments

**1. Hint wording follows D-12.** The plan gives two wordings. The action text has `... these files change: <list>. Run `ude sync pull` to apply.`, while D-12 and the Task 2 behavior require the output to contain "run `ude sync pull` to apply". The line is `... these files change: <list>; run `ude sync pull` to apply.`, which contains both the D-12 phrase and the acceptance phrase "Project type changed from". Committed in 763d007.

**2. Exec-bit restore is a plan field, not an `InitAction`.** Each hook already has one action (`Skip`, `KeepCommitted`, ...), and a second action for the same path would make lookups by path ambiguous. The plan allowed "or a step in `apply_init_plan`". Committed in b82a8f4.

**3. key_link `render_str_checked(`.** `plan_init` reaches `render_str_checked` through `crate::kept_ancestor` in `src/main.rs`, the same render path init already uses. A grep for a literal `render_str_checked(` in `src/init.rs` does not match.

### Process

**4. Issue filed for the fix commits.** The host's commit guard refused `fix(04-08)` commits that name no issue. Operator policy is to track defects in GitHub Issues with an `## Attribution` section. Issue #13 (https://github.com/denniyahhco/universal-dev-env/issues/13) records the three defects. Attribution: introduced by cdfa567 and 956c5e7 (Phase 1 re-init fixes). Missed safeguard: no e2e coverage for these cases, and the review findings were deferred without an issue (why: unknown). The GREEN commits carry `Refs: #13`.

---

**Total deviations:** 0 auto-fixed, 3 plan-shape adjustments, 1 process step.
**Impact on plan:** none on scope. Every truth in `must_haves` is covered by a passing test.

## TDD Gate Compliance

RED evidence is the nextest JUnit report, classified with `gsd-tools check tdd-red-evidence`. The records are in `.gsd/tdd-evidence/04-08/` (git-ignored). Every record returned `RED_EVIDENCE_OK`.

- **Task 1 RED** (`72f9c73`), record `task1-hook-stage-red`. The `100755` control after the first init passed. The test then failed on the planned assertion: `re-init staged: scripts/hooks/pre-push` (init exit 0).
  - Semantic assessment: the target ran and failed on the index-diff assertion, with no build or fixture fault.
  - **GREEN** (`e28883c`): the test passes. Tracer gate (interactive, end-of-phase, automated-only verify): the verify was re-run, along with all 42 `test_init_` / `test_reinit_` tests, and passed before expansion.
- **Task 2 RED** (`df9583b`), with two records:
  - `task2-unit-red` failed on `left: None, right: Some(TypeChange { from: "rust", to: "node", files: ["mise.toml"] })` against the `type_change: None` stub.
  - `task2-e2e-red` passed its same-type control (exit 0, no hint), then failed on `left: Some(0), right: Some(1)` for the node re-init.
  - Semantic assessment: both failed on the planned assertion.
  - **GREEN** (`763d007`): both pass, and so does the updated `test_reinit_without_type_keeps_recorded_type`.
- **Task 3 RED** (`15239bf`), record `task3-exec-bit-red`. Init exited 0, then the test failed on the mode assertion: `left: 420` (0o644), `right: 493` (0o755).
  - Semantic assessment: it failed on the planned assertion.
  - **GREEN** (`b82a8f4`): the test passes.
- Each `test(04-08)` commit comes before its `fix(04-08)` commit. There are no REFACTOR commits.

## Verification

- `cargo nextest run --no-tests=fail --test e2e_lifecycle test_reinit_restores_hook_exec_bit test_reinit_does_not_stage_hook_edit test_reinit_type_change_exits_1 test_init_ test_reinit_`: 44 passed.
- `cargo nextest run --no-tests=fail --bin ude init::`: 4 passed.
- `cargo nextest run --no-fail-fast` after Task 2: 759 passed, 1 skipped.
- Full gate after Task 3, `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test`: exit 0. The bin had 583 passed and 1 ignored; e2e_lifecycle had 177 passed.
- Acceptance greps all PASS: `written_hooks` in src/main.rs and src/init.rs, `Project type changed from`, `fn test_reinit_restores_hook_exec_bit`, `fn test_reinit_does_not_stage_hook_edit`, and `EXIT_DRIFT` in src/main.rs.
- After the e2e runs, TMPDIR was unset (system temp, outside the checkout). `git status` shows only the four pre-existing unrelated planning changes. The `git config --local` key list holds only the expected remote, branch, gitflow and core keys.

## Issues Encountered

- The commit guard needed an issue reference for `fix` commits. Issue #13 resolved this (see deviation 4).
- The bash guard reports ROADMAP plan-list drift for 04-01..04-03. This is pre-existing (also noted in 04-04 and 04-07) and out of scope.

## User Setup Required

None. No external service configuration is required.

## Next Phase Readiness

- D-12 is closed: WR-02, WR-03 and IN-01 each have an e2e test with a control. Issue #13 can be closed once this branch merges.
- The plan is ready for 04-09 (the kept-override state class, D-13), which can add its state marking to `plan_init` / `apply_init_plan` beside these steps.

## Self-Check: PASSED

- Files present: src/init.rs, src/main.rs, tests/e2e_lifecycle.rs
- Commits reachable from HEAD: 72f9c73, e28883c, df9583b, 763d007, 15239bf, b82a8f4

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-12*
