---
phase: "05"
slug: taxonomy-and-component-identity
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2026-12-13"
---

# Phase 05 — Validation strategy

Use Rust nextest with .config/nextest.toml and preserve JUnit evidence by task. At every task run the applicable command below, require a failing behavior control before implementation, then a passing rerun. After each wave run `cargo nextest run --workspace --all-targets --locked --no-tests=fail` with isolated fixtures. Before verification also run fmt, Clippy with warnings denied, machete and pinned cargo-deny. No runtime budget measured yet.

| Task ID | Requirement | Threat Ref | Behavior and controls | Command | Status |
|---|---|---|---|---|---|
| 05-01-1 | TAX-01 | T-05-01 | Compare help, isolated Fedora output and empty filesystem changes. | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(test_taxonomy_demo_reports_fedora)'` | Pending |
| 05-01-2 | TAX-01 | T-05-01 | Exercise all classes, restore each varied dimension and reject marker disclosure. | `cargo nextest run --locked --no-tests=fail -E 'test(taxonomy::classification) \| test(test_taxonomy_classes_preserve_unknowns)'` | Pending |
| 05-02-1 | TAX-02 | T-05-02 | Compare independent batches, vary one mutable attribute and restore it. | `cargo nextest run --locked --no-tests=fail -E 'test(test_taxonomy_upgrade_keeps_key) \| test(taxonomy::identity)'` | Pending |
| 05-02-2 | TAX-02, TAX-03 | T-05-02 | Separate slots and scopes, reverse duplicate inputs and restore a unique slot. | `cargo nextest run --locked --no-tests=fail -E 'test(taxonomy::identity) \| test(test_taxonomy_parallel_installs)'` | Pending |
| 05-03-1 | TAX-03 | T-05-03 | Remove and restore both endpoints of each edge separately. Keep named checks unverified. | `cargo nextest run --locked --no-tests=fail -E 'test(test_taxonomy_relationships_show_gaps) \| test(taxonomy::relationships)'` | Pending |
| 05-03-2 | TAX-01, TAX-02, TAX-03 | T-05-01, T-05-02, T-05-03 | Repeat both formats, permute the inputs and confirm isolation and unverified alternatives. | `cargo nextest run --locked --no-tests=fail -E 'test(taxonomy)'` | Pending |

At planning commit `c3f4347`, all six command lines passed `bash -n` and `cargo metadata --no-deps --format-version 1 --locked --offline` confirmed the ude binary and e2e_lifecycle test target. The six new tests are absent and their behavior remains unverified. For T-05-SC, verify unchanged Cargo.toml and Cargo.lock and run `mise run supply-chain` before closeout.

Exercise the real binary from a clean fixture with isolated HOME and XDG roots. Require empty host side effects, stable ordering under shuffled inputs, explicit gaps, consistent human and JSON content and failure diagnostics without raw input. Confirm exact test inventory and counts before marking each task complete.
