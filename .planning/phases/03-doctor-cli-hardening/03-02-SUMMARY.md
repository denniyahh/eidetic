---
phase: 03-doctor-cli-hardening
plan: "02"
subsystem: cli
tags: [rust, doctor, sync, exit-codes, tdd]
requires:
  - phase: 03-01
    provides: "Strict signer checks and the isolated DoctorHome fixture"
provides:
  - "Shared doctor severity and exit-code mapping in text and JSON"
  - "Sync status exit code and count for managed files that need attention"
  - "Documented shell migration for sync status callers"
affects: [03-03, 03-04, 03-07, 03-09, 03-10]
tech-stack:
  added: []
  patterns: ["Pure exhaustive status classifiers", "Hermetic severity and exit-code controls"]
key-files:
  created: []
  modified: [README.md, src/audit/mod.rs, src/main.rs, tests/e2e_lifecycle.rs]
key-decisions:
  - "Stable sync statuses are informational. A clean merge available to pull still needs attention."
  - "The POSIX README example handles drift in its own branch and preserves operational exit 2."
requirements-completed: [CLI-04]
coverage:
  - id: D1
    description: "Doctor text exits follow severity and optional tools report Info"
    requirement: CLI-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_host_exit_codes_follow_the_contract"
        status: pass
      - kind: unit
        ref: "src/main.rs#test_doctor_exit_code_rows"
        status: pass
    human_judgment: false
  - id: D2
    description: "Doctor JSON preserves the same exit mapping and reports structured severity"
    requirement: CLI-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_json_exit_codes_match_text_mode"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_repo_on_non_repository_exits_2"
        status: pass
    human_judgment: false
  - id: D3
    description: "Sync status reports drift with exit 1 and counts the managed files that need attention"
    requirement: CLI-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_sync_status_exit_code_follows_drift"
        status: pass
      - kind: unit
        ref: "src/main.rs#test_status_needs_attention_rows"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_dangling_state_symlink_fails_loudly"
        status: pass
    human_judgment: false
  - id: D4
    description: "The marked README block handles clean, drift and operational-error status under set -e"
    requirement: CLI-04
    verification:
      - kind: integration
        ref: "Extracted README.md ude-sync-status-example run with POSIX sh and the built ude"
        status: pass
    human_judgment: false
actuals:
  tokens: 7056
  tasks: 3
  commits: 6
commits: 6
plan_head_before: 2a752e82501149d1b13bbe4df638e62652e1aaf8
plan_head_after: f8f7b26b18f4d4d048409a208c8289661a18c7a4
duration: "12 min"
completed: 2026-12-10
status: complete
---

# Phase 03 Plan 02: Doctor and Sync Status Exit Codes Summary

Doctor now uses severity to choose one exit code in text and JSON. Sync status exits 1 when a managed change, deletion or conflict needs attention and gives the operator the exact count.

## Performance

- Duration 12 minutes
- Started 2026-12-10T21:06:04Z
- Completed 2026-12-10T21:18:41.236Z
- 3 tasks and 4 changed files

## Accomplishments

- Doctor gives exit 2 for Critical or Fail, 1 for Warning and 0 for Pass or Info. Text prints one explanation line for each nonzero exit. JSON keeps stdout machine-readable and handles serialization errors with exit 2.
- Optional tool checks report Info and retain their message. The isolated fixture demonstrated absent tools, present shims and missing required Git.
- Sync status preserves the per-file lines and classifies all 13 statuses. The README example handles exit 1 under `set -e` and propagates operational exit 2. Secret-blocked pushes use the existing exit constant.

## Task Commits

| Task | RED | GREEN |
| --- | --- | --- |
| 1. Text doctor severity and optional tool information | `45b4efa` | `e708da3` |
| 2. JSON parity and non-repository failure | `153cd3c` | `08106ca` |
| 3. Sync status drift, assertions and usage | `4c4c30e` | `f8f7b26` |

## TDD Gate Compliance

All seven named failing nextest cases returned `RED_EVIDENCE_OK` before implementation.

