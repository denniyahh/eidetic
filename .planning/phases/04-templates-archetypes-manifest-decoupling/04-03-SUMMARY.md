---
phase: 04-templates-archetypes-manifest-decoupling
plan: 03
subsystem: templates
tags: [rust, minijinja, strict-undefined, diagnostics, sync, init, d-14, d-15, d-16]

requires:
  - phase: 04-templates-archetypes-manifest-decoupling
    provides: "04-02 TemplateContext::build, always-serialized vars, main::sync_context"
provides:
  - TemplateRenderer uses minijinja UndefinedBehavior::Strict for every render
  - RenderFailure.variable (gated name) and describe() suffix " (variable `name`)"
  - template::is_plain_identifier_path and safe_variable_name (identifier, undeclared, sanitizer gates)
  - sync::shared_template_display(upstream_root, path)
  - main::render_failure_message(template_root, template, failure)
  - "error text: cannot render shared template <projects/...>: <category> at line <n>[ (variable `name`)] from scan, pull and init"
  - TemplateRenderer::render_str is #[cfg(test)]
affects: [04-05, 04-06, 04-07, 04-10]

actuals:
  tokens: 4931
  tasks: 3
  commits: 7
plan_head_before: 5ecd42d22e473439a59accce7e77c3e20e49077e
plan_head_after: 225d7bbda9e4df14ae038e5e1862f1a84e5f42e5

tech-stack:
  added: []
  patterns:
    - "Render diagnostics leave the renderer only as category, line and a gated variable name; callers prefix the shared projects/... path"
    - "Mutation controls (temporary code or template breakage, reverted) as failing evidence for characterization tests whose behaviour an earlier task delivered"

key-files:
  created: []
  modified:
    - src/template/mod.rs
    - src/sync/mod.rs
    - src/main.rs
    - tests/e2e_lifecycle.rs

key-decisions:
  - "A scan without a render context (ctx None, only test callers) still compares raw text; every production caller passes a context, so no production path compares a template raw"
  - "pull_updates' own render site is defense in depth: the scan rejects an unrenderable template first, so pull returns ScanFailed in practice; the IoFailed message was proven through a scan-bypass control"
  - "No shipped template needed an is-defined or default guard: all 11 MANAGED_FILES mappings and mempalace.yaml.jinja render under Strict for rust, node, polyglot and generic"

patterns-established:
  - "shared_template_display / shared_template_path: messages name projects/... and never the cache or local template root"

requirements-completed: [TMPL-03]

coverage:
  - id: D1
    description: "An undefined variable in a shared template makes ude sync status exit 2 naming the projects/... path, the line and the variable, without echoing the template line; with the variable set the file is Upstream Updated"
    requirement: TMPL-03
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_status_render_failure_exits_2_naming_variable"
        status: pass
    human_judgment: false
  - id: D2
    description: "Strict semantics: is defined, is undefined, default, set and else-less ternary render; print, bare if, for, concat, filter and deep is-defined on undefined fail with undefined value"
    requirement: TMPL-03
    verification:
      - kind: unit
        ref: "src/template/mod.rs#template::tests::test_strict_undefined_rows"
        status: pass
    human_judgment: false
  - id: D3
    description: "The variable name is shown only when it is a plain identifier path of at most 64 chars, an undeclared variable and clean under the sanitizer; filter names, deep lookups, 65-char and secret-shaped names are omitted"
    requirement: TMPL-03
    verification:
      - kind: unit
        ref: "src/template/mod.rs#template::tests::test_render_failure_variable_name_rows"
        status: pass
      - kind: unit
        ref: "src/template/mod.rs#template::tests::test_render_str_checked_reports_category_and_line_only"
        status: pass
    human_judgment: false
  - id: D4
    description: "Pull and init report render failures by shared template path and line, never the absolute upstream or local template root"
    requirement: TMPL-03
    verification:
      - kind: unit
        ref: "src/sync/mod.rs#sync::tests::test_pull_render_failure_names_shared_template"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_refuses_unrenderable_template"
        status: pass
    human_judgment: false
  - id: D5
    description: "D-15 table: every managed template and mempalace.yaml.jinja renders under Strict for 4 types x 2 vars sets, with an in-test negative control"
    requirement: TMPL-03
    verification:
      - kind: unit
        ref: "src/sync/mod.rs#sync::tests::test_managed_templates_render_strict"
        status: pass
    human_judgment: false

