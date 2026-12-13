---
phase: "04"
slug: "templates-archetypes-manifest-decoupling"
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
created: "2026-12-12"
---

# Phase 04 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| user config file → ude | `.ude.toml` and `~/.config/ude/config.toml` are user-edited input that decides the remote, branch and publish policy | see plan threat models |
| ude → terminal | diagnostics may be pasted into issues or logs | see plan threat models |
| user config → render context | `[vars]` values from `.ude.toml` and the global config flow into rendered project files | see plan threat models |
| project → shared template store | push publishes local edits upstream after parameterizing home paths | see plan threat models |
| shared template store → ude | templates come from the central repo or the local template root and may contain mistakes or hostile text | see plan threat models |
| ude → terminal / CI logs | render diagnostics are printed and may be captured | see plan threat models |
| user config → sync policy | `auto_pr` and `exclude` decide whether and what sync publishes | see plan threat models |
| crates.io → build | a new dependency's code (including any `build.rs`) runs at build time | see plan threat models |
| template store → every initialized project | shipped files are copied into users' repositories and run as hooks and tasks | see plan threat models |
| repository → public template consumers | both template trees are published with the repository | see plan threat models |
| user's working tree → init | init reads and replaces files the user may have edited | see plan threat models |
| template root → init | templates may be missing or fail to render | see plan threat models |
| init → git index | init runs git commands inside the user's repository | see plan threat models |
| one project → shared template store | push publishes local files as templates for every project | see plan threat models |
| state file → older/newer ude binaries | `.ude/state.json` is read by whatever ude version runs in the project | see plan threat models |
| remote template repository → init | init now fetches and renders from the configured remote | see plan threat models |
| ude → terminal | error lines include the remote URL | see plan threat models |

---

## Threat Register