- Task 1: `test_doctor_host_exit_codes_follow_the_contract` observed 0 for a missing canonical AGENTS.md. `test_doctor_exit_code_rows` observed 0 for one warning from the compile-only mapping. `test_tool_status_rows` observed Warning for an absent optional tool.
- Task 2: `test_doctor_json_exit_codes_match_text_mode` observed 0 for a warning in JSON mode. `test_doctor_repo_on_non_repository_exits_2` observed 1 for a proven non-repository Fail in JSON mode while text returned 2.
- Task 3: `test_sync_status_exit_code_follows_drift` observed exit 0 despite the displayed local edit. `test_status_needs_attention_rows` observed false for LocallyModified from the compile-only mapping. The restored content control returns 0 in GREEN.

## Status Assertions Updated

The first full e2e run against the new behavior observed the expected change from 0 to 1 at seven assertion sites used by 21 tests. Every replacement asserts the specific reason in stdout.

| Test or helper | Observed status |
| --- | --- |
| `test_force_does_not_bypass_upstream_moved` | `mise.toml: Locally Modified` |
| `CliPushWorld::install_cache_hook` | `mise.toml: Locally Modified` |
| `test_cli_push_with_relative_remote_path_publishes` | `mise.toml: Locally Modified` |
| `test_cli_status_and_pull_run_no_ls_remote` | `mise.toml: Locally Modified` |
| `assert_cli_push_reads_the_remote_twice` | `mise.toml: Locally Modified` |
| `test_cli_direct_push_reports_upstream_moved_during_fetch` | `mise.toml: Locally Modified` |
| `test_dangling_state_symlink_fails_loudly` | `mise.toml: Conflicted` when the state file is absent. The dangling-link control still exits 2. |

The cache-hook helper covered the direct-push tests `test_cli_direct_push_ignores_tag_named_after_the_commit`, `test_cli_direct_push_ignores_hook_written_origin_pushurl`, `test_cli_direct_push_refusal_prints_no_hook_bytes`, `test_cli_direct_push_refuses_hook_written_push_instead_of`, `test_cli_direct_push_refuses_index_flag_and_keeps_state`, `test_cli_direct_push_refuses_tracking_ref_moved_by_post_checkout_hook`, `test_cli_direct_push_with_noop_index_hook_publishes` and `test_cli_direct_push_with_post_commit_hook_and_no_shadow_ref_publishes`.

It also covered `test_cli_pr_push_ignores_tag_named_after_the_commit`, `test_cli_pr_push_ignores_hook_written_origin_pushurl`, `test_cli_pr_push_refusal_prints_no_hook_bytes`, `test_cli_pr_push_refuses_hook_written_push_instead_of`, `test_cli_pr_push_refuses_index_flag_and_keeps_state` and `test_cli_pr_push_refuses_tracking_ref_moved_by_post_checkout_hook`.

The remote-read helper covered `test_cli_direct_push_reads_the_remote_twice_from_outside_the_checkout` and `test_cli_pr_push_reads_the_remote_twice_from_outside_the_checkout`. The lifecycle test also gained an explicit drift-exit assertion for its existing local edit.

## Verification

- The five text doctor checks passed twice, including the tracer rerun. The six JSON and repository checks and the four sync-status checks passed.
- The diff guard exited 1 with an injected direct `Some(1)` assertion and exited 0 after its removal. Exactly two bare TypeSafe exits remain in main, with seven uses of `EXIT_DRIFT`.
- The `ude-sync-status-example` block passed POSIX syntax checking and ran unchanged against the built CLI in clean, locally modified and corrupt-state fixtures. The corrupt-state run preserved exit 2.
- `cargo fmt --check`, Clippy with warnings denied, `cargo test`, cargo-deny and cargo-machete exited zero. The suite passed 502 unit and @E2E@ e2e tests. One existing corpus generator stayed ignored.
- Graphify refreshed the Phase 03 worktree. The dependency declarations and lockfile match the plan's starting revision.

## Deviations from Plan

None. The first failing full e2e run identified the existing exit assertions that required the planned update.

## Next Plan

Plan 03-03 can reuse the non-repository control and the unified severity function. The shared CLI-04 requirement remains open until the phase's other CLI exit plans finish.

## Self-Check: PASSED

The four changed files and the marked shell block exist. All six commits are signed ancestors of the recorded plan head. The assertion diff guard also passed after the GREEN commit.
