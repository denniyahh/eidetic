---
phase: 04-templates-archetypes-manifest-decoupling
plan: 02
subsystem: templates
tags: [rust, minijinja, template-context, vars, sync, push, d-06, d-23]

requires:
  - phase: 04-templates-archetypes-manifest-decoupling
    provides: "04-01 load_effective_config, UdeManifest.vars, Option<ProjectKind> project type"
provides:
  - template::ContextRoots with from_host()
  - TemplateContext::build, the single context builder for init, status, pull, push and TypeSafe
  - TemplateContext.vars (always-serialized BTreeMap, replaces the flattened extra map)
  - template::resolve_project_type (D-23 chain), recorded_project_type, project_name_for
  - main::sync_context shared by every sync action
  - SyncEngine::push_updates(local_root, upstream_root, ctx, agent_rules, persist)
  - typesafe_push_approval(.., ctx, force)
affects: [04-03, 04-05, 04-06, 04-10]

actuals:
  tokens: 13432
  tasks: 3
  commits: 6
plan_head_before: 8145c9bc69f0bcf63dee80efc95becc1361ec76c
plan_head_after: 766e2fabd34d0e73ffb3c1696eefa091a95f42e9

tech-stack:
  added: []
  patterns:
    - "One context builder: every command calls TemplateContext::build with explicit roots, project name, type and vars; nothing builds a host-derived context behind the caller"
    - "User values live only under vars.<name>; built-ins cannot be shadowed"

key-files:
  created: []
  modified:
    - src/template/mod.rs
    - src/main.rs
    - src/sync/mod.rs
    - src/sanitizer/mod.rs
    - tests/e2e_lifecycle.rs

key-decisions:
  - "cli generic falls through to the recorded type and then the manifest, like the old detect_for_project generic path; generic only changes the last fallback from rust to generic"
  - "The manifest-type notice fires only when --type is absent, a type is recorded and it differs from the manifest type"
  - "typesafe_push_approval took the ctx parameter in Task 2 (not Task 3) so main.rs had no detect_for_project caller left at the Task 2 acceptance check"
  - "detect_for_project became #[cfg(test)] in Task 3, because push_updates still called it in production until then"

patterns-established:
  - "push_ctx(local, home, xdg_config) is the push test context; record_rendered_gitconfig renders with the same context push_dirs passes"

requirements-completed: [TMPL-01, TMPL-04]

coverage:
  - id: D1
    description: "A [vars] value renders as vars.<name> the same way in init and status; changing it shows as Upstream Updated"
    requirement: TMPL-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_template_vars_render_same_for_init_and_status"
        status: pass
    human_judgment: false
  - id: D2
    description: "vars keys cannot shadow built-ins; the project layer beats the global layer; empty vars serialize as {} and guards evaluate; serialization ignores insertion order"
    requirement: TMPL-01
    verification:
      - kind: unit
        ref: "src/template/mod.rs#template::tests::test_template_vars_namespace_isolated"
        status: pass
      - kind: unit
        ref: "src/template/mod.rs#template::tests::test_context_always_serializes_vars"
        status: pass
    human_judgment: false
  - id: D3
    description: "D-23 project type chain, tolerant recorded-type read, canonical project name"
    requirement: TMPL-04
    verification:
      - kind: unit
        ref: "src/template/mod.rs#template::tests::test_resolve_project_type_rows"
        status: pass
      - kind: unit
        ref: "src/template/mod.rs#template::tests::test_recorded_project_type_reads_state_tolerantly"
        status: pass
      - kind: unit
        ref: "src/template/mod.rs#template::tests::test_project_name_for_rows"
        status: pass
    human_judgment: false
  - id: D4
    description: "init prints a notice and keeps the recorded type when .ude.toml's matrix.project.type differs"
    requirement: TMPL-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_manifest_type_notice"
        status: pass
    human_judgment: false
  - id: D5
    description: "push scans, parameterizes and render-checks with the caller's context; a home other than the host's is not drift"
    verification:
      - kind: unit
        ref: "src/sync/mod.rs#sync::tests::test_push_scan_uses_argument_home"
        status: pass
    human_judgment: false
  - id: D6
    description: "push never publishes a vars value into the template store"
    requirement: TMPL-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_push_never_publishes_vars_values"
        status: pass
    human_judgment: false