Built from the `<threat_model>` blocks of 04-01..04-10-PLAN.md (41 rows, 32 distinct IDs; T-04-SC appears once per plan). Status from the gsd-security-auditor run at e42e43a (ASVS L1, block_on high): 41/41 closed.

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-04-01 (04-01) | Information disclosure | describe_toml_error | medium | mitigate | Diagnostics use `message()` with every quoted or backticked value cut by `redact_toml_message`, plus a span-derived line, never toml's Display, which echoes the offending source line; a token pasted as the value of a mistyped or wrong-typed key, a non-string `[vars]` value or a bad enum variant stays out of the output, and only key names remain (D-20); test_manifest_diagnostic_omits_source_line sentinel rows with its Display and raw-`message()` negative controls | closed |
| T-04-02 (04-01) | Tampering | load_effective_config callers | high | mitigate | Invalid config exits 2 in init and every sync action before any write or remote access instead of falling back to defaults (a silently lost `exclude` or `central_repo` would change what is published); e2e rows for every action and `snapshot_tree` for init | closed |
| T-04-03 (04-01) | Denial of service | global config layer | low | accept | A malformed global file blocks every command; this is the intended loud failure (D-20) and the message names the file to fix | closed (accepted) |
| T-04-31 (04-01) | Tampering | e2e harness `ude_command` | medium | mitigate | Once init and sync load the global layer, a bare e2e run would read the host's `~/.config/ude/config.toml`, so a host `central_repo` or `exclude` would change what a test fetches, compares or publishes; `ude_command` defaults XDG_CONFIG_HOME to the uncreated per-process `ude_default_config_home()`, and test_ude_command_isolates_global_config proves the HOME-derived location is ignored, with a temp-root control and an env_remove failing control | closed |
| T-04-SC (04-01) | Tampering | npm/pip/cargo installs | high | accept | No package is added in this plan (toml and serde are already in Cargo.lock) | closed (accepted) |
| T-04-04 (04-02) | Information disclosure | push_updates gate 3 | high | mitigate | Gate 3 and the scan use the same context home, so the pusher's real home path is parameterized consistently; test_push_scan_uses_argument_home | closed |
| T-04-05 (04-02) | Spoofing | vars namespace | medium | mitigate | User values live only under `vars.`, so a `[vars]` key cannot shadow `user_home` or `project_name` (test_template_vars_namespace_isolated) | closed |
| T-04-06 (04-02) | Information disclosure | vars publication | medium | mitigate | Vars only render outward; push reverse-maps only home and XDG roots, and the render-back gate (Phase 2) refuses a publish whose re-render differs; plan 04-05's shipped templates reference vars only behind guards; test_push_never_publishes_vars_values pins it with a sentinel value and a no-vars control project | closed |
| T-04-SC (04-02) | Tampering | npm/pip/cargo installs | high | accept | No package is added in this plan | closed (accepted) |
| T-04-07 (04-03) | Information disclosure | RenderFailure::describe | high | mitigate | Only the fixed category, the line and a gated name leave the renderer; the name must be a plain identifier of at most 64 characters, an undeclared variable, and clean under `scan_bytes`; test_render_failure_variable_name_rows (secret-shaped row with its precondition) and the e2e sentinel check | closed |
| T-04-08 (04-03) | Tampering | scan raw-text fallback | medium | mitigate | A failed render now exits 2 instead of comparing against raw template text, which could mark a file In Sync or publishable on the wrong basis (D-15); test_status_render_failure_exits_2_naming_variable | closed |
| T-04-09 (04-03) | Information disclosure | absolute template paths in errors | low | mitigate | Messages use the shared `projects/...` path, not the cache path under the user's home (test_pull_render_failure_names_shared_template) | closed |
| T-04-SC (04-03) | Tampering | npm/pip/cargo installs | high | accept | No package is added in this plan (minijinja is already locked at 2.24.0) | closed (accepted) |
| T-04-10 (04-04) | Tampering | auto_pr fold | medium | mitigate | `auto_pr` is folded into `pr` before the remote guard, so it can only make a push more conservative (PR instead of direct), never skip the refusal; test_auto_pr_plain_push_requires_remote | closed |
| T-04-11 (04-04) | Tampering | exclude patterns | medium | mitigate | Invalid patterns exit 2 per file instead of being dropped; matching uses explicit case-sensitive options with `require_literal_separator` so a pattern cannot match more than the user wrote; test_scan_applies_exclude rows | closed |
| T-04-12 (04-04) | Information disclosure | pattern error text | low | mitigate | A compile error names the file, `sync.exclude`, the index and glob's fixed message, not the pattern text; a wrong-typed `exclude` (a string, or a non-string entry) fails plan 04-01's per-layer validation, whose message goes through `redact_toml_message`, so neither path prints the configured value; test_manifest_rejects_invalid_exclude sentinel rows | closed |
| T-04-SC (04-04) | Tampering | cargo install of glob 0.3.4 | high | mitigate | Package Legitimacy Audit row (OK, [ASSUMED] by provenance) plus the blocking human checkpoint in Task 2 before the dependency is added; `cargo deny check` and `mise run supply-chain` gate the result | closed |
| T-04-13 (04-05) | Information disclosure | shipped templates | medium | mitigate | Personal identity, home paths and private file links are removed and repository prose comes only from user `[vars]`; test_shipped_agents_template_vars and the `templates/` content scan in test_shipped_scripts_parameterized | closed |
| T-04-14 (04-05) | Tampering | scratch/new-worktree.sh base ref | low | mitigate | The base ref comes from one documented variable with a neutral default shared with the publish-boundary hook, so the worktree base and the push guard agree | closed |
| T-04-15 (04-05) | Denial of service | sync-personal-env.sh | low | accept | An unset `GSD_PERSONAL_WORKSPACE` now fails `mise run sync:env` loudly (D-05); the generated pre-push hook already tolerates its failure | closed (accepted) |
| T-04-SC (04-05) | Tampering | npm/pip/cargo installs | high | accept | No package is added in this plan | closed (accepted) |
| T-04-16 (04-06) | Information disclosure | template/ legacy tree | medium | mitigate | The legacy copies are cleaned and test_no_personal_references_in_template_corpus scans both trees, hidden files included, with a file-count floor and a needle negative control | closed |
| T-04-17 (04-06) | Repudiation | template mirror drift | low | mitigate | test_legacy_template_mirror_matches_shipped fails when the shipped and legacy copies diverge | closed |
| T-04-SC (04-06) | Tampering | npm/pip/cargo installs | high | accept | No package is added in this plan | closed (accepted) |
| T-04-18 (04-07) | Tampering | init overwrite | high | mitigate | Unrecorded, uncommitted, differing files are copied to a `create_new` backup before the staged write; recorded files are never written (test_init_backs_up_modified_unrecorded_file, test_reinit_recorded_file_gets_no_backup) | closed |
| T-04-19 (04-07) | Tampering | backup path | medium | mitigate | Backup targets pass `refuse_symlink_under` in the pre-flight and are opened with `create_new`, so a planted symlink or existing file is never followed or clobbered (test_create_backup_never_overwrites) | closed |
| T-04-20 (04-07) | Denial of service | partial init | medium | mitigate | All reads, renders and refusals run before the first write, and backups are made before any directory is created; a failure, including a failed backup, leaves the tree byte-identical (test_init_preflight_failure_writes_nothing with its failing-backup row, and the extended refusal tests) | closed |
| T-04-21 (04-07) | Information disclosure | backups published | low | mitigate | `*.ude-*.bak` is ignored by the shipped `.gitignore` and never in `MANAGED_FILES` (D-09) | closed |
| T-04-SC (04-07) | Tampering | npm/pip/cargo installs | high | accept | No package is added in this plan (the timestamp is hand-rolled, no chrono/time crate) | closed (accepted) |
| T-04-22 (04-08) | Tampering | register_init_git_config | high | mitigate | `update-index` only for hooks written in this run, so a user's uncommitted hook edit never reaches the index (test_reinit_does_not_stage_hook_edit with its `100755` control) | closed |
| T-04-23 (04-08) | Repudiation | silent type change | medium | mitigate | A type change exits 1 and lists the files that change, instead of reporting success while files keep the old type (test_reinit_type_change_exits_1) | closed |
| T-04-24 (04-08) | Elevation of privilege | exec-bit restore | low | mitigate | Only the three managed hooks, only when the owner bit is missing, using `file_mode_for`, which never widens access beyond the read classes (test_reinit_restores_hook_exec_bit control on `mise.toml`) | closed |
| T-04-SC (04-08) | Tampering | npm/pip/cargo installs | high | accept | No package is added in this plan | closed (accepted) |
| T-04-25 (04-09) | Tampering | push of kept files | high | mitigate | Init marks kept files as project-only overrides and push skips them with exit 1, so one project's custom file never becomes everyone's template (test_push_skips_init_kept_override, template-absent push step) | closed |
| T-04-26 (04-09) | Tampering | override markers lost by an older binary | medium | mitigate | Human decision at Task 2; the recommended version 3 makes older binaries refuse the file instead of dropping the markers (Phase 1 D-07 forward guard; test_load_future_version_errors) | closed |
| T-04-27 (04-09) | Denial of service | state version bump | low | accept | With version 3 an older binary refuses the project until upgraded; the message names the fix ("upgrade ude") | closed (accepted) |
| T-04-SC (04-09) | Tampering | npm/pip/cargo installs | high | accept | No package is added in this plan | closed (accepted) |
| T-04-28 (04-10) | Information disclosure | remote URL in init errors | medium | mitigate | Init reuses `try_open_sync_templates`, whose messages pass the URL through `process::redact_userinfo` exactly as sync does | closed |
| T-04-29 (04-10) | Tampering | concurrent init and sync on one cache | medium | mitigate | Init holds the `RemoteCache` lock for its whole run, the same advisory lock sync uses | closed |
| T-04-30 (04-10) | Denial of service | unreachable remote | low | accept | Init exits 2 before any write when the remote cannot be fetched (D-24); the user can fix the URL or remove `central_repo` | closed (accepted) |
| T-04-SC (04-10) | Tampering | npm/pip/cargo installs | high | accept | No package is added in this plan | closed (accepted) |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

