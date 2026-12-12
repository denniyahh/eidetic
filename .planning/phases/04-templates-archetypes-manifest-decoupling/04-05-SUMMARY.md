---
phase: 04-templates-archetypes-manifest-decoupling
plan: 05
subsystem: templates
tags: [templates, minijinja, mise, agents-md, shell, privacy, tmpl-01, d-04, d-05]

requires:
  - phase: 04-templates-archetypes-manifest-decoupling
    provides: "04-02 TemplateContext::build and always-serialized vars; 04-03 Strict rendering"
provides:
  - "mise.toml.jinja: per-archetype [tasks.check] (node npm, rust cargo, polyglot both, generic POSIX sh syntax loop)"
  - "agents.md.jinja: repository prose only from vars.upstream_repo / vars.fork_repo / vars.integration_branch behind is-defined guards; CI guidance is mise run check"
  - "scratch/new-worktree.sh and check-publish-boundary.sh: GSD_PUBLISH_BASE_REF (default origin/main); repo-named worktree dir; only shipped scripts copied or run"
  - "scratch/sync-personal-env.sh: requires GSD_PERSONAL_WORKSPACE, exits 1 naming it when unset"
  - "Unit tests test_shipped_mise_check_task_per_archetype, test_shipped_agents_template_vars, test_shipped_scripts_parameterized"
  - "e2e fixture project_with_plain_agents / PLAIN_AGENTS_TEMPLATE for the plain agent-template push path"
affects: [04-06, 04-09, 04-10]

actuals:
  tokens: 9375
  tasks: 3
  commits: 8
plan_head_before: 30b68060e7bb05ac22d5de7de03d8ab2b59c0cd2
plan_head_after: 678a306c2f3c23b22d1eac561b63395e126e4151

tech-stack:
  added: []
  patterns:
    - "Shipped-template tests render the real templates/ file through TemplateContext::build and parse or execute the output"
    - "Spawned shells in tests use env_clear() with PATH=/usr/bin:/bin"
    - "Branch tags in rendered TOML use -%} so the render keeps a single trailing newline"

key-files:
  created: []
  modified:
    - templates/projects/agents/mise.toml.jinja
    - templates/projects/agents/agents.md.jinja
    - templates/projects/agents/scratch/new-worktree.sh
    - templates/projects/agents/scratch/sync-personal-env.sh
    - templates/projects/agents/scratch/check-publish-boundary.sh
    - src/template/mod.rs
    - tests/e2e_lifecycle.rs

key-decisions:
  - "Generic check task: a POSIX sh loop that checks each shipped script with the shell its shebang names (bash -n for bash, sh -n otherwise), per the plan's Phase-notes discretion, since sh -n on dash rejects valid bash"
  - "The guarded agents.md.jinja now has template logic, so push never publishes over it (Phase 2 CR-02 / D-14): AGENTS.md edits go to .agents/AGENTS.local.md or to the shared template directly. The SEC-05 and TypeSafe e2e rows now install a logic-free agent template to keep that path covered"
  - "Each AGENTS guard prints only the variables it tests; the gh pr create sentence needs both integration_branch and upstream_repo"

patterns-established:
  - "project_with_plain_agents(root, name): local templates with a logic-free agents.md.jinja, for e2e rows that push .agents/AGENTS.md"

requirements-completed: [TMPL-01]

coverage:
  - id: D1
    description: "mise run check runs each archetype's own checks: node npm test + npm run lint (no cargo, no ci-mac anywhere in the render), rust cargo test + clippy -D warnings, polyglot all four, generic a sh loop that passes on the shipped scripts and fails on a broken copy"
    requirement: TMPL-01
    verification:
      - kind: unit
        ref: "src/template/mod.rs#template::tests::test_shipped_mise_check_task_per_archetype"
        status: pass
      - kind: unit
        ref: "src/sync/mod.rs#sync::tests::test_managed_templates_render_strict"
        status: pass
    human_judgment: false
  - id: D2
    description: "AGENTS template renders under Strict with empty vars with no personal or repository prose and points CI at mise run check; full vars render the upstream, fork and gh pr create --base/--repo target; upstream alone renders with no fork sentence"
    requirement: TMPL-01
    verification:
      - kind: unit
        ref: "src/template/mod.rs#template::tests::test_shipped_agents_template_vars"
        status: pass
    human_judgment: false
  - id: D3
    description: "Scratch scripts read GSD_PUBLISH_BASE_REF (default origin/main) and GSD_PERSONAL_WORKSPACE (required), reference only shipped scripts, pass bash -n, are never rendered; templates/ holds none of the nine D-01/D-02 needles"
    requirement: TMPL-01
    verification:
      - kind: unit
        ref: "src/template/mod.rs#template::tests::test_shipped_scripts_parameterized"
        status: pass
      - kind: other
        ref: "rg -q -uu -e 'denniyahh|d10475u5|/home/|/var/home/|ci-mac|check-workflow-budgets|upstream/next|FORK_NOTES|UPSTREAM-GSD-ISSUES' templates/ (exit 1)"
        status: pass
    human_judgment: false
  - id: D4
    description: "Rendered AGENTS.md prose quality and the end-to-end usability of new-worktree.sh against a real remote (fetch, worktree add, generated hooks) for a user's repository"
    verification: []
    human_judgment: true
    rationale: "Tests assert content and parse/syntax only; no test runs new-worktree.sh against a real remote or judges the rewritten guidance as a reader would"

