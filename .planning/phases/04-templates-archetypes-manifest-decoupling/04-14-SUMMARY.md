---
phase: 04-templates-archetypes-manifest-decoupling
plan: 14
subsystem: sync
tags: [sync, cli, project-overrides, take-template, backup, tdd, gap-closure]

requires:
  - phase: 04-templates-archetypes-manifest-decoupling
    provides: "project-only marks in .ude/state.json and the push skip (04-09); self-clearing marks, clear_project_override and remove_file dropping the mark (04-13); init::create_backup and utc_backup_stamp (D-08)"
provides:
  - "ude sync resolve <file> --project-only / --publish: mark and unmark a tracked managed file by hand (SyncEngine::set_project_override, sync::OverrideMark)"
  - "ude sync resolve <file> --take-template: replace one tracked file with the current shared render, local bytes saved to <file>.ude-<stamp>.bak first (SyncEngine::take_template, sync::TakenTemplate)"
  - "Shared private helper SyncEngine::upstream_write_bytes used by pull pass 1 and take_template (read, render, keep local line endings)"
  - "main::override_route_lines(file, deleted) -> [String; 2] and the push skip output '<file>: project-only override, not published' with both routes, the shared template first"
  - "Plain resolve of a conflict on a marked file says it stays project-only instead of promising publication"
affects: [04-15, phase-04-verification]

actuals:
  tokens: 14741
  tasks: 3
  commits: 6

plan_head_before: 233d33caea763dcc8d345c6abd1b72f433b42393
plan_head_after: 466590e1a8b611eb374ecb8c1a49c180d89e7e9d

tech-stack:
  added: []
  patterns:
    - "Refuse-before-write for a user-invoked overwrite: every refusal (path, state, conflict, template, symlink, render) runs before the backup, the backup runs before staging, and files commit before state"
    - "Advice for a state the user must leave lists the route a user can take alone first, and labels any route that overwrites shared content"

key-files:
  created: []
  modified:
    - src/cli/mod.rs
    - src/sync/mod.rs
    - src/main.rs
    - tests/e2e_lifecycle.rs

key-decisions:
  - "The three flags extend ude sync resolve and are mutually exclusive (clap conflicts_with); --project-only and --publish stay offline, only --take-template opens the template store, before anything local is touched"
  - "A no-op mark or unmark (AlreadyMarked, NotMarked) writes nothing, so state.json stays byte-identical"
  - "take_template refuses a managed path with no files record (same 'is not tracked' wording as --project-only), so it never silently adopts an untracked file"
  - "When the local file already equals the render, take_template writes no file and no backup but still records the ancestor and clears the mark"
  - "A symlinked parent directory is refused by validate_safe_write_target as an escaping parent ('Cannot resolve <file>: Target parent directory escapes project root'), not with the word symlink; the row asserts the 'Cannot resolve <file>' prefix"
  - "No config key, manifest field or state field was added; marks stay in ProjectState.project_overrides"

patterns-established:
  - "override_route_lines is the single source of the two routes; 04-15 reuses it for status and pull"

requirements-completed: [TMPL-02]

coverage:
  - id: D1
    description: "Mark and unmark by hand: --project-only marks .gitconfig, push exits 1 with the not-published line and leaves the template alone; --publish unmarks, push exits 0 and publishes the edit"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_resolve_marks_and_unmarks_project_only"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_push_skips_init_kept_override"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_keeps_uncommitted_gitignore_when_template_is_absent"
        status: pass
    human_judgment: false
  - id: D2
    description: "Mark flags: mutually exclusive, refused with exit 2 for unsafe, unmanaged and untracked paths and a project with no state.json (none created), idempotent with byte-identical state.json, an unedited mark cleared by pull or re-init, an open conflict left open and reported"
    requirement: TMPL-02
    verification:
      - kind: unit
        ref: "src/sync/mod.rs#test_resolve_set_project_override_rows"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_resolve_project_only_edge_rows"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_resolve_keeps_conflict_with_mark_flags"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_sync_resolve_end_to_end"
        status: pass
    human_judgment: false
  - id: D3
    description: "Stale clone acting alone: push lists the take-template route first and labels --publish 'over it'; --take-template replaces the stale script (old bytes in exactly one .bak), clears the mark, status reads In Sync, and the next edit publishes on top of the newer template; source templates untouched"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_stale_clone_takes_template_alone"
        status: pass
    human_judgment: false
  - id: D4
    description: "--take-template rows: (a) no state, (b) open conflict, (e) with --publish, (f) unmanaged, (h) symlinked file, (i) symlinked parent, (j) ../x, (k) unreachable store, (l) no files record all exit 2 with the project tree byte-identical and no .bak; (c) already matching, (d) restored after deletion, (g) edited regular file with a .bak; CRLF render and render failure in the engine"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_take_template_rows"
        status: pass
      - kind: unit
        ref: "src/sync/mod.rs#test_resolve_take_template_rows"
        status: pass
      - kind: unit
        ref: "cargo nextest run --bin ude test_pull_ (every pull unit test unchanged after the helper extraction)"
        status: pass
    human_judgment: false
  - id: D5
    description: "Full gate green"
    verification:
      - kind: other
        ref: "cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test (596 unit passed, 1 ignored; 190 e2e passed)"
        status: pass
    human_judgment: false
  - id: D6
    description: "Wording of the new CLI messages and push route lines reads clearly to a user deciding between taking the template and publishing"
    verification: []
    human_judgment: true
    rationale: "Tests pin the exact strings and their order; whether the wording is clear to a user is a judgment call, and 04-15 Task 3 documents it in the specification"

