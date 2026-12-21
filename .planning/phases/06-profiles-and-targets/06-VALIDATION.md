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
| 06-01-01 | 1 | PROF-01 | `test_profiles_resolve_standalone` | Assert the standalone wire contract, strict shape, acceptance at 64 ASCII characters and rejection at 65, both file-size limits, redacted diagnostics, and bounded directory and Unix named-pipe rejection. Repair each control independently. T-06-01, T-06-03. |
| 06-01-02 | 1 | PROF-01 | `test_profiles_resolve_linked` | Assert exact pins, preserved inherited omission provenance, descendant set, and shared ancestry. Reject and repair missing selections or parent edges, cycles, duplicate revisions, and duplicate local keys. T-06-02. |
| 06-02-01 | 2 | PROF-02 | `test_profiles_target_history` | Verify metadata, defaults, independent ordered histories and exact references. Exercise separate pin, duplicate, selection, kind and token controls. Task 1 exposes target, assignment and history. T-06-04, T-06-05. |
| 06-02-02 | 2 | PROF-01, PROF-02 | `test_profiles_target_intent_origins` | Require the intent field as the Task 2 RED assertion. Verify A6 laptop/VM intent and origins in text and JSON, including a single-variable repair by removing the VM override. |
| 06-03-01 | 3 | PROF-02 | `test_profiles_preview_three_way` | Verify child origins for retained and agreeing sets and omissions, 10,000 entries accepted and 10,001 rejected, typed three-way outputs, stable reasons, no-op, empty preview, unknown selections, and direct or descendant cyclic proposals with repaired controls. Impact arrays stay empty through Task 1. T-06-06, T-06-08. |
| 06-03-02 | 3 | PROF-02 | `test_profiles_preview_target_impact` | Require nonempty exact impact rows for RED. Verify direct and downstream paths, independent intent and declared history order via profiles target, preview JSON across permutations, and no filesystem change with a planted-change control. With 9,999 entries, accept one path step and reject two, then restore the direct assignment. T-06-07, T-06-08. |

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
