---
phase: 10-semantic-diffs-and-profile-editing
reviewed: 2027-01-01T10:34:50Z
reviewed_head: c3d86001a69b5b60ba03407944a8a3b571bac7fc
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
  critical: 0
  warning: 0
  info: 0
  total: 0
  necessity: 0
status: clean
---

# Phase 10 Code Re-review

## Summary

All 13 prior findings are addressed at `c3d8600`. No new functional or compatibility defects were found in the reviewed scope. The workspace matched all 19 files in `5ee0cb7..c3d8600`, and `git diff --check 5ee0cb7 c3d8600` passed.

I traced the three files changed since `9c2f6fd` through the saved comparison, intent explanation and observed copy paths. The other 16 scoped files were unchanged from the previous pass. I checked the [fix record](10-REVIEW-FIX.md) against the implementation and regression test definitions. This verdict covers source review. I did not run builds, tests or hosted CI in this pass.

| Prior finding | Closure evidence at the reviewed head |
| --- | --- |
| CR-08 | `src/profiles/evidence.rs:555-569,589-650,668-699` distinguishes missing evidence from competing, duplicate, withheld and unavailable provider values. Safe unique versions with `+` or `:` can support a provisional substitution. Only a direct representable value can be copied. `tests/phase10_properties.rs:503-710,1416-1420` covers both provider roles, a missing provider, duplicate order and removing the correspondence. |
| CR-09 | `src/profiles/evidence.rs:513-534` limits implicit absence to enumerated populations. `src/profiles/diff.rs:391-394` also requires eligible coverage. `tests/phase10_properties.rs:898-940,1423-1430` contrasts canonical Python and Node identities with unmatched names and a complete empty Flatpak scope. |
| CR-10 | `src/profiles/diff.rs:296-317` uses mapping-wide eligibility separately from each side's dependency report. Both paths call the same validator at `src/profiles/evidence.rs:399-423,876-877`. `tests/phase10_properties.rs:1049-1164,1433-1437` checks invalid remote edges, their removal, preserved local explanations and the work limit. A specific edit still charges destination resolution and impact against its remaining budget. |
| CR-01 | `src/profiles/evidence.rs:311-321,686-699` checks the selected side's duplicate counts. The conflicting slot and both observation orders are covered at `tests/phase10_properties.rs:713-817`. |
| CR-02 | Fixed paths require recorded absence. Missing projects stay unknown at `src/profiles/evidence.rs:513-534`. The out-of-scope path controls are at `tests/phase10_properties.rs:820-896`. |
| CR-03 | `src/scan/history/compare.rs:628-632` uses the same stable target ID as history. `tests/phase10_properties.rs:943-999` covers equal, changed and removed facts across a repin and a distinct target control. |
| CR-04 | `src/profiles/diff.rs:395-404,456-468` separates direct factual comparison from adoption. `tests/phase10_properties.rs:1002-1047` covers version suffixes and invalid dependency evidence. |
| CR-05 | `src/profiles/diff.rs:318-321,348-351,395-397` checks the exact historical pin. `tests/phase10_properties.rs:1167-1224` covers unassigned, different and identical hypothetical pins. |
| CR-06 | `src/profiles/diff/report.rs:101-105,494-517,531-546` retains ambiguous explanations for each competing key. Both conflict shapes are exercised at `tests/phase10_properties.rs:1227-1284`. |
| CR-07 | `src/profiles/edit.rs:195-200,361-383` requires a local set for promotion. `tests/e2e_lifecycle.rs:19168-19216` checks preview and confirmation with and without one. |
| WR-01 | `src/profiles/edit.rs:305-322,361-393` charges source traversal and selection. `tests/phase10_properties.rs:2037-2112` checks the 10,000-unit boundary and inherited paths. |
| WR-02 | `.github/workflows/property-tests.yml:163-164` selects generated tests independently. `tests/phase10_properties.rs` contains 13 definitions per prefix, including the three new bounded property runners at lines 1401-1437. |
| WR-03 | `src/profiles/mod.rs:352-384` checks the status and exact call prefix for all seven selections and all three failure modes defined in `src/profiles/tests.rs:9-40`. |

## Narrative Findings (AI reviewer)

No open blockers or warnings.

---

_Reviewed: 2027-01-01T10:34:50Z_
_Reviewer: gsd-code-reviewer_
_Depth: deep_
