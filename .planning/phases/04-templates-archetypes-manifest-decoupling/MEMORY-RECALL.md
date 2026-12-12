# Memory Recall (MemPalace)

_Wing: universal-dev-env (plus universal_dev_env for this phase's own drawer) · Mode: augment · Transport: mcp_

## Prior decisions
- Phase 1 D-06: an unreadable or corrupt state.json is an error, never reset to empty. Phase 4's state v3 change must keep this (KG fact, valid_from 2026-10-16).
- Phase 1 D-10: push skips unresolved conflicts, publishes the rest, and exits 1. This is the reporting pattern to reuse for D-13 init-kept overrides (KG fact, 2026-10-16).
- Phase 1 D-14 amended: push never deletes a template that contains logic (KG fact, valid_from 2026-10-21).
- Phase 1 D-12 amended: pull deletes only what the remote's history shows was deleted (KG fact, 2026-10-21).

## Patterns
- One render rule (`template::should_render`) is shared by init, scan, pull and push render-back. Strict mode and `vars` must enter through that same path (drawer universal-dev-env_planning_27ab4990…, 02-02-PLAN.md).
- `RenderFailure` keeps only `e.kind()` and `e.line()`. minijinja's Display and detail quote template identifiers (e.g. "filter X is unknown"), so they must never be shown (drawer universal-dev-env_planning_25be8839… and 27d2bea3…, 02-08-PLAN.md).
- The render-back gate compares exactly after LF normalization, and `keep_trailing_newline(true)` is load-bearing (drawer b154b2c5…, 02-08-PLAN.md).
- e2e tests that drive a remote set `GIT_CONFIG_NOSYSTEM=1` on every ude invocation (drawer e05797b6…, 01-11-PLAN.md).

## Surprises / gotchas
- 02-08's review revision corrected an earlier claim that engine errors carry only a position. They quote identifiers, so the D-16 variable name must be derived from `err.range()` against held source and filtered, never taken from the error text (drawer 27d2bea3…).
- Wing naming split: earlier drawers are under `universal-dev-env`, while this phase's capture landed under `universal_dev_env` (MCP normalization).
