---
phase: 07-canonical-representation-and-privacy
fixed_at: 2026-12-23T20:26:26Z
review_path: 07-REVIEW.md
iteration: 1
findings_in_scope: 2
fixed: 2
skipped: 0
status: all_fixed
source_commit: 4825482af3c38fb7fefd251530311fd62bdf06bc
---

# Phase 07 Review Fixes

Both findings are tracked in [Eidetic issue #8](https://github.com/denniyahh/eidetic/issues/8).

## Fixed Issues

### WR-01: Coverage disappears for an observed scope without declarations

**Files modified:** `src/records/model.rs`, `src/records/tests/export.rs`, `tests/phase07_properties.rs`

**Commit:** `1f8934e0c1a8adff5be0f4136a373a5faf9a0e7f`

The projection records unavailable coverage for observed scopes without a declaration. It keeps declared statuses and downgrades complete coverage when an unresolved identity is present. The export example exercises a missing scope alongside declared coverage in JSON and text. The generated coverage property checks that the missing scope is reported and that the one-sided observation remains uncertain.

Without the projection change, the two locked nextest assertions failed with exit 100. With the new projection, both passed with exit 0.

### WR-02: Versioned record ordering depends on enum declaration order

**Files modified:** `src/records/model.rs`, `src/records/tests/comparison.rs`, `tests/phase07_properties.rs`

**Commit:** `4825482af3c38fb7fefd251530311fd62bdf06bc`

Explicit enum discriminants pin the existing canonical version 1 key order. A four-record known answer pins the exact bytes, and the generated property compares record order with the normalized identifiers.

Reversing only the order of the `Scope` declarations made both locked nextest assertions fail with exit 100. Assigning explicit ranks with the declarations still reversed restored both assertions. The original declaration order was restored before committing the ranks and tests.

## Verification

The isolated review-fix worktree on the Linux host passed all 14 focused Phase 07 tests at the source recorded above. Formatting, locked Clippy over all targets, cargo-machete, the cached offline dependency audit, and the signed commit hooks passed. The full repository rerun is part of the subsequent phase verification.

Independent re-review checked both repairs at `4825482` against the implementation and retained control logs. Both findings are resolved. The reviewer found no new blocker in the repair diff.

The full locked GSD regression passed on the Linux host at `4825482`, with 629 unit tests, 207 lifecycle tests and 4 properties passing, plus one existing ignored unit test. The exact locked property wildcard passed 4/4 again. The first regression invocation reused artifacts whose embedded path pointed at the deleted review worktree. A named failing lifecycle case passed when rebuilt with a fresh Cargo target directory. The full fresh-target rerun then passed. Source and fixtures were identical across the two runs.