---

## Verification Evidence

### Threat Verification
| Threat ID | Category | Severity | Disposition | Status | Evidence |
|---|---|---|---|---|---|
| T-04-01 | I | medium | mitigate | CLOSED | `describe_toml_error` builds its text from `message()` and `span()`, run through `redact_toml_message` (src/manifest/mod.rs:259-274, 296-306). Both parse sites use it (233, 241), and the merge error is fixed text (333). `test_manifest_diagnostic_omits_source_line` passes, including its Display and raw-`message()` negative controls. |
| T-04-02 | T | high | mitigate | CLOSED | Init loads the config before any write and exits 2 on error (src/main.rs:213-221). Sync does the same before every action, including offline resolve, and before any remote open (476-483); a bad exclude also exits 2 (485-491). `test_manifest_invalid_fails_every_sync_action` (status, pull, push, resolve) and `test_manifest_invalid_init_writes_nothing` (`snapshot_tree` on the project layer and the global layer) pass. |
| T-04-03 | D | low | accept | CLOSED (accepted) | Rationale checked: a bad global file exits 2 and the message names `ude/config.toml` (tests/e2e_lifecycle.rs:10724-10725). |
| T-04-31 | T | medium | mitigate | CLOSED | `ude_command` sets `XDG_CONFIG_HOME` to `ude_default_config_home()` (tests/e2e_lifecycle.rs:36-44, 54-56). No other `Command::new` in the file starts ude; the others start ssh-keygen, sh and a git shim. `test_ude_command_isolates_global_config` passes with its temp-root control and `env_remove` failing control. |
| T-04-04 | I | high | mitigate | CLOSED | `push_updates` takes one `ctx`: the scan uses `Some(ctx)` (src/sync/mod.rs:2272-2283), and gate 3's `publish_bytes` gets that same `ctx.user_home` (2438-2443, `parameterize_paths` at 2212-2216). `test_push_scan_uses_argument_home` passes. |
| T-04-05 | S | medium | mitigate | CLOSED | `TemplateContext.vars` is its own field, so user values exist only as `vars.*` (src/template/mod.rs:30-33). `test_template_vars_namespace_isolated` passes. |
| T-04-06 | I | medium | mitigate | CLOSED | Push maps back only home and XDG config (sync/mod.rs:2212-2216), and the render-back gate is in place (1166-1176). `test_push_never_publishes_vars_values` passes with its sentinel and its no-vars control. |
| T-04-07 | I | high | mitigate | CLOSED | `render_str_checked` passes on only `kind()`, `line()` and a gated name (template/mod.rs:329-352). The gate requires a plain identifier of at most 64 characters, an undeclared variable, and a clean `scan_bytes` result (260-289). `render_str`, which uses the engine's Display text, compiles only under `cfg(test)` (314). `test_render_failure_variable_name_rows` (secret-shaped row with its precondition) and the e2e sentinel check pass. |
| T-04-08 | T | medium | mitigate | CLOSED | A failed render makes the scan return Err (sync/mod.rs:1391-1401), and status exits 2 (main.rs:532-538). `test_status_render_failure_exits_2_naming_variable` passes. |
| T-04-09 | I | low | mitigate | CLOSED | Render-failure messages use `shared_template_display` / `shared_template_path` (sync/mod.rs:4838, 1397, 1927; main.rs:1528, 1865-1874). `test_pull_render_failure_names_shared_template` passes. |
| T-04-10 | T | medium | mitigate | CLOSED | `let pr = pr_flag \|\| cfg.sync.auto_pr` runs before `missing_proposal_remote(pr, …)` (main.rs:789-790). `test_auto_pr_plain_push_requires_remote` passes. |
| T-04-11 | T | medium | mitigate | CLOSED | `compile_exclude` sets every option explicitly, including `case_insensitive(false)` and `literal_separator(true)` (manifest/mod.rs:109-118). Patterns are checked per layer (234-237). The scan filter is at sync/mod.rs:1006, 1369. `test_scan_applies_exclude` passes. globset replaced glob by operator decision. |
| T-04-12 | I | low | mitigate | CLOSED | `exclude_error_reason` returns fixed strings (manifest/mod.rs:123-135), and messages name only `sync.exclude[i]` (86-100). `test_manifest_rejects_invalid_exclude` (sentinel rows plus a `[q-b]` row) and `test_exclude_error_reasons` pass. |
| T-04-SC (04-04) | T | high | mitigate | CLOSED | The operator checkpoint chose globset 0.4.22 (04-04-SUMMARY "Decisions Made"; 04-VALIDATION row 04-04-02). RESEARCH's legitimacy table has a globset OK row. I confirmed that the registry sources of globset-0.4.22 and bstr-1.14.0 contain no `build.rs`. Cargo.toml:20 and Cargo.lock:322 match. `cargo deny check` exit 0. |
| T-04-13 | I | medium | mitigate | CLOSED | `test_shipped_agents_template_vars` and `test_shipped_scripts_parameterized` pass; the second walks all of `templates/`, hidden files included. My own `rg --hidden` for personal needles over `templates/` and `template/` found nothing. |
| T-04-14 | T | low | mitigate | CLOSED | Both scripts read `${GSD_PUBLISH_BASE_REF:-origin/main}` (templates/projects/agents/scratch/new-worktree.sh:18, check-publish-boundary.sh:5), documented in agents.md.jinja:21,34. The test checks both. |
| T-04-15 | D | low | accept | CLOSED (accepted) | Rationale checked: the script exits 1 naming the variable (sync-personal-env.sh:12-16). See note 1. |
| T-04-16 | I | medium | mitigate | CLOSED | `template_corpus_files` walks both trees, hidden files included (sanitizer/entropy.rs:378-390). `test_no_personal_references_in_template_corpus` passes (floor of 30 files, needle negative control). |
| T-04-17 | R | low | mitigate | CLOSED | `test_legacy_template_mirror_matches_shipped` passes: byte-identical mirror plus the empty-vars AGENTS render, with a negative control (template/mod.rs:963-1033). |
| T-04-18 | T | high | mitigate | CLOSED | Recorded files are skipped (init.rs:411-414). Unrecorded, uncommitted files that differ become BackupThenWrite (481-488). Backups are made before any staged write (648-660). `test_init_backs_up_modified_unrecorded_file` and `test_reinit_recorded_file_gets_no_backup` pass. |
| T-04-19 | T | medium | mitigate | CLOSED | The pre-flight runs `refuse_symlink_under` over backup targets (init.rs:386-402). `create_backup` repeats that check per candidate name and opens with `create_new` (125, 135). `test_create_backup_never_overwrites` passes. |
| T-04-20 | D | medium | mitigate | CLOSED | `plan_init` makes no writes. Apply makes backups, then directories, then writes, and `roll_back` runs on failure (init.rs:630-695). `test_init_preflight_failure_writes_nothing` passes, including the failing-backup row (c). |
| T-04-21 | I | low | mitigate | CLOSED | `*.ude-*.bak` is in templates/projects/generic/gitignore.repo:33. No `.bak` entry is in `MANAGED_FILES` (sync/mod.rs:528-540). See note 4. |
| T-04-22 | T | high | mitigate | CLOSED | `register_init_git_config` runs `update-index` only for `written_hooks` (main.rs:1988-2004). `written_hooks` lists only Write or BackupThenWrite hooks (init.rs:252-264). `test_reinit_does_not_stage_hook_edit` passes. |
| T-04-23 | R | medium | mitigate | CLOSED | A type change exits `EXIT_DRIFT` (1) and lists the files that change (main.rs:453-466). `test_reinit_type_change_exits_1` passes. |
| T-04-24 | E | low | mitigate | CLOSED | `restore_exec` covers only managed hooks that were not written and lack the owner exec bit (init.rs:539-553). It sets the mode through `file_mode_for` (700-714; staging.rs:62-72). `test_reinit_restores_hook_exec_bit` and `test_file_mode_for` pass. |
| T-04-25 | T | high | mitigate | CLOSED | Init marks kept files (init.rs:586-593 → state.rs:343). Push skips them (sync/mod.rs:2337-2345), and main reports the skip and exits 1 (main.rs:939-944). `test_push_skips_init_kept_override` and the template-absent push step (`test_init_keeps_uncommitted_gitignore_when_template_is_absent`) pass. See note 3. |
| T-04-26 | T | medium | mitigate | CLOSED | `CURRENT_STATE_VERSION = 3` (state.rs:75), and `v > CURRENT` is refused (163-166). The operator chose v3 (04-VALIDATION row 04-09-02). `test_load_future_version_errors` passes. |
| T-04-27 | D | low | accept | CLOSED (accepted) | Rationale checked: the refusal message ends in "upgrade ude" (state.rs:164). |
| T-04-28 | I | medium | mitigate | CLOSED | Init calls `try_open_sync_templates` (main.rs:292), which redacts the URL (1723). The clone line and the not-a-template line are redacted (sync/mod.rs:1652, 1722), and the stderr excerpt goes through `redact_userinfo` (process.rs:71-81). The `redact-me` row in `test_init_central_repo_fetch_failure_writes_nothing` passes. |
| T-04-29 | T | medium | mitigate | CLOSED | `_remote_cache` is bound at main.rs:288 and lives to the end of the Init arm (468), past `apply_init_plan` (346). `RemoteCache.lock` is an OS file lock (`try_lock`) taken before any checkout operation (sync/mod.rs:564-604, 1645), so the OS releases it on `process::exit`. |
| T-04-30 | D | low | accept | CLOSED (accepted) | Rationale checked: exit 2 with the tree unchanged (`test_init_central_repo_fetch_failure_writes_nothing`). |
| T-04-SC (04-01/02/03/05/06/07/08/09/10) | T | high | accept | CLOSED (accepted) | Rationale checked: during phase 04, only 2a83fe3 (04-04) touched Cargo.toml or Cargo.lock. There is no chrono or time crate (Cargo.toml `[dependencies]`). |

