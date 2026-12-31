---
phase: 09-snapshots-and-history
reviewed: 2026-12-31T03:20:30Z
reviewed_head: 57c2dd4a697774cc5662f4389f99a24627d9b005
diff_base: f6f59da0e8cfa743c011f9f1ada3c0616a23caa3
depth: deep
files_reviewed: 13
files_reviewed_list:
  - docs/SPECIFICATION.md
  - src/scan/history/codec.rs
  - src/scan/history/compare.rs
  - src/scan/history/scope.rs
  - src/scan/history/store.rs
  - src/scan/history/tests.rs
  - src/scan/history/tests/generated_history_cases.rs
  - src/scan/history/tests/historical_compare_cases.rs
  - src/scan/history/tests/history_docs_cases.rs
  - src/scan/host.rs
  - src/scan/packages.rs
  - src/scan/projects.rs
  - tests/e2e_lifecycle.rs
findings:
  critical: 1
  warning: 0
  info: 0
  total: 1
  necessity: 0
status: issues_found
---

# Phase 09 Code Re-review

## Summary

This pass reviewed the changes since [pass 1](09-REVIEW.pass-1.md). The signed head was `57c2dd4`, and the change range passed `git diff --check`. The original five failing controls are recorded in `.gsd/tdd-evidence/09-08/review-fix-controls.log`. The full suite for this head was still running at the time of the review. Hosted and non-Linux runtime checks remain unverified.

| Prior finding | Review result | Evidence |
| --- | --- | --- |
| CR-01 | Addressed | The collector and decoder now share `RequestKind` for every legitimate rpm-ostree slot and its matching fixed origin. The normal-entry regression saves all six request kinds, compares the retained capture, and names it. The stored tests reject arbitrary slots and mismatched origins. |
| CR-02 | Partially addressed | The new ancestor witness covers roots under home, and legacy home-relative evidence cannot establish comparability. The regression exercises root and containing-directory renames and preserves the ordinary complete-to-empty positive case. The relocated nested-root case in CR-04 remains open. |
| CR-03 | Addressed | The executable witness stays in memory and observes reselection or a change to the selected file around the individual call. The cross-scan lineage still uses the parent identity. The same-directory reselection regression checks the last-complete pointer. |
| WR-01 | Addressed | Candidate catalog serialization and sync now precede the final body install. The catalog-size control checks the prior listing and installed bodies after retry. |
| WR-02 | Addressed | The specification distinguishes an uncertain save from uncertain standalone naming. The documentation control requires the exact baseline-to-capture mapping check. |

## Narrative Findings (AI reviewer)

### CR-04: Nested project roots outside home retain an incorrect label proof after relocation

**Severity:** BLOCKER

**File:** `src/scan/projects.rs:223`

**Issue:** The namespace witness is only recorded when the label starts at home. A nested root outside home receives a label relative to an outer selected root in `src/scan/projects.rs:392`. The nested root's exact placement determines that relative label, while the retained proof only records its inode and selected parent index. `src/scan/history/scope.rs:253` qualifies the proof even when the witness is absent. In a disposable CLI probe at this head, a capture selected an outer root and its depth-four child `alpha`, so the child's manifest was beyond the outer root's walk limit. I renamed the child directory to `beta`, independently recreated the old manifest, and saved the outer root with the `beta` child. Both observations were complete. The comparison reported no gap and marked the original manifest removed, despite that file still existing outside the effective second walk. The second capture also replaced the prior last-complete pointer.

**Fix:** Witness the namespace from a nested root's parent through the selected outer root that supplies its label. Keep the bounded numeric representation. Treat older nested-root evidence without the witness as unproven for comparisons, as with legacy home-relative evidence. Add the depth-limit and relocated-child regression alongside a comparable empty positive case.
