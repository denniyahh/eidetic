---
phase: 07-canonical-representation-and-privacy
reviewed: 2026-12-23T20:10:00Z
source_commit: f728fd1e2ac366600886e3e62e606bb654716ba5
depth: deep
files_reviewed: 11
files_reviewed_list:
  - .github/workflows/property-tests.yml
  - src/main.rs
  - src/records/fixtures.rs
  - src/records/mod.rs
  - src/records/model.rs
  - src/records/report.rs
  - src/records/tests/comparison.rs
  - src/records/tests/export.rs
  - src/records/tests/privacy.rs
  - src/records/tests/tracer.rs
  - tests/phase07_properties.rs
findings:
  critical: 0
  warning: 2
  info: 0
  total: 2
  necessity: 0
status: issues_found
---

# Phase 07 Code Review

## Summary

Reviewed the committed Phase 07 diff and traced the fixture input through projection, comparison, the sanitizer, the retention sink, and both export renderers. The two findings concern explicit coverage reporting and the stability of versioned ordering. `cargo machete`, locked Clippy over all targets, and the cached offline dependency audit passed. The audit reported existing dependency warnings. Hosted workflow behavior remains unverified in this review.

## Narrative Findings (AI reviewer)

### WR-01: Coverage disappears for an observed scope without declarations

**Severity:** WARNING

**File:** `src/records/report.rs:91`

**Issue:** `coverage_rows` takes its scope keys solely from the two declared coverage maps. `project_capture` accepts an installation in a scope absent from these maps and retains the corresponding observation. If neither capture declares coverage for an observed scope, the selected export omits that scope entirely, including when other scopes have coverage rows. For a capture pair with a single observed scope and no declarations, JSON emits two empty arrays while text reports generic unavailability. Plan 07-02 calls for explicit unavailable coverage in both formats. The current export fixture supplies a declaration on one side, so it cannot detect the missing row when both sides omit it.

**Fix:** Populate safe coverage keys for observed scopes during projection, using `Unavailable` when the collector made no declaration. Keep declared statuses and the existing complete-coverage downgrade for unresolved identity. Test a pair with one observed scope missing declarations on both sides and another scope with declared coverage. Check that both formats retain the unavailable scope, and that missing coverage still cannot confirm removal.

### WR-02: Versioned record ordering depends on enum declaration order

**Severity:** WARNING

**File:** `src/records/model.rs:329`

**Issue:** The record sort uses `InstallationKey`'s derived `Ord`, which compares enum variant order. The `serde` identifiers used in the encoded key are independent of declaration order. Swapping two declarations in `Scope`, `Provider` or `Slot` can change the bytes for the same multirecord capture under version 1 while preserving all serialized identifiers. The fixed known-answer fixture in `src/records/tests/comparison.rs:56` has a single row, and the permutation property in `tests/phase07_properties.rs:148` accepts any consistent ordering. These checks do not catch a change to the established ordering.

**Fix:** Make the v1 canonical sort key explicit over the normalized identifiers or fixed rank values. Add a multirecord byte fixture with distinct scope, provider, and slot values so the versioned order has a known-answer assertion.
