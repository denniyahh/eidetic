---
phase: "10"
slug: "semantic-diffs-and-profile-editing"
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-31"
---

# Phase 10 — Validation Strategy

## Test Infrastructure

Use Rust, proptest and nextest with `.config/nextest.toml`. Isolate HOME, XDG state and providers in disposable fixtures. Measure runtime on first execution. Queue builds through the host cargo wrapper with a two-hour timeout.

Make each failing control specific. Begin new command work with a successful help invocation and assert that the documented capability is offered. Require the named assertion to fail for the intended behavior. Parser failures, build errors, unrelated failures and empty selections cannot establish RED. Save fresh unedited nextest JUnit from `target/nextest/default/junit.xml` after each targeted run before another run overwrites it. Follow the GSD TDD evidence protocol under the ignored worktree-local `.gsd/tdd-evidence/` directory. Require `RED_EVIDENCE_OK` and semantic review, then commit the test before the passing change. Test a guard by changing only the evidence it needs or disabling it in an isolated control.

Use temporary fixture directories under the resolved TMPDIR. Clear inherited environment on child processes and set fixture HOME, PATH, XDG_CONFIG_HOME and XDG_STATE_HOME. Bound subprocesses and isolate providers, Git configuration and standard input. Keep the store and declaration byte inventories before and after requests. Use synthetic sanitizer hits with positive controls. Keep portable declaration cases independent of Linux-only history. Gate platform-specific cases and record missing platform evidence. Before reading a Rust file over 1,000 lines use `ast-grep outline --view expanded` and limit reads to relevant sections, including attributes. Confirm macros and missing symbols with targeted searches. Start queued Cargo runs in the background with a two-hour timeout.

## Sampling Rate

Run each task's selections independently with a nonzero test count and successful exit. At each wave end run `cargo test --locked --test '*_properties'` and `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(test_diff_cli_)'`. Add `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(test_profiles_edit_cli_)'` from wave 5, when edit is introduced. Require both CLI families and the separate `property_diff_` and `property_edit_` selections in `phase10_properties` from then on. Use the generated property filters in task 10-08-02. Keep the wildcard suite's event-specific case counts and the single-case CI reruns separate.

