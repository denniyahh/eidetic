---
phase: "10"
slug: "semantic-diffs-and-profile-editing"
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2026-12-31"
---

# Phase 10 — Validation Strategy

## Test Infrastructure

Use Rust, proptest and nextest with `.config/nextest.toml`. Isolate HOME, XDG state and providers in disposable fixtures. Measure runtime on first execution. Queue builds through the host cargo wrapper with a two-hour timeout.

## Sampling Rate

Run the relevant filtered command after each change. Prove the intended failure before the fix. Require a nonempty selection and successful exit separately per filter. After each wave run `cargo test --locked --test '*_properties'` and both CLI filters. Before verification run `cargo nextest run --locked --workspace --no-fail-fast --no-tests=fail` and project CI checks.

## Per-Task Verification Map

Provisional test groups pending plan task IDs. Every command targets new behavior.

| Group | Requirement | Behavior and control | Automated command | Status |
|---|---|---|---|---|
| Comparisons | DIFF-01 | A3 deny and restore, A5 replay after edit, A6 different pins, all four comparisons | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail test_diff_cli_` | pending |
| Evidence | DIFF-01 | Remove mapping or change slot, assert unknown. A9 marker control and equal counts in both formats | `cargo nextest run --locked --test phase10_properties --no-tests=fail diff_` | pending |
| Preview and save | DIFF-02 | A7 linked conflict and independent copy, all four operations, no preview writes, stale or occupied destination, concurrent saves, reopen | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail test_profiles_edit_cli_` | pending |
| Preservation | DIFF-02 | Generate acyclic and cyclic catalogs, unchanged source, unselected entries, pins and observations | `cargo nextest run --locked --test phase10_properties --no-tests=fail edit_` | pending |

## Wave 0 Requirements

- [ ] Add tests/phase10_properties.rs and extend tests/e2e_lifecycle.rs.
- [ ] Wire separate CI selections and prove each rejects zero tests and nonzero exits.
- [ ] Check synthetic secret absence across reports, diagnostics and newly adopted values.

## Manual-Only Verifications

No live operator data required. Automate the behaviors above.

## Validation Sign-Off

- [ ] Bind each task and threat to a check, with no three consecutive unverified tasks.
- [ ] Confirm all filters select tests, record latency and verify CI parity.
- [ ] Set nyquist_compliant only after validation.

Approval pending.
