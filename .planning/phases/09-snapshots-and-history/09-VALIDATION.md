---
phase: "09"
slug: snapshots-and-history
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-30"
---

# Phase 9 — Validation Strategy

## Test Infrastructure

| Property | Value |
| --- | --- |
| Framework | Rust test harness, cargo-nextest, proptest |
| Runner configuration | `.config/nextest.toml` |
| Quick run | The plan's targeted nextest filter with `--no-tests=fail` |
| Full suite | `cargo nextest run --locked --workspace --no-tests=fail` |
| Runtime | Measure in execution. Queue wait is separate from test runtime. |

## Sampling Rate

- After each task, run its targeted verification and confirm that the selector matched a test.
- After each wave, run the full suite through the host build queue.
- Before phase verification, record checks against the implementation head.

## Per-Task Verification Map

All 17 task rows have verified automation. The eight plan summaries record the exact selector runs and negative controls.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure behavior | Test type | Automated command | Test exists | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 09-01-01 | 01 | 1 | HIST-01 | T-09-01, T-09-02 | The plain scan creates no history and explicit save publishes only screened data | lifecycle | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_save_publishes_screened_capture)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_scan_cli_directories_round_trip)'` | Yes | Pass |
| 09-01-02 | 01 | 1 | HIST-01 | T-09-01, T-09-02 | A reader lists distinct committed captures, rechecks a missing catalog when bodies appear and creates nothing on an empty read | lifecycle | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_list_reopens_committed_captures)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_save_publishes_screened_capture)'` | Yes | Pass |
| 09-02-01 | 02 | 2 | HIST-01, HIST-02 | T-09-03 | The saved target has the exact checked revision and invalid pins cannot publish | lifecycle | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_saves_exact_profile_pin)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_refuses_invalid_profile_pin)'` | Yes | Pass |
| 09-02-02 | 02 | 2 | HIST-01, HIST-02 | T-09-04 | The decoder rejects forged, malformed or unsafe bodies | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::stored_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(records::live_tests::)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(records::fixtures::)'` | Yes | Pass |
| 09-03-01 | 03 | 3 | HIST-01, HIST-02 | T-09-05 | A named partial capture retains partial coverage and colliding names leave the prior mapping | lifecycle | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_names_partial_snapshots)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_baseline_collision_preserves_mapping)'` | Yes | Pass |
| 09-03-02 | 03 | 3 | HIST-01, HIST-02, A4 | T-09-06 | A reader racing bootstrap sees only empty or committed history, writer exclusion holds and interrupted bootstrap permits retry | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::publication_) and not test(=scan::history::tests::publication_bootstrap_reopens_empty_and_retries)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::publication_bootstrap_reopens_empty_and_retries)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::tests::docs::)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::first_save_reader_rechecks_catalog)'` | Yes | Pass |
| 09-04-01 | 04 | 4 | HIST-01, HIST-02 | T-09-07, T-09-08 | Private source evidence distinguishes unproven roots from bounded retries after observed changes | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scope_evidence_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::projects::tests::)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::tests::presence::)'` | Yes | Pass |
| 09-04-02 | 04 | 4 | HIST-01, HIST-02 | T-09-07 | Only complete scopes with suitable evidence can advance their references | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::last_complete_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::publication_)'` | Yes | Pass |
| 09-05-01 | 05 | 5 | HIST-02 | T-09-09 | Relocated provider roots cannot inherit previous comparable evidence | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::tools::tests::scope_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::packages::tests::scope_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scope_evidence_)'` | Yes | Pass |
| 09-05-02 | 05 | 5 | HIST-02 | T-09-09 | Fixed scope evidence remains independent of other collector selections | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::provider_scope_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::last_complete_)'` | Yes | Pass |
| 09-06-01 | 06 | 6 | HIST-02, A4 | T-09-10, T-09-11 | Detected receipt churn gets bounded attempts and cannot relay unstable bytes | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::receipt_stability_)'` | Yes | Pass |
| 09-06-02 | 06 | 6 | HIST-02, A4 | T-09-10, T-09-11 | Unstable coverage preserves the prior complete reference | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::unstable_observation_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::tools::tests::homebrew_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::tests::docs::)'` | Yes | Pass |
| 09-07-01 | 07 | 7 | HIST-02 | T-09-12 | Incompatible or incomplete evidence cannot establish absence | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::historical_compare_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(records::fixtures::)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(records::live_tests::)'` | Yes | Pass |
| 09-07-02 | 07 | 7 | HIST-02, A5 | T-09-13 | Historical comparisons preserve pins and reports across profile edits | lifecycle | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_compare_survives_later_edits)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_compare_with_scope_gap)'` | Yes | Pass |
| 09-08-01 | 08 | 8 | HIST-01, HIST-02 | T-09-14, T-09-15 | Generated histories preserve committed and complete-only references | property | `cargo nextest run --locked --test phase09_properties --no-tests=fail -E 'test(phase09_prop_)'` | Yes | Pass |
| 09-08-02 | 08 | 8 | HIST-01, HIST-02 | T-09-14 | Required CI independently rejects missing, empty or failed properties and history CLI tests | binary and lifecycle | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::phase09_property_gate_requires_a_nonempty_target)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::phase09_history_cli_gate_requires_nonempty_selection)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(test_history_cli_)'` | Yes | Pass |
| 09-08-03 | 08 | 8 | HIST-01, HIST-02 | T-09-15 | Command and documentation limits agree | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::history_docs_match_cli_contract)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::tests::docs::)'` | Yes | Pass |

Each guarded claim needs a failing control where the relevant guard is removed. Keep new filters and targets pending until their tasks introduce them.

## Wave 0 Requirements

The existing Rust, nextest and proptest infrastructure covers the phase. Individual implementation plans own their fixture and test setup.

## Manual-Only Verifications

A disposable subprocess test verifies process interruption. Claims about power-loss durability are scoped to documented filesystem guarantees unless a separate fault-injection run supplies evidence.

## Validation Sign-Off

- [x] Every task has verified automation or a documented dependency.
- [x] Coverage and publication controls fail with their guards removed.
- [x] The required CI job’s Phase 9 discovery command passes the local count and target controls.
- [x] Full suite passes at the implementation head.

## Executed Full Suite

The initial locked suite passed 1,104 tests at `f6f59da0e8cfa743c011f9f1ada3c0616a23caa3`. After the review fixes, `cargo test --workspace --locked -- --test-threads=1` passed 1,114 tests at signed head `ac874b22f8eb14f1f2d2004ac6bb019c103f5102`, with zero failures and two intentionally ignored subprocess helpers across seven targets.

The final run includes prior-phase regressions, interrupted publication and retained receipt uncertainty (A4), and offline comparison after later edits (A5). The review fix report records the isolated failing controls. This is local Linux runtime evidence. The CI contract tests verify discovery and count guards locally. Hosted CI remains pending.

## Validation Audit 2026-12-31

| Metric | Count |
|---|---|
| Gaps found | 0 |
| Resolved | 0 |
| Escalated | 0 |
