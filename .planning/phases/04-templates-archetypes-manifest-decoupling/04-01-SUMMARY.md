---
phase: 04-templates-archetypes-manifest-decoupling
plan: 01
subsystem: config
tags: [rust, toml, serde, manifest, config-layers, e2e]

requires:
  - phase: 03-doctor-cli-hardening
    provides: EXIT_HARD_FAILURE exit contract, ude_command e2e constructor, sync_cli harness
provides:
  - manifest::load_layer, manifest::load_effective_config, manifest::global_config_path
  - strict all-optional manifest schema (deny_unknown_fields on every table)
  - SyncStrategy and ProjectKind enums, string-only [vars] map, Option<ProjectKind> project type
  - init and every sync action validate config before work and exit 2 on invalid input
  - hermetic e2e default XDG_CONFIG_HOME (ude_default_config_home)
affects: [04-02, 04-04, 04-05, 04-10]

actuals:
  tokens: 9952
  tasks: 3
  commits: 6
plan_head_before: 1ca6e4d86aa0ff474c62837206e0f1cbc4abaaea
plan_head_after: ef6a77264177ab337e2b22630923e8c8d0d3c97d

tech-stack:
  added: []
  patterns:
    - "Layered config: toml::Table of defaults, merge_tables per layer (tables recurse, other values replace), deserialize once"
    - "Config diagnostics: <file>:<line>: redact_toml_message(err.message()), line from span, never toml Display"

key-files:
  created: []
  modified:
    - src/manifest/mod.rs
    - src/main.rs
    - tests/e2e_lifecycle.rs
    - docs/SPECIFICATION.md

key-decisions:
  - "Config diagnostics keep only key names and the serde schema tail; every quoted or backticked value is cut (stricter than RESEARCH Pitfall 6)"
  - "Config layer reads follow symlinks; a dangling symlink is an error naming the layer path, never the built-in defaults"
  - "ude_command defaults XDG_CONFIG_HOME to an uncreated per-process temp path; tests needing a global layer set their own"

patterns-established:
  - "Each config layer is validated alone through load_layer so the error names the file at fault"
  - "CLI flags stay the top layer in main via or_else / unwrap_or_else over the effective config"

requirements-completed: [TMPL-04]

coverage:
  - id: D1
    description: "Invalid project config (unknown key, malformed TOML) makes every sync action exit 2 with <file>:<line>; state.json unchanged"
    requirement: TMPL-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_manifest_unknown_key_exits_2"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_manifest_invalid_fails_every_sync_action"
        status: pass
    human_judgment: false
  - id: D2
    description: "Invalid project or global config makes ude init exit 2 with Initialization failed and write nothing"
    requirement: TMPL-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_manifest_invalid_init_writes_nothing"
        status: pass
    human_judgment: false
  - id: D3
    description: "Precedence CLI > project .ude.toml > global config > defaults, key-by-key table merge, arrays replaced"
    requirement: TMPL-04
    verification:
      - kind: unit
        ref: "src/manifest/mod.rs#manifest::tests::test_manifest_precedence_layers"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_manifest_precedence_cli_project_global"
        status: pass
    human_judgment: false
  - id: D4
    description: "Every table optional and strict; [sync]-only file takes effect; omitted exclude gives four defaults, exclude = [] gives none; non-string vars rejected"
    requirement: TMPL-04
    verification:
      - kind: unit
        ref: "src/manifest/mod.rs#manifest::tests::test_manifest_optional_sections"
        status: pass
      - kind: unit
        ref: "src/manifest/mod.rs#manifest::tests::test_manifest_validation_rows"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_manifest_sync_only_section_takes_effect"
        status: pass
    human_judgment: false
  - id: D5
    description: "Config diagnostics name file, line and key but never the offending value"
    requirement: TMPL-04
    verification:
      - kind: unit
        ref: "src/manifest/mod.rs#manifest::tests::test_manifest_diagnostic_omits_source_line"
        status: pass
      - kind: unit
        ref: "src/manifest/mod.rs#manifest::tests::test_manifest_load_layer_reports_file_and_line"
        status: pass
    human_judgment: false
  - id: D6
    description: "No e2e run reads the host global config: ude_command defaults XDG_CONFIG_HOME to an uncreated temp path"
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_ude_command_isolates_global_config"
        status: pass
    human_judgment: false
  - id: D7
    description: "docs/SPECIFICATION.md section 3.1 documents layers, precedence, optional sections, exit-2 validation, [vars] and reserved allow_overrides"
    requirement: TMPL-04
    verification:
      - kind: other
        ref: "rg -q '\\[vars\\]' docs/SPECIFICATION.md && rg -q reserved docs/SPECIFICATION.md"
        status: pass
    human_judgment: true
    rationale: "Grep proves the sections exist; whether the prose states the contract accurately and clearly is a reader judgment"

