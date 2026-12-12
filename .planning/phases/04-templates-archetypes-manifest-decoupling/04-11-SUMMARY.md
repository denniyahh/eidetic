---
phase: 04-templates-archetypes-manifest-decoupling
plan: 11
subsystem: cli-init
tags: [rust, init, sync, project-overrides, fresh-clone, tdd, gap-closure]

requires:
  - phase: 04-templates-archetypes-manifest-decoupling
    provides: "project_overrides markers and the push override gate (04-09); InitInputs.template_root (04-07, 04-10)"
provides:
  - "init::kept_differs(kept, template) -> bool: true when there is no template or the CRLF-insensitive fingerprints differ"
  - "plan_init marks a kept file (KeepCommitted or KeepGitignore) as a project-only override only when kept_differs holds"
  - "An unreadable committed managed file stops init in the pre-flight whether or not it has a template"
  - "e2e coverage for clone -> init -> edit -> push, with the original checkout as control and a source templates/ snapshot"
affects: [sync, init, phase-04-verification, 04-13, 04-14, 04-15]

actuals:
  tokens: 4060
  tasks: 2
  commits: 4

plan_head_before: 7b3a7d84c690c95a7625e85b7644cf66dae0c7c7
plan_head_after: bb216fa69c13e1f403b06f652d4895462e4a3321

tech-stack:
  added: []
  patterns:
    - "Collect override paths while planning and mark exactly those, instead of matching on action kinds afterwards"
    - "Every clone e2e gets its own template store and snapshots CARGO_MANIFEST_DIR/templates before and after"

key-files:
  created: []
  modified:
    - src/init.rs
    - tests/e2e_lifecycle.rs

key-decisions:
  - "kept_differs compares with SyncEngine::fingerprint, the CRLF-insensitive hash scan uses, so a CRLF-only difference (which status reads as In Sync) is not an override"
  - "KeepCommitted now reads the committed file for both template cases; an unreadable one stops init in the pre-flight (exit 2, D-10) instead of only when there is no template"
  - "KeepGitignore compares what init leaves on disk (the appended bytes when the Graphify block is added, else the existing file); a template-absent .gitignore stays marked"

patterns-established:
  - "A kept file is an override only when it differs from the render or has no template (D-25)"

requirements-completed: [TMPL-02]

coverage:
  - id: D1
    description: "A fresh clone's first init marks no committed file equal to the render, and an ordinary edit in the clone publishes; the original checkout publishes too (control); CARGO_MANIFEST_DIR/templates is unchanged"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_clone_init_edit_push_publishes"
        status: pass
    human_judgment: false
  - id: D2
    description: "A committed file that differs from the render is still an override in a clone; push skips it with exit 1 and publishes an ordinary edit in the same push"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_fresh_clone_marks_only_differing_committed_files"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_push_skips_init_kept_override"
        status: pass
    human_judgment: false
  - id: D3
    description: "kept_differs rows: identical and CRLF-only are not overrides; a changed line, no template and empty kept bytes are"
    requirement: TMPL-02
    verification:
      - kind: unit
        ref: "src/init.rs#test_kept_differs_rows"
        status: pass
    human_judgment: false
  - id: D4
    description: "A kept .gitignore is marked only when it differs from the render (rows a-d), and a template-absent one is still marked and never published"
    requirement: TMPL-02
    verification:
      - kind: unit
        ref: "src/init.rs#test_plan_init_marks_only_differing_gitignore"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_keeps_uncommitted_gitignore_when_template_is_absent"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_pull_merges_into_kept_override"
        status: pass
    human_judgment: false
  - id: D5
    description: "Full gate green"
    verification:
      - kind: other
        ref: "cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test (587 unit passed, 1 ignored; 183 e2e passed)"
        status: pass
    human_judgment: false

duration: 8min
completed: 2026-12-12
status: complete
---

# Phase 4 Plan 11: Init Marks Only Differing Kept Files Summary

**`ude init` now marks a kept file as a project-only override only when its bytes differ from the render (CRLF-insensitive) or it has no template. A fresh clone's first init no longer marks all 11 committed managed files, so push from a clone publishes again. Closes CR-01 (D-25, D-31), tracked on issue #14.**

## Performance

- **Duration:** about 8 min
- **Started:** 2026-12-12T16:19:23.305Z
- **Completed:** 2026-12-12T16:27:16.704Z
- **Tasks:** 2 (both TDD; Task 1 is the tracer)
- **Files modified:** 2

## Accomplishments