duration: 15min
completed: 2026-12-12
status: complete
---

# Phase 4 Plan 14: Hand Marks and Take-Template Summary

**`ude sync resolve <file>` gains three mutually exclusive flags (D-27). `--project-only` and `--publish` mark and unmark a tracked file by hand. `--take-template` replaces one file with the current shared render, saving differing local bytes to `<file>.ude-<stamp>.bak` first (D-08). Push now lists both ways out of a skipped override, the shared template first, so a stale clone working alone is never steered into publishing stale bytes.**

## Performance

- **Duration:** about 15 min
- **Started:** 2026-12-12T17:01:35.971Z
- **Completed:** 2026-12-12T17:16:46Z
- **Tasks:** 3 (all TDD; Task 1 is the tracer)
- **Files modified:** 4

## Accomplishments

- `SyncEngine::set_project_override(local_root, rel, project_only) -> Result<OverrideMark, String>` and `enum OverrideMark { Marked { unchanged_locally }, AlreadyMarked, Unmarked, NotMarked }`. The method checks `managed_resolve_target`, then `require_state_file` (a new private helper: `symlink_metadata` on `.ude/state.json`), then the files record. It writes the state only for `Marked` and `Unmarked`, and never reads or changes a conflict record.
- `SyncEngine::take_template(local_root, upstream_root, rel, ctx, backup_stamp) -> Result<TakenTemplate, String>` and `struct TakenTemplate { backup, restored, already_matched, was_override }`. The refusal order is: path, state.json, files record, open conflict, template present, `read_resolve_local` (refuses a symlinked file or parent), render. Then `init::create_backup` runs, then staging, then the files commit, then the state commit.
- The Upstream Modified read, render and line-ending block in pull pass 1 moved into `SyncEngine::upstream_write_bytes`. Both pull and take_template call it. Every `test_pull_` unit test passes unchanged.
- In the Resolve arm, `--take-template` opens the store the way Status does (`open_sync_templates`, `with_deletion_history` for a remote cache, `sync_context`). Mark flags go to `run_sync_mark`, and plain resolve still goes to `run_sync_resolve`. `run_sync_resolve` gives a marked file a different KeptLocal meaning.
- `override_route_lines(file, deleted)` is printed under each push skip line, on stderr, indented four more spaces than the skip line.
- Issue #14 got an `## Attribution` comment for this plan (introduced by fb0980c, author Dennis Kim with a Claude Opus 5.5 co-author; missed safeguard: no route out of the override state was tested): https://github.com/denniyahhco/universal-dev-env/issues/14#issuecomment-7656092673, posted at 2026-12-12T17:02:52.476Z, before the first fix commit `da8cc74`.

## Final CLI Strings (for 04-15 Task 3)

Flags on `ude sync resolve <FILE>`. They are mutually exclusive, and clap prints `cannot be used with` and exits 2 when two are given:
- `--project-only`: "Keep this file out of the shared template store: push never publishes it"
- `--publish`: "Make a project-only file publishable again"
- `--take-template`: "Replace this file with the current shared template; differing local bytes are saved to a .bak first"
- Variant doc: "Resolve a conflicted file with its current local state, mark or unmark it as project-only, or replace it with the shared template"

`--project-only` / `--publish` (stdout; offline):
- `✓ Marked <file> as a project-only override: push never publishes it (ude sync resolve <file> --publish makes your version publishable again)`
- `ℹ <file> has no local change, so the next ude sync pull clears this mark, and so does a re-run of ude init while the file matches the shared template` (only when the local file equals its ancestor)
- `✓ <file> is already a project-only override`
- `✓ <file> is publishable again: the next ude sync push publishes your local version over the shared template`
- `✓ <file> is not a project-only override; nothing to change`
- `! <file> still has an open conflict; run ude sync resolve <file> to resolve it` (after Marked or AlreadyMarked when a conflict is open)

