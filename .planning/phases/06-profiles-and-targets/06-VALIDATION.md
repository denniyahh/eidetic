---
phase: "06"
slug: "profiles-and-targets"
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2026-12-13"
---

# Phase 06 — Validation Strategy

## Test Infrastructure

| Property | Value |
| --- | --- |
| Framework | Rust unit and CLI integration tests through cargo-nextest |
| Config file | `.config/nextest.toml` |
| Quick run | `cargo nextest run --locked --no-tests=fail -E 'test(profiles)'` |
| Full suite | `cargo nextest run --locked --no-tests=fail` |
| Estimated runtime | Measure during execution |

## Sampling Rate

- Run each task's focused nextest command before and after implementing its behavior.
- Run the full suite after each wave and before phase verification.
- Treat zero selected tests, build errors, and timeouts as failures to verify the planned assertion.

## Per-Task Verification Map

| Task | Wave | Requirement | Test in tests/e2e_lifecycle.rs | Evidence and failing control |
| --- | --- | --- | --- | --- |
| 06-01-01 | 1 | PROF-01 | `test_profiles_resolve_standalone` | Standalone CLI resolves without targets. Separate syntax, unknown-field, size, and non-regular input controls reject with empty stdout and pass after one change. The size control accepts exactly 1 MiB and rejects one extra byte. The directory control is bounded. T-06-01, T-06-03. |
| 06-01-02 | 1 | PROF-01 | `test_profiles_resolve_linked` | Exact older pin, multi-hop and local origins, omission. Restore the broken edge or duplicate to prove the valid case succeeds. T-06-02. |
| 06-02-01 | 2 | PROF-02 | `test_profiles_target_history` | Equal labels and shared assignment preserve separate ordered histories. Reject and repair missing current and historical pins, duplicate target and within-target record IDs, and unknown target selection in separate runs. T-06-04, T-06-05. |
| 06-02-02 | 2 | PROF-01, PROF-02 | `test_profiles_target_intent_origins` | A6 intent comparison with text/JSON origins. Remove only the VM override to make it inherit. |
| 06-03-01 | 3 | PROF-02 | `test_profiles_preview_three_way` | Three inputs and compatible/incompatible outcomes including omissions. Repair only the proposed value to clear the conflict. Verify a valid empty preview and separately reject and restore unknown base and proposed revisions. T-06-06. |
| 06-03-02 | 3 | PROF-02 | `test_profiles_preview_target_impact` | A7 exact target paths and independent history. Change only the current assignment to remove a target from impact. Detect and restore one planted file change, then demonstrate that preview leaves the tree intact. T-06-07. |

Each plan records the exact command and checks the named assertion in RED before implementing the behavior. Test scaffolds are created in their implementation tasks.

## Wave 0 Requirements

The existing Rust and nextest infrastructure supports the phase. Author each test in its implementation task before the behavior.

## Manual-Only Verifications

The specified Phase 6 behaviors are automatable with synthetic declarations. Live multi-machine acceptance belongs to Phase 13.

## Validation Sign-Off

- [ ] Every task has an automated command and a stated failing assertion.
- [ ] Focused tests and full suite pass during execution.
- [ ] Nyquist validation completed.

**Approval:** pending execution