### Gap round (plans 04-11..04-15) — audited 2026-12-12

Scope: T-04-32..T-04-47 and the five per-plan T-04-SC entries. One run of the 22 named tests: `cargo nextest run --workspace --no-fail-fast -E '<the 22 names>'` exit 0, 22 passed. templates/ and template/ unchanged after the run. The auditor wrote no files.

| Threat ID | Category | Severity | Disposition | Status | Evidence |
|-----------|----------|----------|-------------|--------|----------|
| T-04-32 (04-11) | Denial of service | high | mitigate | closed | `kept_differs` marks a kept file only when it differs (src/init.rs:320-324, 443-445, 481-483, 618-620); test_clone_init_edit_push_publishes with the original checkout as control |
| T-04-33 (04-11) | Tampering | high | mitigate | closed | A file with no template still counts as differing and is marked; push gate src/sync/mod.rs:2519-2527; test_fresh_clone_marks_only_differing_committed_files, test_push_skips_init_kept_override, test_init_keeps_uncommitted_gitignore_when_template_is_absent |
| T-04-34 (04-11) | Tampering | medium | mitigate | closed | The clone e2e gives the clone its own store and asserts the source checkout templates/ is byte-identical (tests/e2e_lifecycle.rs:8871-8942); the fallback itself is issue #16 (open, out of scope) |
| T-04-35 (04-12) | Tampering | low | accept | closed (accepted) | Pointer line only; `.local` files read as Overridden and push skips them (sync/mod.rs:2529-2532); AR-04-14 |
| T-04-36 (04-12) | Denial of service | medium | mitigate | closed | new-worktree.sh:18-26 normalizes and checks the shape before the fetch; test_new_worktree_fetches_remote_tracking_base_ref |
| T-04-37 (04-12) | Tampering | medium | mitigate | closed | check-publish-boundary.sh:5-13 exits 1 on a bad shape, values quoted; ci-mac.sh:8-16; test_publish_boundary_base_ref_rows, test_legacy_ci_mac_normalizes_base_ref |
| T-04-38 (04-13) | Tampering | high | mitigate | closed | Pull clears only In Sync and Upstream Modified (sync/mod.rs:2207-2214); re-init clears only on fingerprint equality (init.rs:626-644); test_pull_clears_override_rows, test_plan_init_clears_matching_override |
| T-04-39 (04-13) | Denial of service | medium | mitigate | closed | Marks cleared by pull, re-init and remove_file (state.rs:362-366); test_stale_clone_override_clears_after_pull, test_reinit_clears_override_once_file_matches, test_remove_file_drops_override |
| T-04-40 (04-13) | Tampering | medium | mitigate | closed | Clears live in the staged state, committed after the files (sync/mod.rs:2318-2340); closed on code reading at L1, no failure-injection test |
| T-04-41 (04-14) | Tampering | medium | mitigate | closed | Path and symlink checks run before the local read, which runs before the backup (sync/mod.rs:1669, 1714, 1734, 1751, 4841-4921; init.rs:125-126); test_resolve_set_project_override_rows (f)-(g), test_take_template_rows (f), (h), (i), (j) with (g) as control |
| T-04-42 (04-14) | Tampering | high | mitigate | closed | `override_route_lines` lists the template route first and labels --publish "over it" (main.rs:2047-2062, 1023-1034); test_stale_clone_takes_template_alone |
| T-04-43 (04-14) | Repudiation | low | mitigate | **open (low, below block_on)** | The mark flags never change the conflict record (covered by tests), but with an open conflict `--publish` prints "the next ude sync push publishes your local version" (main.rs:1957-1961) while push skips conflicted files; SPECIFICATION §2.3 says the notice is given. Found by code reading, not run; no test |
| T-04-44 (04-15) | Information disclosure | high | mitigate | closed | Early return before `scan_agent_rule_snapshot` (main.rs:1300-1319); test_typesafe_skips_project_only_agent_rules rows (a), (c), (e): 0 connections |
| T-04-45 (04-15) | Denial of service | medium | mitigate | closed | Same early return; rows (a), (c) assert .gitconfig is published; controls (b), (d) |
| T-04-46 (04-15) | Tampering | high | mitigate | closed | Mark checked first in status and pull hints (main.rs:1597-1600, 641-643); test_status_never_says_ready_to_push_for_override, test_pull_advice_honours_override. Residual wording: see WR-06 below |
| T-04-47 (04-14) | Tampering | medium | mitigate | closed | `create_backup` runs before `stage_write`, uses create_new and never overwrites (sync/mod.rs:1747-1758; init.rs:135-155); test_stale_clone_takes_template_alone, test_take_template_rows (g) |
| T-04-SC (04-11..04-15) | Tampering | high | accept | closed (accepted) | No Cargo.toml, Cargo.lock or other package manifest changed in 7b3a7d8..HEAD; AR-04-15..AR-04-19 |