`--take-template` (stdout):
- `✓ Replaced <file> with the shared template; your version is saved as <file>.ude-<YYYYMMDDTHHMMSSZ>.bak`
- `✓ Restored <file> from the shared template` (the file was absent)
- `✓ <file> already matches the shared template` (nothing written but the state)
- `✓ <file> is no longer a project-only override` (when it was marked)

Refusals (stderr, `✗ ` prefix, exit 2; nothing written):
- `Refusing to resolve unsafe path <p>`, `<p> is not a UDE-managed file`
- `No .ude/state.json in <root>; run ude init first`
- `<file> is not tracked; run ude init or ude sync pull first`
- `<file> has an open conflict; resolve it with ude sync resolve <file> first` (take-template only)
- `<file> has no shared template to take` (take-template only)
- `Cannot resolve <file>: Target path is a symlink: ...` / `Cannot resolve <file>: Target parent directory escapes project root: ...`
- `cannot render shared template <template>: <category> at line <n>`
- An unreachable store fails in `open_sync_templates` with its existing message before any local read.

Plain `ude sync resolve <file>` on a marked file: `✓ Resolved <file>: kept locally; it stays a project-only override, so push never publishes it`.

`ude sync push` (stderr), per skipped override:
```
  ! <file>: project-only override, not published
      to take the shared template: ude sync resolve <file> --take-template
      to publish your version over it: ude sync resolve <file> --publish
```
When the file is absent locally, the two routes read `to restore it from the shared template: ude sync resolve <file> --take-template` and `to delete the shared template as well: ude sync resolve <file> --publish`.

## Task Commits