duration: 21min
completed: 2026-12-11
status: complete
---

# Phase 4 Plan 01: Layered, Validated UDE Configuration Summary

**Strict all-optional `.ude.toml` schema with a defaults < global < project < CLI loader; init and every sync action exit 2 with a value-free `<file>:<line>:` diagnostic on invalid config instead of silently falling back.**

## Performance

- **Duration:** 21 min
- **Started:** 2026-12-12T02:15:45Z
- **Completed:** 2026-12-12T02:36:17Z
- **Tasks:** 3 (tracer + 2 expansion), TDD RED/GREEN per task
- **Files modified:** 4

## Accomplishments
- `manifest::load_layer` reads one layer: missing file is `Ok(None)`, symlinks followed, dangling symlink refused, every toml error mapped to `<path>:<line>: <redacted message>`.
- Every manifest table carries `#[serde(deny_unknown_fields, default)]`; `impl Default` is the single source of defaults (field-level defaults and helpers removed), so a `[sync]`-only file parses and an omitted `exclude` keeps the four default patterns.
- `SyncStrategy { ThreeWay }`, `ProjectKind { Rust, Node, Polyglot, Generic }` with `as_str`, `vars: BTreeMap<String, String>`, `project_type: Option<ProjectKind>`.
- `load_effective_config` merges defaults, global `<XDG config dir>/ude/config.toml` and project `.ude.toml` key by key (arrays replace); CLI `--remote`/`--branch` stay on top in main.
- Init validates config right after the regular-file refusal and before `create_dir_all`; the Sync arm validates before `match sync_args.action`, so `resolve` validates too and stays offline.
- e2e harness: `ude_command` sets `XDG_CONFIG_HOME` to `ude_default_config_home()` (uncreated per-process temp path).
- SPECIFICATION 3.1 rewritten with a neutral `central_repo` placeholder, a `[vars]` example and the layer/validation contract.

## Task Commits

1. **Task 1 (tracer): unknown key makes sync status exit 2** - RED `bc3affd` (test), GREEN `b90e199` (feat)
2. **Task 2: strict optional tables, [vars], layered merge, redaction** - RED `7834a2f` (test), GREEN `77f1deb` (feat)
3. **Task 3: init + sync load global and project layers; harness; docs** - RED `8475ddc` (test), GREEN `ef6a772` (feat)

**Plan metadata:** committed with this SUMMARY (docs)

## Files Created/Modified
- `src/manifest/mod.rs` - schema, enums, `load_layer`, `describe_toml_error`, `redact_toml_message`, `merge_tables`, `global_config_path`, `load_effective_config`, 7 unit tests
- `src/main.rs` - `user_config_dir()`; Init and Sync arms call `manifest::load_effective_config` before any work and exit 2
- `tests/e2e_lifecycle.rs` - `ude_default_config_home`, `ude_command` XDG default, `sync_remote_toml` helper, 6 e2e tests
- `docs/SPECIFICATION.md` - section 3.1 contract