Earlier threats: none reopened. T-04-25 was narrowed on purpose by D-25 (a kept file equal to the render is no longer marked); its evidence lines above predate the gap round, and the current locations are init.rs:443-445, 481-483, 618-620, sync/mod.rs:2519-2527 and main.rs:1023-1034.

Review findings without a threat id (04-REVIEW.md), auditor's reading:
- **WR-05 — security-relevant, not blocking; proposed T-04-48 (Tampering, medium), not registered: operator decision.** For a kept `.gitignore` with no shared template and no state record, `--take-template` refuses, `--publish` is the only route that works, the next push then creates the shared template from the project's own file, and the mark cannot be set again. The push gates still apply and the user must act explicitly. The publish step is from the reviewer's probe; the auditor did not re-run it.
- **WR-06 — residual of T-04-46, low.** The `--publish` route line and confirmation promise publication for local-only paths and logic templates; push still skips those files, so it fails closed.
- IN-06..IN-10: not security threats.
- Not in the review: `template/scratch/ci-mac.sh:161, 207` put `BASE_REF` into generated remote-script text. Predates this round (850dff6), legacy tree only, the value is the user's own environment; no trust boundary crossed.

### Unregistered Flags
None. No SUMMARY has a `## Threat Flags` section; I checked with grep.