1. **Task 1 (RED): mark/unmark round trip** - `2ae8be6` (test)
2. **Task 1 (GREEN): mark and unmark project-only files** - `da8cc74` (fix, Refs: #14)
3. **Task 2 (RED): refusals, idempotence, open conflicts** - `2fbd685` (test)
4. **Task 2 (GREEN): keep conflicts open and say so** - `38814eb` (fix, Refs: #14)
5. **Task 3 (RED): take-template rows and stale clone alone** - `b52d3a6` (test)
6. **Task 3 (GREEN): take the shared template for one file** - `466590e` (fix, Refs: #14)

No REFACTOR commits were needed.

## TDD Evidence

RED evidence comes from the nextest JUnit report (`target/nextest/default/junit.xml`) and was checked with `gsd-tools check tdd-red-evidence`. The records are in `.gsd/tdd-evidence/04-14/`, which is git-ignored (`git check-ignore` exit 0). Every record returned `RED_EVIDENCE_OK`.

- **Task 1 RED** (`2ae8be6`), record `task1-e2e-red`: `test_resolve_marks_and_unmarks_project_only` passed its precondition (a fresh init marks nothing). It then failed on the planned exit-0 assertion for `--project-only` (tests/e2e_lifecycle.rs:9230), because clap rejects the unexpected argument.
- **Task 2 RED** (`2fbd685`), record `task2-e2e-red`: `test_resolve_keeps_conflict_with_mark_flags` built its conflict fixture (pull exit 1, sidecar written) and saw exit 0 from the mark. It then failed on the planned open-conflict-line assertion (tests/e2e_lifecycle.rs:9367).
  - Pins: `test_resolve_project_only_edge_rows` (rows a-e) and `test_resolve_set_project_override_rows` (rows a-j) passed on first run, because Task 1 already provided them, as the plan allowed. Negative control for the unit pin: with `require_state_file` removed, the unit test failed at row (h) (src/sync/mod.rs:9223). The check was reverted before the commit.
- **Task 3 RED** (`b52d3a6`), three records:
  - `task3-e2e-red`: `test_stale_clone_takes_template_alone` passed every precondition: B's init marked exactly the script, B's store holds the newer template, and the control push exited 1 with the skip line. It then failed on the route-order assertion (tests/e2e_lifecycle.rs:8989), because push printed no route lines.
  - `task3-rows-red`: `test_take_template_rows` row (a) failed on the stderr assertion (tests/e2e_lifecycle.rs:9086): clap rejects `--take-template`. Rows (b)-(l) were not reached before GREEN.
  - `task3-unit-red`: `test_resolve_take_template_rows` compiled against an inert stub (see Deviations) and failed on its first planned assertion, that row (a) succeeds (src/sync/mod.rs:9305). Row (b) was not reached before GREEN.
  - Negative control for the backup prohibition: with `create_backup` disabled, all three Task 3 tests failed (tests/e2e_lifecycle.rs:9019 and :9199, src/sync/mod.rs:9389). The change was reverted before the commit.
- **Tracer gate:** the auto chain is active (`workflow._auto_chain_active` true). Task 1's verify ran 3/3 passed at `da8cc74` before Task 2 started.
- **GREEN:** Task 2 verify passed 4/4 e2e and 7/7 `test_resolve` unit tests. Task 3 verify passed 4/4 e2e and 23/23 `test_resolve` plus `test_pull_` unit tests.

## Files Created/Modified

- `src/cli/mod.rs`: the `project_only`, `publish` and `take_template` fields on `SyncAction::Resolve`, with updated docs.
- `src/sync/mod.rs`: `OverrideMark`, `TakenTemplate`, `set_project_override`, `take_template`, `upstream_write_bytes` (extracted from pull), `require_state_file`, the reworded push skip comment, and the unit tests `test_resolve_set_project_override_rows` and `test_resolve_take_template_rows` (plus the `snapshot_dir` test helper).
- `src/main.rs`: the Resolve arm dispatch, `run_sync_mark`, `run_sync_take_template`, `override_route_lines`, the marked-file KeptLocal meaning, and the push skip line with routes.
- `tests/e2e_lifecycle.rs`: `gitconfig_conflict_project` helper, `test_resolve_marks_and_unmarks_project_only`, `test_resolve_project_only_edge_rows`, `test_resolve_keeps_conflict_with_mark_flags`, `test_stale_clone_takes_template_alone` and `test_take_template_rows`. `KEPT_OVERRIDE_LINE` is now `.gitignore: project-only override, not published`.

## Decisions Made

See key-decisions in the frontmatter. One more: the marked-file resolve meaning loads the state again after `resolve_conflict`. It falls back to the old publication text only when the state cannot be read. This keeps `ResolveOutcome` unchanged.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] The Task 3 RED commit declares `TakenTemplate` and an always-refusing `take_template`**
- **Found during:** Task 3 RED
- **Issue:** The unit test calls `SyncEngine::take_template` and reads `TakenTemplate`. Without them the RED run is a build failure, which the classifier refuses (`build_failure`).
- **Fix:** `b52d3a6` adds the struct with its doc comments and a stub that returns `Err("take_template is not implemented")`. This follows the 04-13 precedent of an inert field in a RED commit. `466590e` replaces the stub.
- **Files modified:** src/sync/mod.rs
- **Verification:** `task3-unit-red` returned `RED_EVIDENCE_OK` on an assertion failure.
- **Committed in:** `b52d3a6`

**2. [Rule 1 - Bug, test-side] Row (i) needle in test_take_template_rows**
- **Found during:** Task 3 GREEN
- **Issue:** The RED-commit row (i) expected the word `symlink` in stderr. The real refusal for a symlinked parent comes from `validate_safe_write_target` and reads `Cannot resolve scripts/check-in-container.sh: Target parent directory escapes project root: ./scripts`. That is the correct refusal (exit 2, nothing written), but in different words.
- **Fix:** The row now asserts the `Cannot resolve scripts/check-in-container.sh` prefix. Its exit-2, unchanged-tree, no-`.bak` and outside-unchanged assertions are unchanged.
- **Files modified:** tests/e2e_lifecycle.rs
- **Committed in:** `466590e`

**Total deviations:** 2 auto-fixed (1 Rule 3, 1 Rule 1 test-side). **Impact:** none on behaviour. No refusal row lost a nothing-written assertion.

## Issues Encountered

- The bash-command-guard hook kept reporting GSD index drift: ROADMAP.md does not list 04-01..04-03-PLAN.md. This predates this plan and was left alone, as in 04-11 to 04-13.
- The project commit hook ran gitleaks on every commit and found no leaks.

## Repository Hygiene

- `git status --porcelain --ignored -- templates` is empty after the full gate. Every new e2e fixture has its own template store (`project_with_local_templates`), and the stale-clone test snapshots `CARGO_MANIFEST_DIR/templates` before and after.
- The `git config --local --list` hash (`0a22ab1a...`) was the same before and after the full gate.
- `git status --short` shows only the four pre-existing unrelated paths.
- `graphify update .` reported the code graph current.

## Known Stubs

None. The RED-commit `take_template` stub was replaced in `466590e`.

## User Setup Required

None. No external service configuration is required.

## Next Phase Readiness

Ready for 04-15. Task 3 of that plan documents the flags and the strings above in the specification, and it can reuse `override_route_lines` for status and pull. Issue #14 stays open for the remaining follow-ups.

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-12*

## Self-Check: PASSED

- Files: src/cli/mod.rs, src/sync/mod.rs, src/main.rs, tests/e2e_lifecycle.rs FOUND. All seven new test functions are present.
- Commits: 2ae8be6, da8cc74, 2fbd685, 38814eb, b52d3a6, 466590e FOUND (ancestors of HEAD)
