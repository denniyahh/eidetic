---
phase: "03"
slug: "doctor-cli-hardening"
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
# status stays draft: only validate-phase §6 sets validated, after it reconciles this file with what ran.
status: validated
nyquist_compliant: false
wave_0_complete: true
created: "2026-11-20"
---

# Phase 03 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Source: `03-RESEARCH.md` § Validation Architecture, and the `<verify>` blocks of plans 03-01 to 03-10 (revised for review rounds 1, 2 and 3, 03-REVIEWS.md at edf98b9, 4b86b87 and c794116).

---

> Audited at `fc68a3a`. The final saved gate passed 557 unit and 157 integration tests, with one existing ignored test. The map records 35 passing tasks and two partial tasks.

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in test harness run through cargo-nextest 0.9.152; proptest 1.11.0 (Cargo.lock) |
| **Config file** | `.config/nextest.toml` |
| **Quick run command** | `cargo nextest run --bin ude audit:: semantic::` (the crate is binary-only, so `--lib` does not apply) |
| **Full suite command** | `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test && cargo deny check && cargo machete` |
| **Estimated runtime** | not measured at plan time; each task's own nextest filter is the per-commit sample, the full suite is the wave gate |

---

## Sampling Rate

- **After every task commit:** run that task's `<verify>` commands (its nextest filters; nextest exits 4 when a filter matches nothing)
- **After every plan wave:** run the full suite command (each plan's last task already ends with it)
- **Before `/gsd-verify-work`:** full suite green, plus plan 03-07 Task 3: five scoped `cargo mutants` runs over src/audit/ssh.rs, the semantic gate, the audit helpers (failure mappings included), the sync agent-rules binding and the main.rs predicates with no missed mutant, and the coverage record
- **Max feedback latency:** one module's unit filter or the named e2e tests of the task; no watch mode anywhere

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 03-01-01 | 01 | 1 | CLI-01 | T-03-01, T-03-02 | Truncated ed25519 signer is Critical (exit 2); message names file and line, never key bytes | e2e + unit | `cargo nextest run --bin ude audit::ssh:: test_audit_host_malformed_signer_is_critical_without_key_bytes` and `cargo nextest run --test e2e_lifecycle test_doctor_reports_truncated_ed25519_signer_as_critical` | Yes | Passed |
| 03-01-02 | 01 | 1 | CLI-01 | T-03-01, T-03-03, T-03-SC | OpenSSH accept/reject rows from tests/fixtures/allowed_signers_rows.txt (53 rows, each with its recorded ssh-keygen -Y match-principals exit 0, 210 or 252, including the R36 backslash-quote rows) agree with OpenSSH and doctor; time values checked; RSA/ECDSA/sk structure, no panic on any input; real ssh-keygen keys pass | unit + proptest + binary probes | `cargo nextest run --bin ude audit::ssh::` plus the ssh-keygen key probe, the fixture agreement probe and `cargo deny check && cargo machete` | Yes | Passed |
| 03-02-01 | 02 | 2 | CLI-04 | T-03-04 | doctor exits 0 / 1 / 2 with its stderr line; optional tools are Info with a controlled PATH, Pass with shims, git missing is Fail | e2e + unit | `cargo nextest run --bin ude test_doctor_exit_code_rows test_tool_status_rows` and `--test e2e_lifecycle test_doctor_host_exit_codes_follow_the_contract` | Yes | Passed |
| 03-02-02 | 02 | 2 | CLI-04 | T-03-05 | JSON mode same codes, no panic; doctor --repo on a non-repository exits 2 | e2e + unit | `cargo nextest run --test e2e_lifecycle test_doctor_json_exit_codes_match_text_mode test_doctor_repo_on_non_repository_exits_2` | Yes | Passed |
| 03-02-03 | 02 | 2 | CLI-04 | T-03-04 | sync status exits 1 on drift, 0 in sync; re-baselined assertions go through assert_status_exit; SecretBlocked on EXIT_DRIFT | e2e + unit | `cargo nextest run --bin ude test_status_needs_attention_rows` and `--test e2e_lifecycle test_sync_status_exit_code_follows_drift` | Yes | Passed |
| 03-03-01 | 03 | 3 | CLI-03 | T-03-07 | doctor from a subdirectory audits the enclosing repo | e2e + unit | `cargo nextest run --bin ude test_repo_paths_from_rev_parse test_gitfile_dir_is_not_a_repository` and `--test e2e_lifecycle test_doctor_from_subdirectory_audits_enclosing_repo` | Yes | Passed |
| 03-03-02 | 03 | 3 | CLI-03 | T-03-06, T-03-08 | include.path resolved canonically; .gitconfig value warns, absolute passes, worktree passes; config bytes unchanged | e2e + unit | `cargo nextest run --bin ude test_parse_show_origin_z test_resolve_include test_include_status_rows` and `--test e2e_lifecycle test_doctor_include_resolution_rows test_doctor_include_passes_in_linked_worktree test_doctor_worktree_only_include` | Yes | Passed |
| 03-03-03 | 03 | 3 | CLI-03 | T-03-07 | a failed repository git call is Fail, never empty | unit | `cargo nextest run --bin ude test_git_config_value_maps_exit_codes test_include_check_fails_when_config_cannot_be_read test_hooks_path_check_fails_when_config_cannot_be_read test_sync_state_check_fails_when_git_fails` | Yes | Passed |
| 03-04-01 | 04 | 4 | CLI-02 | T-03-09 | hook 100755 in index but not executable on disk warns with chmod remedy; exit 1 | e2e | `cargo nextest run --test e2e_lifecycle test_doctor_hook_modes_disk_and_index` | Yes | Passed |
| 03-04-02 | 04 | 4 | CLI-02 | T-03-09, T-03-10 | every disk/index combination has one verdict; a metadata error and a corrupt index are Fail (exit 2); hook_index_modes returns the real index modes (R41) | unit + e2e | `cargo nextest run --bin ude test_hook_mode_status_rows test_hook_disk_status_rows test_hook_index_modes_rows test_hook_metadata_error_is_fail_in_audit_repo test_hook_reports_keep_fixed_order` and `--test e2e_lifecycle test_doctor_hook_index_failure_is_fail` | Yes | Passed |
| 03-05-01 | 05 | 5 | SEC-05 | T-03-11, T-03-31 | precondition before any change: the operator-recorded live answer passes the live-answer check (R37); benign at confidence 0.84 fails closed (exit 1, not published); under --force advisory and published | e2e + unit | `cargo nextest run --bin ude test_authorize_benign_confidence_rows test_typesafe_not_authorised_line_follows_force` and `--test e2e_lifecycle test_typesafe_low_confidence_fails_closed` | Yes | Passed |
| 03-05-02 | 05 | 5 | SEC-05 | T-03-11, T-03-12, T-03-13, T-03-19, T-03-20, T-03-21, T-03-30, T-03-31 | margin, score range, sum-to-1 and confidence agreement checks with exact-edge rows; below-1 sum, in-tolerance sums and reported-below-derived agreement rows (R35); runner-up tie that fails the margin (R40); live-answer check of 03-TYPESAFE-LIVE.md with p_max 0.80..0.98 and a built-in negative control (R29, R37); timeout, bad body, unknown choice and extra key fail closed; no response text or key in output; key not in curl's environment; bounded transport | unit + e2e + file check | the live-answer check (Task 2's first verify command), `cargo nextest run --bin ude semantic::` and `--test e2e_lifecycle test_typesafe_fail_closed_rows test_typesafe_http_status_gate` | Yes | Passed |
| 03-06-01 | 06 | 6 | SEC-05 | T-03-14 | a secret in the upstream template means zero requests | e2e | `cargo nextest run --test e2e_lifecycle test_typesafe_upstream_secret_is_never_sent` | Yes | Passed |
| 03-06-02 | 06 | 6 | SEC-05 | T-03-15, T-03-22 | no request for overridden, template-logic, local-only, upstream-only or keyless pushes, or a local secret | unit + e2e | `cargo nextest run --bin ude test_typesafe_send_refusal_rows` and `--test e2e_lifecycle test_typesafe_never_sends_unscanned_or_unpublishable_text` | Yes | Passed |
| 03-06-03 | 06 | 6 | SEC-05 | T-03-16, T-03-23, T-03-32 | every unevaluated outcome stated with and without --force (no key after the push, non-UTF-8, missing template, deletion, logic-template deletion); read failures exit 2 with the classification line and a symlink gives one skip line (R32, R42); no published line under --pr (R30); policy_shift refuses, --force publishes, project_exception holds back only agent rules; no bare exit literal | e2e + unit + source gate | `cargo nextest run --bin ude test_typesafe_after_push_line_rows` and `--test e2e_lifecycle test_typesafe_policy_shift_and_force test_typesafe_states_every_unevaluated_outcome test_typesafe_after_push_line_is_absent_under_pr` and the process::exit source gate | Yes | Passed |
| 03-08-01 | 08 | 7 | SEC-05 | T-03-24, T-03-25 | Approval binds the transformed candidate bytes. Matching snapshots pass and mismatched snapshots are refused at the decision boundary. | e2e + unit | `cargo nextest run --bin ude test_agent_rules_rows test_agent_rules_refuse_rows test_publish_bytes_matches_push_staging` and `cargo nextest run --test e2e_lifecycle test_typesafe_authorisation_is_bound_to_the_evaluated_bytes` | Yes | Partial |
| 03-08-02 | 08 | 7 | SEC-05 | T-03-25, T-03-26, T-03-34 | Decision tests cover deletion and override. End-to-end tests cover parameterized text, CRLF parity and zero requests for invalid roots. | e2e + unit | `cargo nextest run --bin ude test_agent_rules_publication_status_rows test_publish_bytes_matches_push_staging test_unparameterizable_root_rows` and `cargo nextest run --test e2e_lifecycle test_typesafe_evaluates_parameterized_rules test_typesafe_authorised_remote_crlf_bytes test_typesafe_refuses_unparameterizable_home` | Yes | Partial |
| 03-09-01 | 09 | 8 | CLI-04 | T-03-29 | doctor --format yaml or JSON is a usage error (exit 2); text and json exit 0 | e2e + unit | `cargo nextest run --bin ude test_doctor_format_parse_rows` and `--test e2e_lifecycle test_doctor_format_accepts_only_text_and_json` | Yes | Passed |
| 03-09-02 | 09 | 8 | CLI-04 | T-03-27, T-03-35 | a failed init git step or chmod exits 2 naming the step in a project that is its own git repository; lock removed gives exit 0; existing include.path values kept; a script the template tree does not ship is skipped (exit 0) and only a written script is chmodded (R33) | e2e + unit | `cargo nextest run --bin ude test_run_git_step_maps_failures test_run_git_values_maps_exit_codes test_set_executable_reports_errors` and `--test e2e_lifecycle test_init_exits_2_when_a_git_step_fails` | Yes | Passed |
| 03-10-01 | 10 | 9 | CLI-04 | T-03-28 | a push that cannot save its state exits 2 with a neutral line; a no-op push leaves the state alone | e2e | `cargo nextest run --test e2e_lifecycle test_push_exits_2_when_state_cannot_be_saved_after_publishing test_noop_push_leaves_read_only_state_alone` | Yes | Passed |
| 03-10-02 | 10 | 9 | CLI-04 | T-03-33 | init exits 2 when it cannot read a file it records (a 0o200 mise.toml on a never-initialised project, R34) or compare missing files with their templates | e2e | `cargo nextest run --test e2e_lifecycle test_init_exits_2_when_it_cannot_read_or_compare` | Yes | Passed |
| 03-07-01 | 07 | 10 | CLI-04 | T-03-17 | exit-contract table harness with reachable-set self-check (doctor rows) | e2e | `cargo nextest run --test e2e_lifecycle test_exit_contract_table` | Yes | Passed |
| 03-07-02 | 07 | 10 | CLI-04 | T-03-17 | every command and reachable exit value in the table, with stderr | e2e + source gate | `cargo nextest run --test e2e_lifecycle test_exit_contract_table test_readme_status_example` and the process::exit source gate | Yes | Passed |
| 03-07-03 | 07 | 10 | CLI-01, CLI-02, CLI-03, CLI-04, SEC-05 | T-03-18, T-03-SC | no missed mutant in the new guards; full gates; coverage recorded | mutation + suite | five scoped `cargo mutants` runs using `test_agent_rules_publication_status_rows` in the sync filter, then `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test && cargo deny check && cargo machete`, then `cargo +nightly llvm-cov --bin ude --branch --summary-only --show-missing-lines` | Yes | Passed |
| 03-11-01 | 11 | 11 | CLI-01 | T-03-36 | Accept opaque comments and reject malformed signer structure | e2e + unit | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_doctor_accepts_opaque_signer_comments` | Yes | Passed |
| 03-11-02 | 11 | 11 | CLI-04 | T-03-37 | Read effective, typed global Git signing values | e2e + unit | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_doctor_host_uses_effective_global_signing test_doctor_rejects_malformed_global_git_queries` | Yes | Passed |
| 03-12-01 | 12 | 12 | CLI-02, CLI-04 | T-03-38 | Combine disk and index outcomes at the highest severity | e2e + unit | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_doctor_hook_reports_both_disk_and_index test_doctor_hook_index_failure_is_fail` | Yes | Passed |
| 03-12-02 | 12 | 12 | CLI-02 | T-03-38 | Preserve Git index stages and require a resolved stage-zero entry | e2e + unit | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_doctor_hook_requires_stage_zero` and `cargo nextest run --no-tests=fail --bin ude test_hook_index_records_preserve_stages_and_reject_invalid_output` | Yes | Passed |
| 03-12-03 | 12 | 12 | CLI-03, CLI-04 | T-03-39 | Use Git’s effective hooks path | e2e + unit | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_doctor_uses_git_effective_hooks_path test_doctor_worktree_only_include` | Yes | Passed |
| 03-13-01 | 13 | 13 | CLI-04 | T-03-40 | Refuse local-only proposal mode before side effects | e2e + unit | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_sync_push_pr_requires_remote test_sync_push_pr_requires_remote_before_side_effects` | Yes | Passed |
| 03-13-02 | 13 | 13 | CLI-04 | T-03-40 | Keep proposal and direct remote outcomes distinct | e2e + unit | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_typesafe_after_push_line_is_absent_under_pr test_exit_contract_table` | Yes | Passed |
| 03-14-01 | 14 | 14 | SEC-05 | T-03-41 | Use coherent inputs through evaluation and approval | e2e + unit | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_typesafe_authorisation_is_bound_to_the_evaluated_bytes test_typesafe_evaluates_parameterized_rules` and `cargo nextest run --no-tests=fail --bin ude test_typesafe_request_preparation_uses_classified_snapshot test_agent_rules_approval_requires_matching_snapshots` | Yes | Passed |
| 03-14-02 | 14 | 14 | SEC-05 | T-03-42, T-03-43 | Check captured versions before replacement and against the fetched base | e2e + unit | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_typesafe_authorised_remote_crlf_bytes test_sync_push_remote_failure_does_not_advance_ancestor_state` and `cargo nextest run --no-tests=fail --bin ude test_checked_agent_write_keeps_stale_target test_push_updates_records_only_applied_agent_write test_push_updates_all_skipped_keeps_existing_ledger test_remote_agent_approval_requires_fetched_original` | Yes | Passed |
| 03-14-03 | 14 | 14 | CLI-04 | T-03-42 | Report a stale skip without a success claim | e2e + unit | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_exit_contract_table test_typesafe_low_confidence_fails_closed` and `cargo nextest run --no-tests=fail --bin ude test_push_stale_agent_rules_cli_outcome` | Yes | Passed |
| 03-15-01 | 15 | 15 | SEC-05, CLI-04 | T-03-44 | Serialize cooperating local pushes sharing the same template root | e2e + unit | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_sync_local_push_coordinates_on_template_root` and `cargo nextest run --no-tests=fail --bin ude test_local_template_push_lock_checks_paths test_local_template_push_lock_spans_lifecycle` | Yes | Passed |
| 03-15-02 | 15 | 15 | SEC-05 | T-03-45 | Stop before evaluation when an agent override cannot be inspected | e2e + unit | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_typesafe_override_metadata_failure_never_reaches_transport` and `cargo nextest run --no-tests=fail --bin ude test_agent_override_probe_reports_metadata_failure` | Yes | Passed |
| 03-15-03 | 15 | 15 | CLI-02, CLI-04 | T-03-46 | Ignore valid descendant rows when auditing the exact hook path | e2e + unit | `cargo nextest run --no-tests=fail --test e2e_lifecycle test_doctor_hook_index_ignores_tracked_descendants` and `cargo nextest run --no-tests=fail --bin ude test_hook_index_records_preserve_stages_and_reject_invalid_output` | Yes | Passed |