Before phase verification run `cargo fmt --all -- --check`, `cargo nextest run --locked --workspace --no-fail-fast --no-tests=fail`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo machete` and `cargo deny check`. Follow rust-verification for `cargo mutants -v --file` on each changed critical algorithm and `cargo llvm-cov` line and branch evidence. Require no surviving critical mutants. Log the tested revision, selected counts, times, and RED → GREEN ancestry in the summaries and phase verification. Include the invariant names in the PR template answer.

## Per-Task Verification Map

Each row uses the Linux fixture checkout and its matching task's command. W0 marks new tests written in the RED step of the named task. Existing test targets alone do not establish coverage.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---|---|---|---|---|---|---|---|---|---|
| 10-01-01 | 01 | 1 | DIFF-01 | T-10-01 | Safe help and exact origins, including equal overrides | CLI | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_diff_cli_revision_origins)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_resolve_linked)'` | ✅ | ✅ green |
| 10-01-02 | 01 | 1 | DIFF-01 | T-10-01, T-10-02 | Assignments beat history and expected pins must match | CLI + proptest | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_diff_cli_target_assignments)' && cargo nextest run --locked --test phase10_properties --no-tests=fail -E 'test(diff_declared_)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_dash_prefixed_arguments)'` | ✅ | ✅ green |
| 10-02-01 | 02 | 2 | DIFF-01 | T-10-03 | One reader resolves and checks both capture IDs | CLI | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_diff_cli_saved_identity)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_compare_survives_later_edits)'` | ✅ | ✅ green |
| 10-02-02 | 02 | 2 | DIFF-01 | T-10-04 | A3 proves removal only on comparable complete evidence | CLI + proptest | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_diff_cli_coverage_recovery)' && cargo nextest run --locked --test phase10_properties --no-tests=fail -E 'test(diff_coverage_)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_history_cli_compare_with_scope_gap)'` | ✅ | ✅ green |
| 10-03-01 | 03 | 3 | DIFF-01 | T-10-05 | A5 replays the fixed pin and labels alternative intent | CLI + proptest | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_diff_cli_historical_intent)' && cargo nextest run --locked --test phase10_properties --no-tests=fail -E 'test(diff_pin_)'` | ✅ | ✅ green |
| 10-03-02 | 03 | 3 | DIFF-01 | T-10-05, T-10-06 | A6 shows distinct verdicts for one compiler version | CLI | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_diff_cli_compiler_pins)'` | ✅ | ✅ green |
| 10-03-03 | 03 | 3 | DIFF-01 | T-10-06 | Missing, competing or inapplicable edges stay unknown | CLI + proptest | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_diff_cli_relationship_evidence)' && cargo nextest run --locked --test phase10_properties --no-tests=fail -E 'test(diff_mapping_)'` | ✅ | ✅ green |
| 10-04-01 | 04 | 4 | DIFF-01 | T-10-07 | Stable filters preserve gaps and recompute counts once | CLI | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_diff_cli_filters)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_diff_cli_compiler_pins)'` | ✅ | ✅ green |
| 10-04-02 | 04 | 4 | DIFF-01 | T-10-08 | A9 rejects or withholds a proven marker on both streams and at adoption | CLI + binary + proptest | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_diff_cli_private_inputs)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(diff_screened_selection)' && cargo nextest run --locked --test phase10_properties --no-tests=fail -E 'test(diff_report_)'` | ✅ | ✅ green |
| 10-05-01 | 05 | 5 | DIFF-02 | T-10-09, T-10-10 | Preview is read-only and revalidates ordered declaration bytes | CLI | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_edit_cli_copy)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_require_named_objects)'` | ✅ | ✅ green |
| 10-05-02 | 05 | 5 | DIFF-02 | T-10-09 | Tombstones and local entry removal resolve differently | CLI + proptest | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_edit_cli_revert_omit)' && cargo nextest run --locked --test phase10_properties --no-tests=fail -E 'test(edit_local_)'` | ✅ | ✅ green |
| 10-05-03 | 05 | 5 | DIFF-02 | T-10-09 | Only a strict exact ancestor can be promoted | CLI + proptest | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_edit_cli_promote)' && cargo nextest run --locked --test phase10_properties --no-tests=fail -E 'test(edit_ancestry_)'` | ✅ | ✅ green |
| 10-06-01 | 06 | 6 | DIFF-02, DIFF-01 | T-10-11 | Only one safe mapped scalar can be adopted. Missing dependencies stay unknown | CLI + proptest | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_edit_cli_observation)' && cargo nextest run --locked --test phase10_properties --no-tests=fail -E 'test(edit_evidence_)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_diff_cli_relationship_evidence)'` | ✅ | ✅ green |
| 10-06-02 | 06 | 6 | DIFF-02, DIFF-01 | T-10-12 | A7 bounds transitive paths and keeps conflicting branches pinned | CLI + proptest | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_edit_cli_linked_impact)' && cargo nextest run --locked --test phase10_properties --no-tests=fail -E 'test(edit_impact_)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_preview_target_impact)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_preview_three_way)'` | ✅ | ✅ green |
| 10-07-01 | 07 | 7 | DIFF-02 | T-10-13 | A9 checks the read-only token and stale input rejection | CLI + proptest | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_edit_cli_review_token)' && cargo nextest run --locked --test phase10_properties --no-tests=fail -E 'test(edit_preserve_)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_edit_cli_copy)'` | ✅ | ✅ green |
| 10-07-02 | 07 | 7 | DIFF-02 | T-10-13, T-10-14 | Private publication rechecks after staging and excludes partial or competing writes | binary + proptest | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(edit_publication_boundaries)' && cargo nextest run --locked --test phase10_properties --no-tests=fail -E 'test(edit_publish_)'` | ✅ | ✅ green |
| 10-07-03 | 07 | 7 | DIFF-02 | T-10-13, T-10-14 | A5 and A9 verify explicit CLI confirmation, stale refusal, one intact winner and unchanged history | CLI | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_edit_cli_save_reopen)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_edit_cli_stale)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_edit_cli_publication)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_diff_cli_historical_intent)'` | ✅ | ✅ green |
| 10-08-01 | 08 | 8 | DIFF-01, DIFF-02 | T-10-15 | Documented commands prove expected outcomes against real fixtures | CLI + binary | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_diff_cli_documented_journey)' && cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(=test_profiles_edit_cli_save_reopen)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history_docs_match_cli_contract)'` | ✅ | ✅ green |
| 10-08-02 | 08 | 8 | DIFF-01, DIFF-02 | T-10-16 | Check all 21 CI guard cases in phase10_ci_guards and require both generated property groups independently | binary + proptest | `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(phase10_ci_guards)' && cargo nextest run --locked --test phase10_properties --no-tests=fail -E 'test(property_diff_)' && cargo nextest run --locked --test phase10_properties --no-tests=fail -E 'test(property_edit_)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(phase09_property_gate_requires_a_nonempty_target)' && cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(phase09_history_cli_gate_requires_nonempty_selection)'` | ✅ | ✅ green |

T-10-SC applies to all rows. Use the existing locked dependency graph. Check `git diff --exit-code HEAD -- Cargo.toml Cargo.lock` for local edits and compare both files with the recorded phase base before sign-off. No installation is planned. Unmitigated high or critical findings block sign-off under ASVS L1.

## Wave 0 Requirements

- [x] 10-01 starts the CLI fixture harness and tests/phase10_properties.rs. Each task adds the named failing witness before its change.
- [x] 10-02 and 10-03 add saved and mapping fixtures. 10-04 adds the screened selection test and 10-05 starts edit coverage.
- [x] 10-06 and 10-07 extend evidence, graph, publication and interruption controls. Assert synthetic secret absence across reports, diagnostics, tokens, staged bytes and saved files.
- [x] 10-08 exercises actual CI steps and proves each rejects zero tests and nonzero exits.

## Source coverage audit

COVERED means assigned to an executable plan. See the integrated evidence below. Each wave depends on the previous wave's tested behavior and extends the same lifecycle test file.

| Source | ID | Feature or constraint | Plan | Status | Evidence to collect |
|---|---|---|---|---|---|
| GOAL | 10 | Explain and deliberately adopt changes | 01–08 | COVERED | Documented offline journey and fresh-file reopen |
| REQ | DIFF-01 | Semantic comparison and reasons | 01–04, 06, 08 | COVERED | Four modes, A3, A5, A6 and A9 |
| REQ | DIFF-02 | Selective successor and impact | 05–08 | COVERED | Four operations, A7, A9 and preserved evidence |
| CONTEXT | D-01 | Exact pairs and historical selectors | 01–03 | COVERED | Assignment and baseline identity tests |
| CONTEXT | D-02 | Supplied pin evidence and hypothetical alternatives | 03, 06 | COVERED | Replay, reassignment and missing pins |
| CONTEXT | D-03 | Stable field identity and comparable populations | 02–04, 06 | COVERED | Denial, recovery, slot, population and target controls |
| CONTEXT | D-04 | Facts, origins and evidence-based reasons | 01, 03–06 | COVERED | Same compiler and withdrawn relationship evidence |
| CONTEXT | D-05 | One screened result, filters and counts | 01–08 | COVERED | Empty filter, both renderers, errors and adoption |
| CONTEXT | D-06 | Select, promote, drop local operation or omit | 05–07 | COVERED | Exact local changes and old revision preservation |
| CONTEXT | D-07 | Dependencies, paths, conflicts and exact save | 05–07 | COVERED | No implicit repins, stale input, races and interruption |
| CONTEXT | D-08 | Additive commands and explicit publication | 01, 05, 07, 08 | COVERED | Help, existing reader compatibility and CLI journey |
| CONTEXT | D-09 | Optional versioned mapping evidence | 03, 04, 06–08 | COVERED | Missing, duplicate, conflicting and stale edges |
| RESEARCH | Readers | Portable declarations, checked Linux store, one generation, compatibility and private scope proofs | 01–03 | COVERED | Equal IDs, malformed captures, independent facts and legacy comparison |
| RESEARCH | Identity | Named objects, bounded mapping, typed scalar, slot, provider, coverage and management status | 02, 03, 06 | COVERED | Exact edge mutations, version ambiguity and request status controls |
| RESEARCH | Projection | Preserve equal values before filtering, stable sorting and fixed errors | 01–04 | COVERED | Counts, marker control and parser failures |
| RESEARCH | Successor | Ordered strict round trip, 1 MiB bound and bounded 10,000-unit impact | 05–07 | COVERED | Generated catalogs, labels, direct and transitive paths |
| RESEARCH | Save | Screened confirmation, private staging, sync and exclusive publication | 07 | COVERED | One changed input, link and interruption controls |
| RESEARCH | Verification | Locked dependencies, nextest JUnit, proptest and CI selection guards | 01–08 | COVERED | Independent counts, mutated guards and revision-specific evidence |

## Manual-Only Verifications

No live operator data required. Automate the behaviors above.

## Validation Sign-Off

- [x] Bind each task and threat to a planned check, including the shared supply-chain gate.
- [x] Confirm all filters select tests, record latency and verify CI parity.
- [x] Set nyquist_compliant only after validation.

Automated validation completed 2027-01-01.

## Integrated evidence

At c3d8600 all 52 target and filter pairs above matched passing tests in the full Linux nextest log. The 19 tasks have test coverage. This was one integrated run, not 52 fresh invocations. The run took 602.188 seconds and passed 1,209 tests with two skips. The full optimized Cargo run with one test thread passed the same 1,209 tests with two ignored. A parallel Cargo run had three history.busy failures tracked in [issue #38](https://github.com/denniyahh/eidetic/issues/38). The cause remains unverified.

All seven hosted checks passed on draft PR #34 at that head, including phase10-tests in 2m48s and property-tests in 4m43s. The deterministic guard covers all 21 combinations. The workflow checks generated diff and edit groups independently. The scheduled run and non-Linux runtime are unverified.
