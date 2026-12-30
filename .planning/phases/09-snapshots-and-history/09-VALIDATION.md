---
phase: "09"
slug: snapshots-and-history
status: draft
nyquist_compliant: false
wave_0_complete: false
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

Each task introduces its named test before the production change. All rows are pending.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure behavior | Test type | Automated command | Test exists | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 09-01-01 | 01 | 1 | HIST-01 | T-09-01, T-09-02 | The plain scan creates no history and explicit save publishes only screened data | lifecycle | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_save_publishes_screened_capture)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_scan_cli_directories_round_trip)'` | Planned | Pending |
| 09-01-02 | 01 | 1 | HIST-01 | T-09-01, T-09-02 | A reader lists distinct committed captures, rechecks a missing catalog when bodies appear and creates nothing on an empty read | lifecycle | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_list_reopens_committed_captures)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_save_publishes_screened_capture)'` | Planned | Pending |
| 09-02-01 | 02 | 2 | HIST-01, HIST-02 | T-09-03 | The saved target has the exact checked revision and invalid pins cannot publish | lifecycle | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_saves_exact_profile_pin)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_refuses_invalid_profile_pin)'` | Planned | Pending |
| 09-02-02 | 02 | 2 | HIST-01, HIST-02 | T-09-04 | The decoder rejects forged, malformed or unsafe bodies | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::stored_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(records::live_tests::)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(records::fixtures::)'` | Planned | Pending |
| 09-03-01 | 03 | 3 | HIST-01, HIST-02 | T-09-05 | A named partial capture retains partial coverage and colliding names leave the prior mapping | lifecycle | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_names_partial_snapshots)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_baseline_collision_preserves_mapping)'` | Planned | Pending |
| 09-03-02 | 03 | 3 | HIST-01, HIST-02, A4 | T-09-06 | A reader racing bootstrap sees only empty or committed history, writer exclusion holds and interrupted bootstrap permits retry | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::publication_) and not test(=scan::history::tests::publication_bootstrap_reopens_empty_and_retries)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::publication_bootstrap_reopens_empty_and_retries)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::tests::docs::)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::first_save_reader_rechecks_catalog)'` | Planned | Pending |
| 09-04-01 | 04 | 4 | HIST-01, HIST-02 | T-09-07, T-09-08 | Private source evidence distinguishes unproven roots from bounded retries after observed changes | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scope_evidence_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::projects::tests::)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::tests::presence::)'` | Planned | Pending |
| 09-04-02 | 04 | 4 | HIST-01, HIST-02 | T-09-07 | Only complete scopes with suitable evidence can advance their references | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::last_complete_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::publication_)'` | Planned | Pending |
| 09-05-01 | 05 | 5 | HIST-02 | T-09-09 | Relocated provider roots cannot inherit previous comparable evidence | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::tools::tests::scope_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::packages::tests::scope_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scope_evidence_)'` | Planned | Pending |
| 09-05-02 | 05 | 5 | HIST-02 | T-09-09 | Fixed scope evidence remains independent of other collector selections | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::provider_scope_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::last_complete_)'` | Planned | Pending |
| 09-06-01 | 06 | 6 | HIST-02, A4 | T-09-10, T-09-11 | Detected receipt churn gets bounded attempts and cannot relay unstable bytes | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::receipt_stability_)'` | Planned | Pending |
| 09-06-02 | 06 | 6 | HIST-02, A4 | T-09-10, T-09-11 | Unstable coverage preserves the prior complete reference | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::unstable_observation_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::tools::tests::homebrew_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::tests::docs::)'` | Planned | Pending |
| 09-07-01 | 07 | 7 | HIST-02 | T-09-12 | Incompatible or incomplete evidence cannot establish absence | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::tests::historical_compare_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(records::fixtures::)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(records::live_tests::)'` | Planned | Pending |
| 09-07-02 | 07 | 7 | HIST-02, A5 | T-09-13 | Historical comparisons preserve pins and reports across profile edits | lifecycle | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_compare_survives_later_edits)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_compare_with_scope_gap)'` | Planned | Pending |
| 09-08-01 | 08 | 8 | HIST-01, HIST-02 | T-09-14, T-09-15 | Generated histories preserve committed and complete-only references | property | `cargo nextest run --locked --test phase09_properties --no-tests=fail -E 'test(phase09_prop_)'` | Planned | Pending |
| 09-08-02 | 08 | 8 | HIST-01, HIST-02 | T-09-14 | Required CI independently rejects missing, empty or failed properties and history CLI tests | binary and lifecycle | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::phase09_property_gate_requires_a_nonempty_target)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::phase09_history_cli_gate_requires_nonempty_selection)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(test_history_cli_)'` | Planned | Pending |
| 09-08-03 | 08 | 8 | HIST-01, HIST-02 | T-09-15 | Command and documentation limits agree | binary | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::history_docs_match_cli_contract)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::tests::docs::)'` | Planned | Pending |

Each guarded claim needs a failing control where the relevant guard is removed. Keep new filters and targets pending until their tasks introduce them.

## Wave 0 Requirements

The existing Rust, nextest and proptest infrastructure covers the phase. Individual implementation plans own their fixture and test setup.

## Manual-Only Verifications

A disposable subprocess test verifies process interruption. Claims about power-loss durability are scoped to documented filesystem guarantees unless a separate fault-injection run supplies evidence.

## Validation Sign-Off

- [ ] Every task has verified automation or a documented dependency.
- [ ] Coverage and publication controls fail with their guards removed.
- [ ] The required CI job discovers the Phase 9 properties.
- [ ] Full suite passes at the implementation head.