*Passed indicates the recorded checks passed. Partial indicates a remaining coverage gap.*

Every row's test file is `tests/e2e_lifecycle.rs` or the module's own `#[cfg(test)] mod tests`.

---

## Wave 0 Requirements

No separate Wave 0 plan: each scaffold is created in the RED step of the first task that needs it (03-RESEARCH.md § Wave 0 Gaps).

- [x] `src/audit/ssh.rs` with its test module and proptests: 03-01 Task 1 (RED), filled in 03-01 Task 2
- [x] e2e signer line built from bytes (`signer_line`, `ed25519_blob`, `ed25519_signer_line`), replacing the truncated literal at tests/e2e_lifecycle.rs:297: 03-01 Task 1
- [x] e2e fake home where every host check passes (`DoctorHome`): 03-01 Task 1
- [x] curl stub with a canned response and a request counter (`StubReply`, `typesafe_stub_reply`): 03-05 Task 1
- [x] the line-shape fixture `tests/fixtures/allowed_signers_rows.txt`: 03-01 Task 2
- [x] DoctorHome's own PATH and git ceiling (`with_tool_shims`, `without_git`): 03-01 Task 1
- [x] Decision fixtures cover matching and mismatched snapshots plus explicit deletion and override status. The request-time shell fixture was omitted.