### Auditor notes (non-blocking)

1. T-04-15 rationale is out of date: the shipped pre-push hook never calls `sync:env`; the accepted outage only affects `mise run sync:env` / `push:env`.
2. T-04-09 covers render failures only; template *read* errors at src/main.rs:1855 and 1896 still print the absolute template path.
3. T-04-25: files kept by an init that ran before this phase never get the override marker (04-09-SUMMARY, SPECIFICATION §3.2).
4. T-04-21: a user-kept `.gitignore` does not get the `*.ude-*.bak` rule (04-07-SUMMARY, deferred).
5. `cargo deny` also warns that `serde 1.0.229` is yanked (warning only; exit 0).
6. This is an L1 presence-and-test audit. It does not replace the independent external review required before pushing to `develop`.

---

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-04-01 | T-04-03 (04-01) | A malformed global file blocks every command; this is the intended loud failure (D-20) and the message names the file to fix | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 | 2026-12-12 |
| AR-04-02 | T-04-SC (04-01) | No package is added in this plan (toml and serde are already in Cargo.lock) | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 | 2026-12-12 |
| AR-04-03 | T-04-SC (04-02) | No package is added in this plan | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 | 2026-12-12 |
| AR-04-04 | T-04-SC (04-03) | No package is added in this plan (minijinja is already locked at 2.24.0) | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 | 2026-12-12 |
| AR-04-05 | T-04-15 (04-05) | An unset `GSD_PERSONAL_WORKSPACE` now fails `mise run sync:env` loudly (D-05); the generated pre-push hook already tolerates its failure | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 | 2026-12-12 |
| AR-04-06 | T-04-SC (04-05) | No package is added in this plan | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 | 2026-12-12 |
| AR-04-07 | T-04-SC (04-06) | No package is added in this plan | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 | 2026-12-12 |
| AR-04-08 | T-04-SC (04-07) | No package is added in this plan (the timestamp is hand-rolled, no chrono/time crate) | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 | 2026-12-12 |
| AR-04-09 | T-04-SC (04-08) | No package is added in this plan | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 | 2026-12-12 |
| AR-04-10 | T-04-27 (04-09) | With version 3 an older binary refuses the project until upgraded; the message names the fix ("upgrade ude") | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 | 2026-12-12 |
| AR-04-11 | T-04-SC (04-09) | No package is added in this plan | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 | 2026-12-12 |
| AR-04-12 | T-04-30 (04-10) | Init exits 2 before any write when the remote cannot be fetched (D-24); the user can fix the URL or remove `central_repo` | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 | 2026-12-12 |
| AR-04-13 | T-04-SC (04-10) | No package is added in this plan | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 | 2026-12-12 |
| AR-04-14 | T-04-35 (04-12) | The AGENTS template gains one pointer line to `.agents/AGENTS.local.md`; a `.local` file is never published and the push gate is unchanged | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 (gap round) | 2026-12-12 |
| AR-04-15 | T-04-SC (04-11) | No package is added in this plan | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 (gap round) | 2026-12-12 |
| AR-04-16 | T-04-SC (04-12) | No package is added in this plan | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 (gap round) | 2026-12-12 |
| AR-04-17 | T-04-SC (04-13) | No package is added in this plan | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 (gap round) | 2026-12-12 |
| AR-04-18 | T-04-SC (04-14) | No package is added in this plan | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 (gap round) | 2026-12-12 |
| AR-04-19 | T-04-SC (04-15) | No package is added in this plan | plan-time disposition (gsd-planner, plan checker passed); rationale confirmed in code by gsd-security-auditor 2026-12-12 (gap round) | 2026-12-12 |

*Accepted risks do not resurface in future audit runs.*

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-12 | 41 | 41 | 0 | gsd-security-auditor (opus), /gsd-secure-phase 04 |
| 2026-12-12 (gap round, 04-11..04-15) | 21 (62 cumulative) | 20 (61 cumulative) | 1 low: T-04-43, below block_on high (threats_open stays 0) | gsd-security-auditor (opus), read-only; register updated by the orchestrator |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-12-12; gap round re-verified 2026-12-12 (one low threat, T-04-43, open and non-blocking; WR-05 awaits an operator decision on registration)