## Decisions Made
- Redaction rule: split at the last `, expected `, keep the schema tail; keep `unknown field`/`missing field` heads (they name a key); cut any other head at its first quote or backtick and keep its first line. Unknown shapes lose detail, never leak a value.
- Dangling symlink message names the layer path only (`<path>: symlink target is missing`), never the link target.
- The merged-table deserialize and the defaults serialization map errors to fixed strings (no Display).
- `user_config_dir()` is shared by Init and Sync rather than reusing the Sync arm's `xdg_config` string; same resolution (`BaseDirs::config_dir`, fallback `<home>/.config`).

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] clippy `derivable_impls` on MatrixConfig and UdeManifest**
- **Found during:** Task 1 (GREEN)
- **Issue:** hand-written `impl Default` for `MatrixConfig` and `UdeManifest` failed `cargo clippy -- -D warnings`.
- **Fix:** `#[derive(Default)]` on both (it generates the same `impl Default`, built from the sub-structs' defaults); the other four structs keep explicit impls.
- **Files modified:** src/manifest/mod.rs
- **Verification:** clippy clean; roundtrip and parsing tests pass.
- **Committed in:** b90e199

**2. [TDD note] Two Task 3 rows were already green at RED time**
- **Found during:** Task 3 (RED)
- **Issue:** `test_manifest_sync_only_section_takes_effect` and `test_manifest_invalid_fails_every_sync_action` passed at RED: Task 1 already made `[sync]`-only files parse and moved the Sync-arm load ahead of every action.
- **Resolution:** failing control instead of RED evidence: the same two tests, run against the plan-base source (`git archive 1ca6e4d` with the new test file, fresh target dir), both fail with exit 0 instead of 2. Kept as regression rows.
- **Committed in:** 8475ddc (tests)

---

**Total deviations:** 1 auto-fixed (blocking lint), 1 TDD note
**Impact on plan:** None on behaviour or scope.

## TDD Gate Compliance

RED commits (`test(04-01)`) precede GREEN commits (`feat(04-01)`) for each task. RED evidence is nextest JUnit, classified `RED_EVIDENCE_OK` by `check tdd-red-evidence`, for: test_manifest_load_layer_reports_file_and_line, test_manifest_unknown_key_exits_2 (Task 1); test_manifest_validation_rows, test_manifest_optional_sections, test_manifest_precedence_layers, test_manifest_diagnostic_omits_source_line (Task 2); test_manifest_precedence_cli_project_global, test_manifest_invalid_init_writes_nothing, test_ude_command_isolates_global_config (Task 3). Semantic assessment: each target executed and failed on its planned assertion (stub `Ok(None)`, swallowed parse exit 0, missing deny on `[environment]`, field-level `exclude` default, ignored global layer, identity redaction, init not reading config, harness lacking `XDG_CONFIG_HOME`); no build, load or fixture fault. Two rows had no RED (see deviation 2); a base-source failing control covers them.

## Verification

- `cargo nextest run --no-tests=fail --bin ude manifest::`: 7 passed.
- `cargo nextest run --no-tests=fail --test e2e_lifecycle test_manifest_ test_ude_command_ test_sync_push_pr_requires_remote test_sync_push_pr_does_not_advance_ancestor_state`: 10 passed.
- Full gate `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test`: 562 unit passed (1 ignored), 163 e2e passed.
- `git status --short` and `git config --local --list` unchanged across the e2e runs; no `ude-e2e-no-global-config-*` dir created.

## Known Stubs

- `src/main.rs` Init arm binds `_effective_config` and does not read it yet: intentional per plan; 04-02 consumes vars and project type, 04-10 consumes central_repo.
- `ProjectKind::as_str` has no caller yet: 04-02's D-23 type chain uses it.
- `sync.allow_overrides` is parsed and type-checked with no behaviour: reserved by D-22, documented in SPECIFICATION 3.1.

## Issues Encountered
None.

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
Ready for 04-02 (vars and project type from `_effective_config`), 04-04 (exclude, auto_pr), 04-10 (init template root via central_repo).

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-11*

## Self-Check: PASSED