---

## Manual-Only Verifications

- Phase 03-08 has one shared coverage gap across two tasks. The concurrent CLI outcomes for edits, deletion and newly added overrides remain unverified. See [03-08-SUMMARY.md](03-08-SUMMARY.md).
- The OpenSSH binary checks exercised generated Ed25519, RSA and ECDSA keys. Synthetic cases covered both FIDO key layouts. Hardware-backed verification and native Windows runtime behavior remain unverified.
- The recorded TypeSafe answer passed the offline precondition and its negative control.
- The original broad mutation evidence remains historical. The scoped repair gates found zero missed mutants in their final runs. The signer scope reproduced its isolated timeout, and four request-preparation mutations were unviable. Inert boundary tests cover request preparation. Write-capable application and ledger mutation testing remain unverified. See [03-11-SUMMARY.md](03-11-SUMMARY.md), [03-14-SUMMARY.md](03-14-SUMMARY.md), and [03-15-SUMMARY.md](03-15-SUMMARY.md).
- Native macOS and Windows runtime were unverified for the repairs. Windows test compilation passed.

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies (37 of 37 tasks; every `<automated>` has a `<fails_when>`)
- [x] Sampling continuity: no 3 consecutive tasks without automated verify
- [x] Wave 0 covers all MISSING references (no task uses a MISSING sentinel)
- [x] No watch-mode flags
- [x] Feedback latency: per-task filters, not the full suite, gate each commit
- [ ] Full automated coverage. The two 03-08 partial rows share one external-writer coverage gap.

**Audit:** Validated with partial coverage.

## Validation Audit 2026-12-10

| Metric | Count |
|---|---|
| Gaps found | 2 |
| Resolved | 0 |
| Escalated | 2 |

## Validation Audit 2026-12-11

| Metric | Count |
|---|---|
| Task rows checked | 37 |
| Passing | 35 |
| Partial | 2 |
| Shared open behavior | 1 |