duration: 19min
completed: 2026-12-11
status: complete
---

# Phase 4 Plan 02: One Template Context Builder Summary

**`TemplateContext::build` is now the only way init, status, pull, push and the TypeSafe approval get a render context. It is fed the effective config's `[vars]` (as `vars.<name>`), the canonical project directory name and the D-23 type chain. Push no longer builds its own host-home scan context.**

## Performance

- **Duration:** 19 min
- **Started:** 2026-12-12T02:43:55Z
- **Completed:** 2026-12-12T03:02:45Z
- **Tasks:** 3 (tracer + 2), each RED then GREEN
- **Files modified:** 5

## Accomplishments
- `TemplateContext.vars: BTreeMap<String, String>` replaces the flattened `extra` map. It always serializes, even when empty, so `vars.x is defined` evaluates.
- `ContextRoots { home, xdg_config, xdg_data }` with `from_host()`, and `TemplateContext::build(project_dir, &roots, name, type, vars)`, which normalizes home and XDG config and reads the git identity.
- `resolve_project_type` (--type, recorded, manifest, Cargo.toml/package.json, rust; `generic` asks for detection with a `generic` fallback), `recorded_project_type` and `project_name_for`.
- Init uses the chain and prints `ℹ .ude.toml sets matrix.project.type = <m>; keeping the recorded type <r> (pass --type to change it)`.
- `main::sync_context` builds the context for status, pull, push and TypeSafe.
- `push_updates` takes `&TemplateContext`. `dummy_ctx` and the clone-and-patch `render_ctx` are gone, and gate 3 uses `ctx.user_home` / `ctx.xdg_config`. This folds the todo `2026-10-25-push-scan-uses-host-home-not-user-home-argument`, now moved to completed with `todo complete`.
- `TemplateContext::detect` was deleted. `detect_for_project` is `#[cfg(test)]` and wraps `build`.

## Behaviour changes
- Sync's project name is now the canonical directory name. It used to be the literal `project`.
- Sync's last-resort project type is now `rust`, matching init. It used to be `generic`.
- The TypeSafe approval now gets the normalized roots from the context. It used to get the raw BaseDirs strings.

## Task Commits

1. **Task 1 (tracer): vars render the same through init and status**: RED `8105647` (test), GREEN `425f6b3` (feat)
2. **Task 2: one project name and the D-23 type chain**: RED `065a647` (test), GREEN `ab94f7f` (feat)
3. **Task 3: push_updates and TypeSafe take the caller's context**: RED `745692d` (test), GREEN `766e2fa` (feat)

**Plan metadata:** committed with this SUMMARY (docs)

## Files Created/Modified
- `src/template/mod.rs`: ContextRoots, build, vars, resolve_project_type, recorded_project_type, project_name_for, 5 unit tests
- `src/main.rs`: Init type chain, notice, project name, build. sync_context. Status, pull, push and TypeSafe moved to it. Unused Sync-arm `xdg_config` removed
- `src/sync/mod.rs`: push_updates signature, push_ctx helper, 22 test call sites moved, test_push_scan_uses_argument_home
- `src/sanitizer/mod.rs`: vars literal, doc references to the new builder
- `tests/e2e_lifecycle.rs`: 3 e2e tests, plus one updated assertion (see deviations)

## Decisions Made
See key-decisions in the frontmatter.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug, plan defect] test_push_never_publishes_vars_values could not pass at the Task 1 tracer gate**
- **Found during:** Task 1 (GREEN)
- **Issue:** Before Task 3, push's scan built its own host context with no `vars`. Rendering `{{ vars.team }}` failed in the scan, so the file read as a conflict ("unresolved conflict, skipped") rather than reaching gate 2's "contains template logic". The plan listed this row in Task 1's verify, but it depends on push using the caller's context (Task 3).
- **Fix:** Task 1 GREEN was committed with the two init/status rows passing and this row still failing for that known reason. The tracer slice (init and status vars) was verified. The row passed once Task 3 landed (`766e2fa`) and stays green in the full suite.
- **Pre-GREEN record (as the plan asks):** at RED (`8105647`) init itself exited 2 with "undefined value". After Task 1 and Task 2 it failed on the conflict skip. After Task 3 it passes. The no-vars control project published the edit (exit 0) once init could run.
- **Commit:** 766e2fa

