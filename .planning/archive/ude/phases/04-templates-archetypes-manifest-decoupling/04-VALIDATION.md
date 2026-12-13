---
phase: "04"
slug: "templates-archetypes-manifest-decoupling"
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-11"
---

# Phase 04 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution. Source: 04-RESEARCH.md § Validation Architecture.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust test harness + cargo-nextest 0.9.152 |
| **Config file** | `.config/nextest.toml` |
| **Quick run command** | `cargo nextest run --bin ude <filter>` / `cargo nextest run --test e2e_lifecycle <filter>` |
| **Full suite command** | `cargo test && cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check` |
| **Estimated runtime** | ~265 seconds (unit ~128 s, e2e ~136 s, debug build) |

---

## Sampling Rate

- **After every task commit:** Run the touched behaviour's nextest filter (< 30 s warm)
- **After every plan wave:** Run the full suite command
- **Before `/gsd-verify-work`:** Full suite green, plus `mise run supply-chain` after adding `glob`
- **Max feedback latency:** 30 seconds per task

---

## Per-Task Verification Map

Refreshed from the ten 04-NN-PLAN.md files during plan revision. Test names are the planned names from each task's `<behavior>`; the command is the task's first `<automated>` line (each plan's last task also runs the full suite command). File Exists names the Rust files the task's tests live in.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 04-01-01 | 01 | 1 | TMPL-04 | T-04-01 | Unknown key in `.ude.toml` exits 2 naming file and line; toml Display (which echoes the source line) is never printed; config reads follow symlinks and a dangling layer link is an error, not a missing file | unit+e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_manifest_unknown_key_exits_2 && cargo nextest run --no-tests=fail --bin ude test_manifest_load_layer_reports_file_and_line test_default_manifest_roundtrip test_custom_manifest_parsing` | ✅ src/manifest/mod.rs, src/main.rs, tests/e2e_lifecycle.rs | ✅ green |
| 04-01-02 | 01 | 1 | TMPL-04 | T-04-01, T-04-02 | Every table optional and strict (`deny_unknown_fields`), `[vars]` map, key-by-key precedence merge; config diagnostics print no value from the offending line (`redact_toml_message`; test_manifest_diagnostic_omits_source_line sentinel rows with raw-`message()` control) (manifest:: rows) | unit | `cargo nextest run --no-tests=fail --bin ude manifest::` | ✅ src/manifest/mod.rs | ✅ green |
| 04-01-03 | 01 | 1 | TMPL-04 | T-04-02, T-04-03, T-04-31 | Init and every sync action load global + project layers before any work; invalid config exits 2 (test_manifest_*, test_sync_push_pr_requires_remote, test_sync_push_pr_does_not_advance_ancestor_state); a bare `ude_command` run never reads the host global config: XDG_CONFIG_HOME defaults to an uncreated temp path, with a temp-root control and an env_remove failing control (test_ude_command_isolates_global_config, test_ude_command_drops_host_typesafe_key) | e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_manifest_ test_ude_command_ test_sync_push_pr_requires_remote test_sync_push_pr_does_not_advance_ancestor_state` | ✅ src/main.rs, tests/e2e_lifecycle.rs | ✅ green |
| 04-02-01 | 02 | 2 | TMPL-01, TMPL-04 | T-04-06 | A `[vars]` value renders the same through init and status (test_template_vars_render_same_for_init_and_status); push never publishes a rendered vars value, with a no-vars control project (test_push_never_publishes_vars_values) | e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_template_vars_render_same_for_init_and_status test_sync_status_exit_code_follows_drift test_push_never_publishes_vars_values` | ✅ src/template/mod.rs, src/main.rs, tests/e2e_lifecycle.rs | ✅ green |
| 04-02-02 | 02 | 2 | TMPL-01, TMPL-04 | T-04-05 | One project name and the D-23 type chain; `vars` namespace cannot shadow built-ins; `vars` always serializes (test_resolve_project_type_rows, test_project_name_for_rows, test_template_vars_namespace_isolated, test_context_always_serializes_vars, test_init_manifest_type_notice) | unit+e2e | `cargo nextest run --no-tests=fail --bin ude test_resolve_project_type_rows test_project_name_for_rows test_template_vars_namespace_isolated test_context_always_serializes_vars && cargo nextest run --no-tests=fail --test e2e_lifecycle test_init_manifest_type_notice test_template_vars_render_same_for_init_and_status` | ✅ src/template/mod.rs, src/main.rs | ✅ green |
| 04-02-03 | 02 | 2 | TMPL-01, TMPL-04 | T-04-04 | push_updates scans with the caller's context home (test_push_scan_uses_argument_home, push_updates, test_push_) | unit | `cargo nextest run --no-tests=fail --bin ude test_push_scan_uses_argument_home push_updates test_push_` | ✅ src/sync/mod.rs, src/main.rs, src/sanitizer/mod.rs | ✅ green |
| 04-03-01 | 03 | 3 | TMPL-03 | T-04-07, T-04-08 | Undefined variable makes status exit 2 naming template, line and variable; no raw-text fallback (test_status_render_failure_exits_2_naming_variable, test_render_str_checked_reports_category_and_line_only) | unit+e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_status_render_failure_exits_2_naming_variable && cargo nextest run --no-tests=fail --bin ude test_render_str_checked_reports_category_and_line_only` | ✅ src/template/mod.rs, src/sync/mod.rs, tests/e2e_lifecycle.rs | ✅ green |
| 04-03-02 | 03 | 3 | TMPL-03 | T-04-07, T-04-09 | Strict semantics rows; variable name shown only when a gated plain identifier; pull names the shared `projects/...` path (test_strict_undefined_rows, test_render_failure_variable_name_rows, test_pull_render_failure_names_shared_template) | unit | `cargo nextest run --no-tests=fail --bin ude test_strict_undefined_rows test_render_failure_variable_name_rows test_pull_render_failure_names_shared_template` | ✅ src/template/mod.rs, src/sync/mod.rs, src/main.rs | ✅ green |
| 04-03-03 | 03 | 3 | TMPL-03 | — | Every managed template renders under Strict for each archetype (test_managed_templates_render_strict) | unit | `cargo nextest run --no-tests=fail --bin ude test_managed_templates_render_strict` | ✅ src/sync/mod.rs | ✅ green |
| 04-04-01 | 04 | 4 | TMPL-04 | T-04-10 | `sync.auto_pr = true` routes a plain push down the PR path and keeps the remote refusal (test_auto_pr_plain_push_requires_remote, test_auto_pr_plain_push_takes_pr_path) | e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_auto_pr_plain_push_requires_remote test_auto_pr_plain_push_takes_pr_path test_sync_push_pr_requires_remote test_sync_push_pr_does_not_advance_ancestor_state` | ✅ src/main.rs, tests/e2e_lifecycle.rs | ✅ green |
| 04-04-02 | 04 | 4 | TMPL-04 | T-04-SC | glob 0.3.4 legitimacy confirmed by a human before it is added | manual gate | — (checkpoint:human-verify, blocking) | N/A | ✅ operator decision 2026-12-12: globset 0.4.22 chosen instead of glob (legitimacy evidence in 04-04-SUMMARY) |
| 04-04-03 | 04 | 4 | TMPL-04 | T-04-11, T-04-12, T-04-SC | Exclude patterns compile at load (an invalid pattern or a wrong-typed `exclude` exits 2 without echoing the configured value; sentinel rows) and filter the scan (test_scan_applies_exclude, test_manifest_rejects_invalid_exclude, test_status_omits_excluded_files); then `mise run supply-chain` | unit+e2e | `cargo nextest run --no-tests=fail --bin ude test_scan_applies_exclude test_manifest_rejects_invalid_exclude && cargo nextest run --no-tests=fail --test e2e_lifecycle test_status_omits_excluded_files` | ✅ src/manifest/mod.rs, src/sync/mod.rs, src/main.rs, tests/e2e_lifecycle.rs | ✅ green |
| 04-05-01 | 05 | 4 | TMPL-01 | — | Per-archetype `check` task; node render names neither cargo nor the Mac CI script (D-05 negative control, generated-tasks reading in 04-05 Phase notes) (test_shipped_mise_check_task_per_archetype) | unit | `cargo nextest run --no-tests=fail --bin ude test_shipped_mise_check_task_per_archetype test_managed_templates_render_strict` | ✅ src/template/mod.rs | ✅ green |
| 04-05-02 | 05 | 4 | TMPL-01 | T-04-13 | AGENTS template prose only from `[vars]`; renders under Strict with empty vars (test_shipped_agents_template_vars) | unit | `cargo nextest run --no-tests=fail --bin ude test_shipped_agents_template_vars test_managed_templates_render_strict` | ✅ src/template/mod.rs | ✅ green |
| 04-05-03 | 05 | 4 | TMPL-01 | T-04-13, T-04-14, T-04-15 | Scratch scripts read `GSD_PUBLISH_BASE_REF` / `GSD_PERSONAL_WORKSPACE`; none of the nine D-01/D-02 needles in `templates/` (test_shipped_scripts_parameterized; `--repo` is checked on the empty-vars render only, since the vars-guarded `gh pr create` sentence stays in source) | unit | `cargo nextest run --no-tests=fail --bin ude test_shipped_scripts_parameterized test_shipped_agents_template_vars test_shipped_mise_check_task_per_archetype` | ✅ src/template/mod.rs | ✅ green |
| 04-06-01 | 06 | 5 | TMPL-01 | T-04-16 | Corpus scan over both template trees, hidden files included, finds no personal reference (test_no_personal_references_in_template_corpus, test_r11_templates_corpus_zero_hits) | unit | `cargo nextest run --no-tests=fail --bin ude test_no_personal_references_in_template_corpus test_r11_templates_corpus_zero_hits && bash -n template/scratch/ci-mac.sh` | ✅ src/sanitizer/entropy.rs | ✅ green |
| 04-06-02 | 06 | 5 | TMPL-01 | T-04-17 | Legacy `template/` mirror cannot drift from shipped files (test_legacy_template_mirror_matches_shipped) | unit | `cargo nextest run --no-tests=fail --bin ude test_legacy_template_mirror_matches_shipped test_shipped_` | ✅ src/template/mod.rs | ✅ green |
| 04-07-01 | 07 | 5 | TMPL-02 | T-04-18, T-04-19, T-04-21 | Unrecorded, uncommitted, differing file is backed up to `.ude-<stamp>.bak` before the write; identical gets none; collisions get `-1`, `-2` (test_init_backs_up_modified_unrecorded_file, test_utc_backup_stamp_rows, test_create_backup_never_overwrites) | unit+e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_init_backs_up_modified_unrecorded_file test_init_writes_template_over_uncommitted_file_when_template_exists && cargo nextest run --no-tests=fail --bin ude test_utc_backup_stamp_rows test_create_backup_never_overwrites` | ✅ src/init.rs, src/main.rs, tests/e2e_lifecycle.rs | ✅ green |
| 04-07-02 | 07 | 5 | TMPL-02 | T-04-20 | Every pre-flight failure, including a failed backup, exits 2 with `snapshot_tree` unchanged; no `--force`; recorded file gets no backup (test_init_preflight_failure_writes_nothing rows a-c, test_init_refuses_unreadable_gitignore, test_init_refuses_unreadable_committed_file_without_template, test_init_has_no_force_flag, test_reinit_recorded_file_gets_no_backup) | e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_init_preflight_failure_writes_nothing test_init_refuses_unreadable_gitignore test_init_refuses_unreadable_committed_file_without_template test_init_has_no_force_flag test_reinit_recorded_file_gets_no_backup test_init_backs_up_modified_unrecorded_file` | ✅ src/main.rs, tests/e2e_lifecycle.rs; src/init.rs from 04-07-01 | ✅ green |
| 04-07-03 | 07 | 5 | TMPL-02 | T-04-20 | plan_init classifies every path and writes nothing (test_plan_init_classifies_paths); all test_init_ / test_reinit_ pass | unit+e2e | `cargo nextest run --no-tests=fail --bin ude test_plan_init_classifies_paths && cargo nextest run --no-tests=fail --test e2e_lifecycle test_init_ test_reinit_` | ✅ tests/e2e_lifecycle.rs; src/init.rs from 04-07-01 | ✅ green |
| 04-08-01 | 08 | 6 | TMPL-02 | T-04-22 | Re-init never stages an uncommitted hook edit (test_reinit_does_not_stage_hook_edit) | e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_reinit_does_not_stage_hook_edit` | ✅ src/main.rs, tests/e2e_lifecycle.rs; src/init.rs from 04-07-01 | ✅ green |
| 04-08-02 | 08 | 6 | TMPL-02 | T-04-23 | `--type` change lists affected files, points at pull, exits 1 (test_reinit_type_change_exits_1, test_type_change_lists_only_changed_renders) | unit+e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_reinit_type_change_exits_1 && cargo nextest run --no-tests=fail --bin ude test_type_change_lists_only_changed_renders` | ✅ src/main.rs, tests/e2e_lifecycle.rs; src/init.rs from 04-07-01 | ✅ green |
| 04-08-03 | 08 | 6 | TMPL-02 | T-04-24 | Re-init restores a managed hook's exec bit without touching content or index (test_reinit_restores_hook_exec_bit) | e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_reinit_restores_hook_exec_bit test_reinit_does_not_stage_hook_edit test_reinit_type_change_exits_1 test_init_ test_reinit_` | ✅ tests/e2e_lifecycle.rs; src/init.rs from 04-07-01 | ✅ green |
| 04-09-01 | 09 | 7 | TMPL-02 | T-04-25 | Push skips init-kept overrides (exit 1) and still publishes an ordinary edit (test_push_skips_init_kept_override, test_init_keeps_uncommitted_gitignore_when_template_is_absent, test_project_overrides_roundtrip) | unit+e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_push_skips_init_kept_override test_init_keeps_uncommitted_gitignore_when_template_is_absent && cargo nextest run --no-tests=fail --bin ude test_project_overrides_roundtrip` | ✅ src/sync/state.rs, src/sync/mod.rs, src/main.rs, tests/e2e_lifecycle.rs; src/init.rs from 04-07-01 | ✅ green |
| 04-09-02 | 09 | 7 | TMPL-02 | T-04-26 | Operator chooses state version (v3 or v2-additive) and acknowledges the pre-phase kept-file limitation shown in the checkpoint context | manual gate | — (checkpoint:decision, blocking) | N/A | ✅ operator decision 2026-12-12: v3 (limitation shown with the decision; no separate acknowledgement given) |
| 04-09-03 | 09 | 7 | TMPL-02 | T-04-26, T-04-27 | Chosen version handling (test_state_v2_loads_as_v3 or test_state_v2_carries_overrides, state::); pull merges into overrides (test_pull_merges_into_kept_override) | unit+e2e | `cargo nextest run --no-tests=fail --bin ude state:: && cargo nextest run --no-tests=fail --test e2e_lifecycle test_pull_merges_into_kept_override test_push_skips_init_kept_override` | ✅ src/sync/state.rs, tests/e2e_lifecycle.rs | ✅ green |
| 04-10-01 | 10 | 8 | TMPL-02, TMPL-04 | T-04-29 | With `central_repo`, init renders from the same remote cache and lock as sync, so status reads In Sync (test_init_uses_central_repo_template_root) | e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_init_uses_central_repo_template_root` | ✅ src/main.rs, tests/e2e_lifecycle.rs; src/init.rs from 04-07-01 | ✅ green |
| 04-10-02 | 10 | 8 | TMPL-02, TMPL-04 | T-04-28, T-04-30 | Remote fetch failure exits 2 before any write, URL redacted (test_init_central_repo_fetch_failure_writes_nothing, test_manifest_precedence_cli_project_global) | e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_init_central_repo_fetch_failure_writes_nothing test_init_uses_central_repo_template_root test_manifest_precedence_cli_project_global` | ✅ src/main.rs, tests/e2e_lifecycle.rs | ✅ green |
| 04-11-01 | 11 | 9 | TMPL-02 | T-04-32, T-04-34 | Fresh clone init marks nothing equal to the render; clone push publishes; source templates/ unchanged (test_clone_init_edit_push_publishes) | e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_clone_init_edit_push_publishes test_first_init_on_fresh_clone_keeps_committed_edits test_push_skips_init_kept_override` | src/init.rs, tests/e2e_lifecycle.rs (new test) | ✅ green |
| 04-11-02 | 11 | 9 | TMPL-02 | T-04-32, T-04-33 | Kept .gitignore marked only when it differs; differing committed file still marked in a clone (test_kept_differs_rows, test_plan_init_marks_only_differing_gitignore, test_fresh_clone_marks_only_differing_committed_files) | unit+e2e | `cargo nextest run --no-tests=fail --bin ude test_kept_differs_rows test_plan_init_marks_only_differing_gitignore test_plan_init_classifies_paths && cargo nextest run --no-tests=fail --test e2e_lifecycle test_fresh_clone_marks_only_differing_committed_files test_clone_init_edit_push_publishes test_init_keeps_uncommitted_gitignore_when_template_is_absent test_pull_merges_into_kept_override test_push_skips_init_kept_override` | src/init.rs, tests/e2e_lifecycle.rs (new tests) | ✅ green |
| 04-12-01 | 12 | 10 | TMPL-01 | T-04-35 | Every rendered AGENTS.md and the legacy mirror point at .agents/AGENTS.local.md; push gate unchanged (test_shipped_agents_template_points_at_local_rules) | unit | `cargo nextest run --no-tests=fail --bin ude test_shipped_agents_template_points_at_local_rules test_legacy_template_mirror_matches_shipped test_shipped_agents_template_vars test_no_personal_references_in_template_corpus test_managed_templates_render_strict` | src/template/mod.rs (new test) | ✅ green |
| 04-12-02 | 12 | 10 | TMPL-01 | T-04-36, T-04-37 | refs/remotes base ref fetches and hints correctly; other shapes refused before acting; mirrors byte-identical; legacy ci-mac.sh normalizes too (test_publish_boundary_base_ref_rows, test_new_worktree_fetches_remote_tracking_base_ref, test_legacy_ci_mac_normalizes_base_ref) | unit | `cargo nextest run --no-tests=fail --bin ude test_publish_boundary_base_ref_rows test_new_worktree_fetches_remote_tracking_base_ref test_legacy_ci_mac_normalizes_base_ref test_shipped_scripts_parameterized test_legacy_template_mirror_matches_shipped && bash -n templates/projects/agents/scratch/new-worktree.sh && bash -n templates/projects/agents/scratch/check-publish-boundary.sh && bash -n template/scratch/ci-mac.sh && cmp templates/projects/agents/scratch/new-worktree.sh template/scratch/new-worktree.sh && cmp templates/projects/agents/scratch/check-publish-boundary.sh template/scratch/check-publish-boundary.sh` | src/template/mod.rs (new tests) | ✅ green |
| 04-13-01 | 13 | 11 | TMPL-02 | T-04-38, T-04-40 | Stale clone mark clears at pull once In Sync; next edit publishes (test_stale_clone_override_clears_after_pull) | e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_stale_clone_override_clears_after_pull test_pull_merges_into_kept_override test_clone_init_edit_push_publishes` | tests/e2e_lifecycle.rs (new test) | ✅ green |
| 04-13-02 | 13 | 11 | TMPL-02 | T-04-38, T-04-39 | Pull clears only for In Sync / Upstream Modified; remove_file drops the mark (test_pull_clears_override_rows, test_remove_file_drops_override) | unit | `cargo nextest run --no-tests=fail --bin ude test_pull_clears_override_rows test_remove_file_drops_override state::` | src/sync/mod.rs, src/sync/state.rs (new tests) | ✅ green |
| 04-13-03 | 13 | 11 | TMPL-02 | T-04-38, T-04-39 | Re-init clears the mark of a recorded file matching the render, keeps others (test_plan_init_clears_matching_override, test_reinit_clears_override_once_file_matches) | unit+e2e | `cargo nextest run --no-tests=fail --bin ude test_plan_init_clears_matching_override test_plan_init_classifies_paths test_plan_init_marks_only_differing_gitignore && cargo nextest run --no-tests=fail --test e2e_lifecycle test_reinit_clears_override_once_file_matches test_stale_clone_override_clears_after_pull test_init_ test_reinit_` | src/init.rs, tests/e2e_lifecycle.rs (new tests) | ✅ green |
| 04-14-01 | 14 | 12 | TMPL-02 | T-04-41 | ude sync resolve --project-only / --publish round trip; push honours both (test_resolve_marks_and_unmarks_project_only) | e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_resolve_marks_and_unmarks_project_only test_push_skips_init_kept_override test_init_keeps_uncommitted_gitignore_when_template_is_absent` | tests/e2e_lifecycle.rs (new test) | ✅ green |
| 04-14-02 | 14 | 12 | TMPL-02 | T-04-41, T-04-43 | Mark flags refuse bad input (exit 2), are idempotent, keep open conflicts (test_resolve_set_project_override_rows, test_resolve_project_only_edge_rows, test_resolve_keeps_conflict_with_mark_flags) | unit+e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_resolve_project_only_edge_rows test_resolve_keeps_conflict_with_mark_flags test_resolve_marks_and_unmarks_project_only test_sync_resolve_end_to_end && cargo nextest run --no-tests=fail --bin ude test_resolve` | src/sync/mod.rs, tests/e2e_lifecycle.rs (new tests) | ✅ green |
| 04-14-03 | 14 | 12 | TMPL-02 | T-04-42, T-04-47 | A stale clone alone takes the shared template (.bak kept), the mark clears, its edit publishes on top of the newer template; push lists the take-template route before --publish; symlinked file or parent, `../x`, unreachable store and untracked path exit 2 with nothing written (test_stale_clone_takes_template_alone, test_take_template_rows, test_resolve_take_template_rows) | unit+e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_stale_clone_takes_template_alone test_take_template_rows test_stale_clone_override_clears_after_pull test_resolve_marks_and_unmarks_project_only && cargo nextest run --no-tests=fail --bin ude test_resolve test_pull_` | src/sync/mod.rs, tests/e2e_lifecycle.rs (new tests) | ✅ green |
| 04-15-01 | 15 | 13 | TMPL-02 | T-04-46 | Status and pull say "not published" for a marked file and list the take-template route before --publish; never ready to push / push to propagate (test_status_never_says_ready_to_push_for_override, test_pull_advice_honours_override) | e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_status_never_says_ready_to_push_for_override test_pull_advice_honours_override test_sync_status_exit_code_follows_drift` | tests/e2e_lifecycle.rs (new tests) | ✅ green |
| 04-15-02 | 15 | 13 | TMPL-02 | T-04-44, T-04-45 | Marked AGENTS.md never reaches the loopback TypeSafe endpoint and cannot stop the push; unmarked controls do (test_typesafe_skips_project_only_agent_rules) | e2e | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_typesafe_skips_project_only_agent_rules test_typesafe_policy_shift_and_force test_typesafe_never_sends_unscanned_or_unpublishable_text` | tests/e2e_lifecycle.rs (new test) | ✅ green |
| 04-15-03 | 15 | 13 | TMPL-02 | — | SPECIFICATION documents ude sync resolve (three flags), D-25/26/27/28, the stale-clone and pre-v3 routes, the drift exit; IN-02 sentence removed | doc gate | `rg -qF 'ude sync resolve <file> [--project-only \| --publish \| --take-template]' docs/SPECIFICATION.md && rg -qF 'ude sync resolve <file> --project-only' docs/SPECIFICATION.md && rg -qF '#### `ude sync resolve`' docs/SPECIFICATION.md && rg -qF 'never sent to TypeSafe' docs/SPECIFICATION.md && rg -qF 'still counts as drift' docs/SPECIFICATION.md && ! rg -q 'never replaces the override' docs/SPECIFICATION.md && ! rg -qF 'Known limitation' docs/SPECIFICATION.md` | docs/SPECIFICATION.md | ✅ green |

Notes:
- The D-05 negative control (04-05-01) is proven on the generated tasks: the node render of the shipped `mise.toml.jinja` through `TemplateContext::build`. That is the reading recorded in 04-05 Phase notes, which also lists making `scripts/check-in-container.sh` archetype-aware as a deferred follow-up.
- 04-04-02 and 04-09-02 are blocking human checkpoints, not automated checks.
- 04-11..04-15 are gap-closure plans (D-25..D-31, 2026-12-12), run in order (waves 9-13) because they share one checkout and the clone e2e tests snapshot `templates/`. The build-time template fallback (issue #16) is out of scope; the clone e2e tests assert instead that the source checkout's `templates/` is byte-unchanged.
- 04-15 keeps `ude sync status` at exit 1 for a differing project-only override and documents it; whether a deliberate override should be informational is an open operator question.

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [x] TemplateContext test helpers gain the `vars` field (`alice_ctx()`, struct literals in src/sanitizer/mod.rs and src/sync/mod.rs tests)
- [x] e2e helper writing project + global config under a temp `XDG_CONFIG_HOME` (set via `cmd.env`, never by printing env)
- [x] e2e helper for a bare local remote with custom `templates/` (IN-04, auto_pr)

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Resolution |
|----------|-------------|------------|------------|
| Dependency legitimacy before adding a crate (04-04-02) | TMPL-04 | blocking human checkpoint | Operator chose globset 0.4.22 instead of glob 0.3.4 on 2026-12-12; `cargo deny check`, `cargo machete` and `mise run supply-chain` exit 0 with it added |
| State version decision (04-09-02) | TMPL-02 | blocking human decision | Operator chose v3 on 2026-12-12 |

All other phase behaviors have automated verification.

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies
- [x] Sampling continuity: no 3 consecutive tasks without automated verify
- [x] Wave 0 covers all MISSING references
- [x] No watch-mode flags
- [x] Feedback latency < 30s
- [x] `nyquist_compliant: true` set in frontmatter

**Approval:** validated 2026-12-12 by /gsd-validate-phase 04 (no gaps: 28 automated rows green in targeted nextest batches, 2 operator checkpoints resolved; `mise run supply-chain` exit 0)

**Gap round (04-11..04-15):** 13 rows green 2026-12-12. Twelve row commands exit 0; row 04-15-03 (doc gate) checked condition by condition. Full suite at the last code commit: cargo nextest 789 passed, 1 skipped.

## Validation Audit 2026-12-12

| Metric | Count |
|---|---|
| Gaps found | 0 |
| Resolved | 0 |
| Escalated | 0 |
