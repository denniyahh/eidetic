---
phase: 09-snapshots-and-history
reviewed: 2026-12-31T03:30:32Z
reviewed_head: ac874b22f8eb14f1f2d2004ac6bb019c103f5102
diff_base: 57c2dd4a697774cc5662f4389f99a24627d9b005
depth: deep
files_reviewed: 5
files_reviewed_list:
  - docs/SPECIFICATION.md
  - src/scan/history/scope.rs
  - src/scan/history/tests/historical_compare_cases.rs
  - src/scan/projects.rs
  - tests/e2e_lifecycle.rs
findings:
  critical: 0
  warning: 0
  info: 0
  total: 0
  necessity: 0
status: clean
---

# Phase 09 Code Re-review

## Summary

This pass reviewed the changes since [pass 2](09-REVIEW.pass-2.md). The code tree matched signed head `ac874b2` and passed `git diff --check`. No new material issues were found in the change range.

The project witness now records bounded numeric directory metadata from a nested root's parent to the selected outer root that supplies its label. Roots under home use home as their anchor. The decoder validates the parent topology, witness length and final anchor identity. A legacy capture without a required witness remains readable and cannot establish label compatibility. An observation over the witness bound records no project proof and cannot update a prior last-complete reference.

| Prior finding | Review result | Evidence |
| --- | --- | --- |
| CR-01 | Addressed | The rpm-ostree collector and retained decoder still share the slot and corresponding origin grammar. Both stored rpm grammar tests passed in the current-head test log. |
| CR-02 | Addressed | The HOME-relative witness remains required. The current-head unit tests passed the inherited-label and stable namespace controls, and the nested-root correction covers the remaining label-relative topology. |
| CR-03 | Addressed | The in-attempt executable witness was unchanged in this pass. Its same-directory reselection test passed at this head. |
| WR-01 | Addressed | Catalog staging still precedes final body installation. The rejection and no-orphan control passed at this head. |
| WR-02 | Addressed | Standalone baseline uncertainty recovery still requires checking the requested name-to-ID mapping. The documentation contract passed at this head. |
| CR-04 | Addressed | The targeted negative control failed on the old implementation. An independent disposable CLI probe confirmed that relocating a selected nested root beyond the parent walk limit emits `different-population`, no false removal, and two retained lineages. |

## Independent Regression Checks

- Removing a manifest from a stable, fully observed nested root reported one removal and advanced its last-complete reference.
- Relocating that nested root and recreating the old manifest outside the second effective walk preserved the old reference and did not report the still-present path as removed.
- Stripping the new witness fields from disposable retained captures exercised legacy decoding through the CLI. The comparison returned `unproven-population`, and a subsequent capture beyond the 32-ancestor witness bound left the previous last-complete reference intact.

The full locked suite for `ac874b2` was still running when inspected. Hosted and non-Linux runtime checks were outside this re-review.

## Narrative Findings (AI reviewer)

No new findings.
