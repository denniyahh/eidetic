---
phase: "05"
slug: taxonomy-and-component-identity
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-13"
---

# Phase 05 — Validation strategy

Use Rust nextest with `.config/nextest.toml` and preserve JUnit evidence by task. At every task run the applicable command below, require a failing behavior control before implementation, then a passing rerun. After each wave run `cargo nextest run --workspace --all-targets --locked --no-tests=fail` with isolated fixtures. Before verification also run fmt, Clippy with warnings denied, machete and pinned cargo-deny. No runtime budget measured yet.

| Task ID | Requirement | Threat Ref | Behavior and controls | Command | Status |
|---|---|---|---|---|---|
| 05-01-1 | TAX-01 | T-05-01 | Compare help, isolated Fedora output and empty filesystem changes. | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(test_taxonomy_demo_reports_fedora)'` | Covered |
| 05-01-2 | TAX-01 | T-05-01 | Exercise all classes, restore each varied dimension and reject marker disclosure. | `cargo nextest run --locked --no-tests=fail -E 'test(taxonomy::classification) \| test(test_taxonomy_classes_preserve_unknowns)'` | Covered |
| 05-02-1 | TAX-02 | T-05-02 | Compare independent batches, vary one mutable attribute and restore it. | `cargo nextest run --locked --no-tests=fail -E 'test(test_taxonomy_upgrade_keeps_key) \| test(taxonomy::identity)'` | Covered |
| 05-02-2 | TAX-02, TAX-03 | T-05-02 | Separate slots and scopes, reverse duplicate inputs and restore a unique slot. | `cargo nextest run --locked --no-tests=fail -E 'test(taxonomy::identity) \| test(test_taxonomy_parallel_installs)'` | Covered |
| 05-03-1 | TAX-03 | T-05-03 | Remove and restore both endpoints of each edge separately. Keep named checks unverified. | `cargo nextest run --locked --no-tests=fail -E 'test(test_taxonomy_relationships_show_gaps) \| test(taxonomy::relationships)'` | Covered |
| 05-03-2 | TAX-01, TAX-02, TAX-03 | T-05-01, T-05-02, T-05-03 | Repeat both formats, permute the inputs and confirm isolation and unverified alternatives. | `cargo nextest run --locked --no-tests=fail -E 'test(taxonomy)'` | Covered |

At `2105c85`, `cargo nextest run --locked --no-tests=fail -E 'test(taxonomy)'` exited 0 with 29 passing cases on Aurora Linux. The JUnit results cover all six task selections in order (1, 7, 9, 9, 10 and 29 overlapping cases) and all 19 test references in the three plan summaries. The CLI cases run `ude taxonomy demo` from `tests/e2e_lifecycle.rs`. Inline tests in `src/taxonomy/{classification,identity,relationships}.rs` exercise the corresponding evidence, identity and relationship controls. The plan summaries record the failed RED assertions and passing GREEN selections. The fresh report is at `.gsd/tdd-evidence/05-validation/2105c85.xml`.

Formatting, strict workspace Clippy and cargo-machete passed at `2105c85`. Pinned cargo-deny passed with the cached advisory database in a writable temporary directory and `--frozen`, with warnings for duplicate `syn` and yanked `serde` family versions. The retained Fedora workspace report at `.gsd/tdd-evidence/05-issue3/retry/full.xml` shows 818 passes with exit 0 at `2ee1169`. Source, tests, Cargo inputs and check configuration match `2105c85`.

This audit covers the synthetic demonstration. Native macOS execution and milestone acceptance remain unverified.

## Validation Audit 2026-12-13

| Metric | Count |
|---|---|
| Gaps found | 0 |
| Resolved | 0 |
| Escalated | 0 |