- Added `kept_differs(kept, template)` in `src/init.rs`. It returns true when there is no template or when `SyncEngine::fingerprint` differs, so "differs" matches what status reads as Locally Modified versus In Sync.
- `plan_init` collects override paths while it plans and marks exactly those. The old loop marked every `KeepCommitted` and `KeepGitignore` action. KeepCommitted reads the committed file in both template cases. KeepGitignore compares the bytes init leaves on disk, which include the Graphify block when init appends it.
- New e2e `test_clone_init_edit_push_publishes`: clone, init, edit, push. The clone has its own template store, the original checkout is the control, and the test asserts that `CARGO_MANIFEST_DIR/templates` is byte-identical before and after (T-04-34, issue #16).
- New e2e `test_fresh_clone_marks_only_differing_committed_files`: in a clone, a committed team edit to `.gitconfig` is the only override. Push skips it with exit 1, leaves `gitconfig.repo` unchanged and still publishes an ordinary edit (T-04-33).
- Issue #14 comment with `## Attribution` (fb0980c, 11946f7, author and co-author, missed safeguard): https://github.com/denniyahhco/universal-dev-env/issues/14#issuecomment-7655447248

## Task Commits

1. **Task 1 (RED): clone init-edit-push e2e** - `b43c07a` (test)
2. **Task 1 (GREEN): mark only committed files that differ** - `338947e` (fix, Refs: #14)
3. **Task 2 (RED): kept_differs rows, .gitignore rows, clone positive control** - `0eab1a7` (test)
4. **Task 2 (GREEN): mark a kept .gitignore only when it differs** - `bb216fa` (fix, Refs: #14)

No REFACTOR commits were needed.

## TDD Evidence

RED evidence comes from the nextest JUnit report (`target/nextest/default/junit.xml`), checked with `gsd-tools check tdd-red-evidence`. The records are in `.gsd/tdd-evidence/04-11/`, which is git-ignored.

- **Task 1 RED** (`b43c07a`), record `task1-e2e-red`: `RED_EVIDENCE_OK`. `test_clone_init_edit_push_publishes` failed on the planned `project_overrides` assertion (tests/e2e_lifecycle.rs:8717). The clone's `state.json` listed all 11 managed files under `project_overrides`, which reproduces CR-01. Semantic check: init exited 0 and the target failed for the intended reason. There was no build, fixture or load fault.
- **Task 2 RED** (`0eab1a7`), record `task2-unit-red`: `RED_EVIDENCE_OK`. `init::tests::test_plan_init_marks_only_differing_gitignore` failed on row a (src/init.rs:1032). The action assertion `KeepGitignore { append: None }` passed first, then the check that a `.gitignore` equal to the render is not marked failed. The first classifier run on the same report returned `INVALID_RED (no_target_test_failure)` because the record named the bare test name. The run was repeated with the qualified name as the report emits it, and that record returned `RED_EVIDENCE_OK`.
- **Pin tests with no RED:** `test_kept_differs_rows` and `test_fresh_clone_marks_only_differing_committed_files` passed on their first run, because they pin behaviour Task 1 delivered (the plan said this could happen). Row d of the gitignore test also passes before GREEN, because the old code marked every kept `.gitignore`.
- **Tracer gate:** auto chain is active. After `338947e`, Task 1's verify command was re-run and passed (3/3) before Task 2 started.
- **GREEN:** after `bb216fa`, Task 2's verify command passes: 3/3 unit and 5/5 e2e tests.

## Files Created/Modified

- `src/init.rs`: adds `kept_differs` and changes the marking rule in `plan_init` (KeepCommitted and KeepGitignore branches, the doc comment, the marking loop); adds `test_kept_differs_rows` and `test_plan_init_marks_only_differing_gitignore`.
- `tests/e2e_lifecycle.rs`: adds `test_clone_init_edit_push_publishes` and `test_fresh_clone_marks_only_differing_committed_files`.

## Decisions Made

- The comparison uses the fingerprint rather than raw bytes. Raw bytes would mark a CRLF checkout (for example with `core.autocrlf`) as an override even though status reads it as In Sync.
- When `append` is `Some`, KeepGitignore compares the appended bytes, because those are what init writes. So an existing `.gitignore` that lacks only the Graphify block, and becomes the render once the block is appended, is not an override.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Evidence record] The unit RED record needed the qualified test name**
- **Found during:** Task 2 RED
- **Issue:** The classifier matches the name the JUnit report emits (`init::tests::test_plan_init_marks_only_differing_gitignore`). The bare name returned `INVALID_RED (no_target_test_failure)` on a real failure.
- **Fix:** Re-ran the same command and wrote a new record with the qualified `targetTest`. It returned `RED_EVIDENCE_OK`.
- **Files modified:** none (the evidence file is git-ignored)

**Total deviations:** 1 (evidence-record process). **Impact:** none on the code; the plan was otherwise executed as written.

## Issues Encountered

- A bash-command-guard hook reports GSD index drift: ROADMAP.md does not list 04-01..04-03-PLAN.md. This predates the plan and is out of scope. The `roadmap.update-plan-progress` verb below is the GSD path.

## Verification

- Plan verification command: 3/3 unit and 5/5 e2e passed.
- Full gate: `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` exit 0. `cargo test` passed 587 unit tests (1 ignored) and 183 e2e tests.
- `git status --porcelain -- templates` prints nothing after the e2e runs, and the `git config --local --list` hash did not change across the full gate.
- `graphify update .` ran and reported the code graph current.

## Known Stubs

None.

## User Setup Required

None. No external service configuration is required.

## Next Phase Readiness

- Ready for 04-12. WR-01 (markers are never cleared), WR-02 (status hint) and WR-03 (TypeSafe gate) remain for 04-13..04-15.
- Markers that an earlier binary wrote stay in existing `state.json` files until WR-01 adds a way to clear them.

## Self-Check: PASSED

- FOUND: src/init.rs (fn kept_differs, fn test_kept_differs_rows, fn test_plan_init_marks_only_differing_gitignore)
- FOUND: tests/e2e_lifecycle.rs (fn test_clone_init_edit_push_publishes, fn test_fresh_clone_marks_only_differing_committed_files)
- FOUND commits: b43c07a, 338947e, 0eab1a7, bb216fa (ancestors of HEAD; evaluation-scope resolved 4 plan commits)
- Both fix commits carry `Refs: #14`

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-12*
