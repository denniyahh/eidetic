---
phase: 10-semantic-diffs-and-profile-editing
reviewed: 2027-01-01T10:01:34Z
reviewed_head: 9c2f6fdff63a1316501d8eb4e2a903caeb4f1019
diff_base: 5ee0cb7bae09a7a89deab5786983585d53150cc4
depth: deep
files_reviewed: 19
files_reviewed_list:
  - .github/workflows/property-tests.yml
  - README.md
  - docs/SPECIFICATION.md
  - src/cli/mod.rs
  - src/main.rs
  - src/profiles/diff.rs
  - src/profiles/diff/report.rs
  - src/profiles/edit.rs
  - src/profiles/edit/impact.rs
  - src/profiles/evidence.rs
  - src/profiles/input.rs
  - src/profiles/mod.rs
  - src/profiles/preview.rs
  - src/profiles/save.rs
  - src/profiles/tests.rs
  - src/scan/history/compare.rs
  - src/scan/history/mod.rs
  - tests/e2e_lifecycle.rs
  - tests/phase10_properties.rs
findings:
  critical: 3
  warning: 0
  info: 0
  total: 3
  necessity: 0
status: issues_found
---

# Phase 10 Code Re-review

## Summary

The 19 files in `5ee0cb7..9c2f6fd` matched the workspace. The fixes address the ten original examples. Three further cases still affect D-03 through D-06 and D-09. The most serious regression allows a direct copy when adding contradictory evidence about an alternative provider. Two other cases misreport desired-state drift or copy eligibility.

I compared the 11 files changed since `9eaea3d` with the original review and [fix record](10-REVIEW-FIX.md), traced the affected callers and inspected the regression tests. `git diff --check 5ee0cb7 9c2f6fd` passed. Two independent in-memory checks used the existing Linux executable, whose build provenance was not verified. The new findings below are source traces. I did not run builds, the full suite, hosted CI or non-Linux tests.

| Prior ID | Evidence for the original case at this head |
| --- | --- |
| CR-01 | `src/profiles/evidence.rs:311-321,634-647` checks the correct side's duplicate count for direct scalar selection. `tests/phase10_properties.rs:471-575` checks both orders and the single-value control. See CR-08 for alternative evidence. |
| CR-02 | `src/profiles/evidence.rs:487-502` requires recorded absence for fixed paths and leaves missing projects unknown. `tests/phase10_properties.rs:578-654` includes two existing paths outside coverage. See CR-09 for single-program probes. |
| CR-03 | `src/scan/history/compare.rs:628-632` now uses the same stable target ID as history. `tests/phase10_properties.rs:657-713` covers equal, changed, removed and different-target cases. |
| CR-04 | `src/profiles/diff.rs:392-401` separates direct comparison from adoption. `tests/phase10_properties.rs:716-761` checks version suffixes and duplicate dependencies. The alternative path still has a grammar check in CR-08. |
| CR-05 | `src/profiles/diff.rs:315-318,345-346,393-394` requires the supplied historical pin for selection. `tests/phase10_properties.rs:764-821` covers unassigned, different and identical hypothetical pins. |
| CR-06 | `src/profiles/diff/report.rs:101-105,494-517,531-546` filters by all affected keys without choosing one. `tests/phase10_properties.rs:824-881` covers both conflict shapes. |
| CR-07 | `src/profiles/edit.rs:195-200,361-383` requires a local set for promotion. My preview rejected an empty leaf with exit 2 and accepted the same leaf with a local set with exit 0. |
| WR-01 | `src/profiles/edit.rs:305-322,361-393` charges source traversal and lookup. With a one-entry destination, preview accepted 9,995 source entries at 10,000 total units and rejected 9,996 with `profiles.preview-too-large`. |
| WR-02 | `.github/workflows/property-tests.yml:163-164` and `src/profiles/tests.rs:9-17` now select the generated groups separately. I counted 11 `property_diff_` and 12 `property_edit_` definitions in `tests/phase10_properties.rs`. |
| WR-03 | `src/profiles/mod.rs:360-372` checks every selection and failure combination with its exact call prefix, independently of the generated case count. |

## Narrative Findings (AI reviewer)

## Critical Issues

### CR-08: An ambiguous or uncopyable alternative silently becomes a missing provider

**Severity:** BLOCKER

**File:** `src/profiles/evidence.rs:569-575,591-599,624-629,634-647`

**Issue:** With an explicit correspondence and both providers present, a unique alternative normally makes the binding ambiguous and blocks copy. Give the alternative a conflicting second version in its own scope, leaving the direct scope unchanged. The new duplicate check returns `None`, so `valid_alternative` returns `Ok(false)`. The expected side falls back to `Binding::Field` and its clean scalar becomes selectable. Adding conflicting evidence has enabled an edit. A related case occurs when only the alternative is present and its unique version is `2.0+vendor`. The token filter at line 571 discards this valid retained version (`src/records/live.rs:174`). The expected side can then report `required-observation-absent` under complete coverage instead of explaining the explicit substitution (`src/profiles/diff.rs:387-414,461-464`).

**Fix:** Distinguish a missing alternative from a present but ambiguous one. Check presence of both components before scalar extraction. Keep competing or indeterminate evidence unknown and unselectable. Use the screened unique scalar for correspondence and apply declaration grammar only when copying. Test two distinct scopes with both providers present before and after adding a duplicate. With only the alternative present, vary the suffix between plain, `+` and `:`, and remove the edge as a control.

### CR-09: Single-runtime probes still certify absence for names they never checked

**Severity:** BLOCKER

**File:** `src/profiles/evidence.rs:139-146,487-501`

**Issue:** The new absence rule treats every missing Python or Node identity as part of an enumerated population. These collectors each run one program and emit exactly the collector's name (`src/scan/tools.rs:63-90,511-525`). Python probes `python3` but records `python` (`src/records/live.rs:58,76`). A mapping for `python/system/language-runtimes`, name `python3`, null slot and field `versions` passes validation. A complete successful scan then yields `required-observation-absent` for that name at `src/profiles/diff.rs:388-391,461-464`. The scan never enumerated other names or versions.

**Fix:** Limit inferred absence to identities in a proven enumerated population. Treat a missing identity from a singleton probe as unknown or validate the specific collector name before accepting the edge. Cover the canonical Python and Node names, an unmatched name on each complete scope, and a complete empty Flatpak scope where inferred absence remains valid.

### CR-10: Dependency validation can still make a selectable observation impossible to copy

**Severity:** BLOCKER

**File:** `src/profiles/evidence.rs:378-396,616-629,827-832`

**Issue:** Diff validates only dependency edges touching the explained revision. Edit validates every edge in the same mapping. Consider a valid historical `team/r1` field with a unique version and two identical dependency edges entirely within `other/r1`. Both revisions and all keys exist. Diff skips both edges and advertises `selectable: true`. Any observed copy using that mapping rejects the duplicate with `profiles.edit.invalid-dependencies`. The regression test at `tests/phase10_properties.rs:716-761` puts the duplicate on the explained revision, so it misses this disagreement.

**Fix:** Use the same mapping-wide dependency validity for edit eligibility in both commands while keeping per-side dependency reporting and factual verdicts independent. Exercise duplicate, dangling and reversed edges on a different revision. Removing the sole invalid edge should restore selection and a successful copy without changing the drift verdict.

---

_Reviewed: 2027-01-01T10:01:34Z_
_Reviewer: gsd-code-reviewer_
_Depth: deep_
