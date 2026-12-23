---
phase: 07
phase_name: "Canonical representation and privacy"
project: "Eidetic"
generated: "2026-12-23"
counts:
  decisions: 2
  lessons: 4
  patterns: 1
  surprises: 1
missing_artifacts:
  - "07-UAT.md"
---

# Phase 07 Learnings

## Decisions

### Version the comparable projection

Encode approved reproducible fields before hashing. Keep observation time, diagnostics, coverage and artifacts in a separate envelope or sink.

**Rationale:** Equivalent captures retain identical bytes when enumeration or capture metadata changes. Version incompatibility reports a reason before content comparison.

**Source:** [07-01-SUMMARY.md](07-01-SUMMARY.md)

### Authorize retention and export independently

Select eligible artifacts under an explicit policy before screening and retention. Require separate export intent and fields, and derive both reports from the selected redacted preview.

**Rationale:** The user can retain content locally while sharing a bounded view of the comparison.

**Source:** [07-02-SUMMARY.md](07-02-SUMMARY.md)

## Lessons

### Pin the order of a multi-record known answer

Test distinct versioned key axes in a fixed byte witness alongside generated permutations. Explicit v1 ranks protected the established ordering while enum declarations were reversed in the control.

**Context:** The single-record witness and permutation invariance could both pass after the ordering changed.

**Source:** [07-REVIEW-FIX.md](07-REVIEW-FIX.md)

### Keep observed scopes visible when declarations are absent

An approved scope can be observed even when both coverage declarations are missing. Report it as unavailable on both sides and keep any one-sided observation uncertain.

**Context:** A test that omitted coverage on just one side passed without detecting missing rows in both reports.

**Source:** [07-REVIEW-FIX.md](07-REVIEW-FIX.md)

### Check that the property runner executed tests

Check the harness summary as well as the command exit status. Filtering out every property reproduced a successful Cargo exit with zero tests, which the new guard rejected. The current workflow has one matching target. A mixed-result control showed that the guard accepts an empty target alongside a passing target if more targets are added.

**Source:** [PR #9 verification](07-VERIFICATION.md) and [Gemini review](../../reviews/phase-07-3b092a5/SUMMARY.md)

### Preserve unresolved observations in changes-only views

A comparison can have zero keyed changes and still contain an unidentified observation. Expose aggregate presence for each capture under Changes, subject to the same field selection and redaction as the keyed counts.

**Source:** [Issue #11](https://github.com/denniyahh/eidetic/issues/11) and [PR #9 verification](07-VERIFICATION.md)

## Patterns

### Pair generated cases with deterministic prerequisite controls

Test generated permutations and independent authorization choices through the same checked model used by the integration fixture. Include a deliberate failing witness for each prerequisite.

**When to use:** Use this pattern when different generated case budgets still need to exercise every denial predicate.

**Source:** [07-03-SUMMARY.md](07-03-SUMMARY.md)

## Surprises

### A shared Cargo target can keep a removed checkout path

A test executable reused from the review worktree looked for templates in that removed checkout. The named fixture-loading failure and full regression passed after building in an isolated target at the same commit.

**Impact:** Keep test targets isolated across temporary worktrees when fixtures depend on the compile-time manifest directory.

**Source:** [07-REVIEW-FIX.md](07-REVIEW-FIX.md)