**2. [Rule 1 - Test encoded old behaviour] test_dangling_state_symlink_fails_loudly**
- **Found during:** Task 2 (GREEN)
- **Issue:** Its first step (state.json removed) expected `mise.toml: Conflicted`. That conflict only happened because sync fell back to type `generic` while init had rendered `rust`. The plan changes this fallback on purpose.
- **Fix:** The step now asserts exit 0 and `mise.toml: In Sync`: the comparison still runs without a state file. The dangling-symlink assertion, which is the test's purpose, is unchanged.
- **Files modified:** tests/e2e_lifecycle.rs
- **Commit:** ab94f7f

**3. [Rule 3 - Blocking] record_rendered_gitconfig rendered with the host context**
- **Found during:** Task 3 (GREEN)
- **Issue:** test_push_publishes_over_placeholder_only_static_template recorded an ancestor rendered with the host home, then pushed with `/home/alice`. Once push scans with its argument context, that reads as a conflict.
- **Fix:** The helper renders with `push_ctx(local, "/home/alice", "/home/alice/.config")`, the context `push_dirs` passes. The test's meaning is unchanged.
- **Commit:** 766e2fa

**4. [Rule 3 - Ordering] typesafe_push_approval took `ctx` in Task 2, detect_for_project became cfg(test) in Task 3**
- Task 2's acceptance check (no `detect_for_project` in main.rs) required moving TypeSafe's context early. Production `push_updates` still called `detect_for_project` until Task 3.

---

**Total deviations:** 4 (2 Rule 1, 2 Rule 3)
**Impact on plan:** None on scope. All planned artifacts and tests landed.

## TDD Gate Compliance

Each task has a `test(04-02)` RED commit followed by a `feat(04-02)` GREEN commit. RED evidence is the nextest JUnit report, classified `RED_EVIDENCE_OK` by `check tdd-red-evidence` (records under the ignored `.gsd/tdd-evidence/04-02/`):
- Task 1, `test_template_vars_render_same_for_init_and_status`: failed on reinit_rust's exit-code assertion. Init exited 2 with "undefined value" at `{{ vars.team }}` because the context had no `vars`. That is the planned cause, seen one assertion earlier than the plan predicted ("Team: " empty).
- Task 2, `template::tests::test_resolve_project_type_rows` (row "cli beats recorded": left rust, right node) and `test_init_manifest_type_notice` (no notice printed): both failed against compiling stubs. The name and recorded-type rows failed on their first assertions. `test_template_vars_namespace_isolated` and `test_context_always_serializes_vars` already passed at RED: they pin Task 1 behaviour and are regression rows.
- Task 3, `sync::tests::test_push_scan_uses_argument_home`: failed on `skipped_conflicts`, because the host-home scan read the file as a conflict. The RED test called the old signature, and GREEN moved it to `push_ctx` with the same assertions.
- The first Task 2 classifier run returned INVALID_RED (`no_target_test_failure`) because the target was named without its `template::tests::` path. The rerun with the qualified name returned `RED_EVIDENCE_OK`.

## Verification

- `cargo nextest run --no-tests=fail --test e2e_lifecycle test_template_vars_render_same_for_init_and_status test_init_manifest_type_notice test_push_never_publishes_vars_values`: 3 passed.
- `cargo nextest run --no-tests=fail --bin ude test_push_scan_uses_argument_home test_resolve_project_type_rows test_context_always_serializes_vars`: 3 passed.
- `cargo nextest run --bin ude test_push_scan_uses_argument_home push_updates test_push_`: 52 passed.
- Full gate `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test`: exit 0. 568 unit tests passed (1 ignored) and 166 e2e tests passed.
- All acceptance greps for the three tasks passed.
- `git status --short` and `git config --local --list` were unchanged across the e2e runs.

## Known Stubs

None. The RED-commit stubs in `065a647` were replaced in `ab94f7f`.

## Issues Encountered
- ROADMAP.md does not list plans 04-01..04-03 (hook-reported GSD index drift). This plan did not hand-edit it. `roadmap.update-plan-progress` runs at close-out.

## User Setup Required
None.

## Next Phase Readiness
Ready for 04-03 (Strict rendering on top of the always-present `vars`).

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-11*

## Self-Check: PASSED