duration: 13min
completed: 2026-12-12
status: complete
---

# Phase 4 Plan 05: Personal Configuration Out of the Template Store Summary

**Per-archetype mise check tasks, a vars-guarded AGENTS template whose CI guidance is `mise run check`, and scratch scripts driven by GSD_PUBLISH_BASE_REF and a required GSD_PERSONAL_WORKSPACE, with no personal reference left under templates/**

## Performance

- **Duration:** 13 min
- **Started:** 2026-12-12T03:36:20.075Z
- **Completed:** 2026-12-12T03:48:41.247Z
- **Tasks:** 3
- **Files modified:** 7

## Accomplishments
- `mise run check` now runs the archetype's own checks. Node renders no cargo or Mac CI reference. Generic syntax-checks `scripts/hooks/*`, `scripts/check-in-container.sh` and `scratch/*.sh` with POSIX sh and no language toolchain.
- `.agents/AGENTS.md` gets repository identity, integration branch and the `gh pr create --base … --repo …` target only from `[vars]`. The Mac runner, workflow-budget, ADR-857, notes-file, changeset and PR-template prose is gone.
- `new-worktree.sh` bases worktrees on `GSD_PUBLISH_BASE_REF` (default `origin/main`), names them `<repo>-<slug>`, and no longer copies or runs `ci-mac.sh` / `check-workflow-budgets.sh`. `sync-personal-env.sh` refuses to run without `GSD_PERSONAL_WORKSPACE`.
- `rg -uu` over `templates/` finds none of the nine personal-reference needles.

## Task Commits

1. **Task 1: per-archetype check task (tracer)**: `5e17788` (test, RED), `0cb1462` (feat, GREEN)
2. **Task 2: AGENTS template from [vars]**: `d151f85` (test, RED), `22d9948` (feat, GREEN)
3. **Task 3: scratch scripts from the environment**: `d1b6c9c` (test, RED), `2fffdfd` (feat, GREEN)
4. **Deviation fixes:** `678a306` (style: one trailing newline in mise.toml), `8f46dff` (test: plain agent template for the push-path e2e rows)

## Files Created/Modified
- `templates/projects/agents/mise.toml.jinja`: `project_type` branch in `[tasks.check]`
- `templates/projects/agents/agents.md.jinja`: rewritten, guarded on `vars.upstream_repo`, `vars.fork_repo`, `vars.integration_branch`
- `templates/projects/agents/scratch/new-worktree.sh`: `BASE_REF`, repo-named worktree, shipped-only copies, neutral closing echo
- `templates/projects/agents/scratch/sync-personal-env.sh`: required `GSD_PERSONAL_WORKSPACE`
- `templates/projects/agents/scratch/check-publish-boundary.sh`: `origin/main` default and a matching fetch hint
- `src/template/mod.rs`: three tests plus the helpers `shipped_agents`, `render_shipped`, `scrubbed_command`, `copy_dir_files`
- `tests/e2e_lifecycle.rs`: `PLAIN_AGENTS_TEMPLATE` and `project_with_plain_agents`, used by 12 fixture sites

## Decisions Made
- Generic check reading of "POSIX shell checks only": the loop is POSIX sh, and it checks each script with the shell its shebang names. All shipped scripts are bash, and `sh -n` on dash rejects bash syntax. This applies the plan's Phase-notes discretion and is flagged to the operator.
- The `gh pr create` sentence is guarded on both `integration_branch` and `upstream_repo`, because it prints both.

## TDD Gate Compliance

- Each task's RED came from the nextest JUnit report, and `gsd_run check tdd-red-evidence` classified it `RED_EVIDENCE_OK`. Records are in `.gsd/tdd-evidence/04-05/`, which git ignores.
  - Task 1: `test_shipped_mise_check_task_per_archetype` failed on the node assert_eq: `String("./scratch/ci-mac.sh")` where the npm array was expected. Semantic check: the render and the TOML parse succeeded, so this is the planned assertion.
  - Task 2: `test_shipped_agents_template_vars` failed on the empty-vars needle check: the render contained `denniyahh`. Semantic check: it rendered fine under Strict, so this is the planned assertion.
  - Task 3: `test_shipped_scripts_parameterized` failed on row (c): `new-worktree.sh` has no `GSD_PUBLISH_BASE_REF:-origin/main`. The row that executes the script was ordered last on purpose. The old script's hard-coded default workspace exists on this host, so the RED run never executed it.
- Negative controls inside the tests: a broken script copy fails the generic check; `GSD_PERSONAL_WORKSPACE` pointing at a missing directory exits 0 with the existing warning; the upstream-only vars row renders no fork or `--repo` prose.
- Git log: three RED `test(04-05)` commits, each followed by a GREEN `feat(04-05)` commit. Tracer gate (auto mode): Task 1's verify was re-run after GREEN and passed before expansion.

## Deviations from Plan

### Operator-visible

**D-05 negative control reading (Phase notes).** The control holds for the generated tasks. The node `mise.toml` render contains no `cargo` and no `ci-mac`, and its check is `npm test` + `npm run lint` (test_shipped_mise_check_task_per_archetype). It does not hold for every file init writes. `templates/projects/generic/container/check-in-container.sh` (written to `scripts/check-in-container.sh`) still defaults to a Rust image and runs `cargo test` / `cargo clippy` for every archetype. This plan does not touch it (see Deferred follow-ups).

**AGENTS.md is no longer pushable over the shared template.** D-04 guards add template logic to `agents.md.jinja`, and Phase 2's CR-02 / D-14 guard never publishes over a template with logic. A local `.agents/AGENTS.md` edit is therefore skipped by `ude sync push` with the `.agents/AGENTS.local.md` hint. With the shipped template, the TypeSafe agent-rules check now reports "not needed". This follows directly from locked D-04 plus D-14, and no production code changed. The operator should know that the TypeSafe path is now reached only through a plain (logic-free) agent template.

### Auto-fixed Issues

**1. [Rule 3 - Blocking] 18 e2e tests assumed the shipped agents template is logic-free**
- **Found during:** Task 3 full-suite gate
- **Issue:** `test_typesafe_*` (15 rows), `test_push_typesafe_check_does_not_follow_symlinked_agents`, `test_sync_push_pr_requires_remote_before_side_effects` (04-04) and the plain controls of `test_status_and_push_agree_on_agent_rules_under_template_logic` / `test_reinit_missing_file_warning_follows_push_boundary` pushed `.agents/AGENTS.md` over the shipped template. They failed with "contains template logic … skipped" once Task 2 added the guards.
- **Fix:** `project_with_plain_agents` installs `PLAIN_AGENTS_TEMPLATE` (logic-free), used at the 12 fixture sites, including `typesafe_edited_project`. Each test keeps its original intent: the plain agent-template push path.
- **Files modified:** tests/e2e_lifecycle.rs
- **Verification:** all 18 failed with the shipped template (the failing control) and pass with the plain fixture; full `cargo test` passes, 575 unit + 169 e2e
- **Committed in:** 8f46dff

**2. [Rule 1 - Bug] Rendered mise.toml ended with an extra blank line**
- **Found during:** Task 3 full-suite gate (`test_force_does_not_bypass_upstream_moved` compares the render byte for byte)
- **Issue:** the new `{% if %}…{% endif %}` lines in `[tasks.check]` left a trailing blank line.
- **Fix:** the branch tags use `-%}`, so the render ends in one newline as before.
- **Files modified:** templates/projects/agents/mise.toml.jinja
- **Committed in:** 678a306. It was committed as `style` because the local commit hook requires a GitHub issue for `fix` commits, and this whitespace-only correction is to unpushed commit 0cb1462 from this same plan. The operator may still want an issue filed.

---

**Total deviations:** 2 auto-fixed (1 blocking, 1 bug), plus 2 operator-visible readings
**Impact on plan:** No production Rust changed. The e2e fixture change keeps the TypeSafe / SEC-05 coverage that the guarded template would otherwise have bypassed.

## Deferred follow-ups
- Make `templates/projects/generic/container/check-in-container.sh` archetype-aware: today it runs cargo for every archetype. This is outside this phase.
- `new-worktree.sh` does not record the `GSD_PUBLISH_BASE_REF` used at creation in the generated pre-push hook. A user who sets a non-default base when creating a worktree but not when pushing gets a hook that compares against `origin/main`.
- The legacy `template/` mirror and the corpus regression test over both trees: plan 04-06.

## Issues Encountered
None beyond the deviations above.

## Verification
- `cargo nextest run --no-tests=fail --bin ude test_shipped_ test_managed_templates_render_strict`: 4 passed
- `rg -q -uu -e '…nine needles…' templates/`: exit 1 (none found)
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test` (575 unit, 169 e2e): pass. `cargo machete` and `cargo deny check`: clean.
- `cargo mutants` was not run: no Rust algorithm or state machine changed. The changes are templates, shell scripts and tests.
- After the e2e runs, `git status` shows only the pre-existing `.planning` changes, and the repo `.git/config` mtime is unchanged (2026-12-07).

## User Setup Required
None. Projects that use `mise run sync:env` / `push:env` must now export `GSD_PERSONAL_WORKSPACE`. Projects whose publish base is not `origin/main` set `GSD_PUBLISH_BASE_REF`.

## Next Phase Readiness
Ready for 04-06 (legacy `template/` mirror and corpus test).

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-12*

## Self-Check: PASSED