duration: 19min
completed: 2026-12-12
status: complete
---

# Phase 4 Plan 03: Strict Rendering with Safe Diagnostics Summary

**Every render now uses minijinja `UndefinedBehavior::Strict`. A failed render stops scan, status, pull and init with `cannot render shared template projects/...: undefined value at line N (variable \`name\`)`, where the name appears only after the identifier, undeclared-variable and sanitizer gates. Scan no longer falls back to the raw template text.**

## Performance

- **Duration:** 19 min
- **Started:** 2026-12-12T03:06:31Z
- **Completed:** 2026-12-12T03:25:44Z
- **Tasks:** 3 (tracer + 2)
- **Files modified:** 4

## Accomplishments
- `TemplateRenderer::new()` sets `UndefinedBehavior::Strict` next to `keep_trailing_newline` (D-14).
- `RenderFailure.variable: Option<String>` is filled only for `ErrorKind::UndefinedError` when `template_str.get(range)` passes `is_plain_identifier_path` (`[A-Za-z_][A-Za-z0-9_.]*`, at most 64 chars), is in `undeclared_variables(true)` and `Sanitizer::scan_bytes` finds nothing (D-16). `describe()` appends `(variable \`name\`)`.
- `scan_project_capturing_rules` returns `Err("cannot render shared template <projects/...>: ...")` instead of comparing against the raw template (D-15). Status prints it under `Status failed` and exits 2.
- `pull_updates` and init's `materialize_template`, `rendered_template` and `kept_ancestor` use `render_str_checked` and the shared path. `render_str` is test-only.
- The D-15 table proves all 11 `MANAGED_FILES` mappings plus `mempalace.yaml.jinja` render under Strict for rust, node, polyglot and generic, with empty and populated `vars`. No template needed a fix.

## Task Commits

1. **Task 1 (tracer): status exits 2 naming template, line and variable**: RED `7dd7a05` (test), GREEN `1da4629` (feat). Tracer gate: auto chain active, verify re-run passed, expanded.
2. **Task 2: Strict rows, name gates, checked rendering in pull and init**: tests `557d93a` (test), GREEN `5f71e63` (feat), follow-up `4639627` (test, see deviations)
3. **Task 3: D-15 render table**: `754b1c0` (test). No implementation needed.
4. **Mutation follow-up**: `225d7bb` (test)

**Plan metadata:** committed with this SUMMARY (docs)

## Files Created/Modified
- `src/template/mod.rs`: Strict, `RenderFailure.variable`, `is_plain_identifier_path`, `safe_variable_name`, `describe()` suffix, `render_str` test-only, 2 new unit tests and an updated one
- `src/sync/mod.rs`: scan errors on render failure, pull uses `render_str_checked`, `shared_template_display`, 2 new unit tests
- `src/main.rs`: init helpers use `render_str_checked` and `render_failure_message`
- `tests/e2e_lifecycle.rs`: new `test_status_render_failure_exits_2_naming_variable`, updated `test_init_refuses_unrenderable_template`

## Decisions Made
See key-decisions in the frontmatter.

## TDD Gate Compliance

- Task 1: valid RED from the nextest JUnit report for both targets (`RED_EVIDENCE_OK`). The e2e failed on exit 1 vs 2. The unit test failed on `variable: None` vs `Some("secrets.TOKEN")`.
- Task 2 and Task 3: the new tests passed on their first run. Task 1's GREEN had already delivered Strict and the name gates, and the shipped templates already render under Strict (RESEARCH F4/F5). A test passing on its first run is not RED, so each test got a mutation control instead: a temporary code or template change, reverted afterwards, that made the target fail on its planned assertion. Every control was classified `RED_EVIDENCE_OK`:
  - `test_strict_undefined_rows`: Strict changed to Lenient. `{% if missing %}` then rendered `""`.
  - `test_render_failure_variable_name_rows`: the undeclared-variable gate removed, so `upper` was reported. Separately, the sanitizer gate removed, so the secret-shaped name was reported.
  - `test_pull_render_failure_names_shared_template`: the scan's gate bypassed with the old `.ok()` fallback. Pull's old message then held the absolute upstream path. After `5f71e63` the same bypass passes, which proves pull's own site.
  - `test_managed_templates_render_strict`: `mise.toml.jinja` temporarily printed `vars.not_set`. The table then failed naming `projects/agents/mise.toml.jinja`, line 30 and the variable.
- Git log: RED commits `7dd7a05` and `557d93a`, each followed by a GREEN feat commit (`1da4629`, `5f71e63`). The evidence records are under `.gsd/tdd-evidence/04-03/`, which git ignores.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Test encoded old behaviour] test_init_refuses_unrenderable_template**
- **Found during:** Task 3 full-suite gate
- **Issue:** The test asserted the old `Failed to render template` text. Task 2 replaced that text with the plan's `cannot render shared template projects/...` message.
- **Fix:** It now asserts the new prefix with `projects/generic/gitconfig.repo`, and that the local template root's absolute path is absent.
- **Files modified:** tests/e2e_lifecycle.rs
- **Verification:** the test passes, and the full `cargo test` passes (572 unit, 167 e2e)
- **Committed in:** 4639627

**2. [Rule 1 - Plan defect] The pull test accepts ScanFailed as well as IoFailed**
- **Found during:** Task 2
- **Issue:** The plan expected `pull_updates` to return `IoFailed`. Since Task 1, the scan inside `pull_updates` rejects the template first and returns `ScanFailed` with the same message format. The `IoFailed` site can only be reached if the template changes between scan and render.
- **Fix:** The test accepts either variant and checks the message. The scan-bypass control (TDD section) proves that the `IoFailed` site gives the same safe message.
- **Committed in:** 557d93a

**3. [Rule 2 - Test strength] A cargo mutants survivor in is_plain_identifier_path**
- **Found during:** rust-verification (`cargo mutants` on the new template functions: 22 mutants, 1 missed)
- **Issue:** Changing `c == '_'` to `c != '_'` survived.
- **Fix:** Added a leading-underscore variable row and direct gate rows (leading digit, leading dot, expression, empty). The re-run caught all 11 mutants.
- **Committed in:** 225d7bb

**4. [Scaffold] The RED commit added an always-None `variable` field**
- **Found during:** Task 1 RED
- **Issue:** Without the field, the updated unit test would not compile. A compile failure is not valid RED evidence.
- **Fix:** `7dd7a05` added `pub variable: Option<String>`, always set to `None`, so the test failed on its assertion. `1da4629` implemented it.

---

**Total deviations:** 4 (2 Rule 1, 1 Rule 2, 1 TDD scaffold)
**Impact on plan:** No scope change. The message format and gates match the plan.

## Issues Encountered
- Every `git` call printed the hook notice "GSD index drift: ROADMAP.md does not list 04-01/04-02/04-03 PLAN files". That predates this plan, and this plan did not touch it.

## User Setup Required
None. No external service configuration is required.

## Next Phase Readiness
- Ready for 04-04. Plans 04-05 and 04-06 can move personal values into `vars`: a missing or misspelled variable now stops the command, so it cannot write a half-rendered file.
- Plan 04-07 moves init's renders into the pre-flight. The init helpers already return the shared-path message.

## Verification
- `cargo nextest run --no-tests=fail --test e2e_lifecycle test_status_render_failure_exits_2_naming_variable`: PASS
- `cargo nextest run --no-tests=fail --bin ude test_strict_undefined_rows test_render_failure_variable_name_rows test_pull_render_failure_names_shared_template test_managed_templates_render_strict`: PASS
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` (exit 0), and `cargo test` with 572 unit and 167 e2e tests passing, 0 failed. `cargo machete` and `cargo deny check` are clean.
- `git status` and `git config --local --list` (by hash) were unchanged after the e2e runs.
- Acceptance greps for Tasks 1-3: all PASS.

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-12*

## Self-Check: PASSED
