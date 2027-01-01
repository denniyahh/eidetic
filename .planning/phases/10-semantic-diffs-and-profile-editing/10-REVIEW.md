---
phase: 10-semantic-diffs-and-profile-editing
reviewed: 2027-01-01T09:35:32Z
reviewed_head: 9eaea3d4b5bf6832607562368082c623b06bb3cd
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
  critical: 7
  warning: 3
  info: 0
  total: 10
  necessity: 0
status: issues_found
---

# Phase 10 Code Review Report

## Summary

The 19 scoped files matched `9eaea3d` in the workspace. The main risks are adopting an arbitrary value from conflicting observations, inferring drift outside the collector's population and losing real changes when a target changes profile revisions.

This review traced D-01 through D-09 and DIFF-01/02 across CLI dispatch, history, mapping, rendering, editing, publication, documentation and CI. The two declaration preview checks below used the existing Linux executable and in-memory inputs. Its build provenance was not independently verified. The remaining findings use source traces and named test fixtures. No build, full suite, hosted CI or non-Linux runtime was run for this review.

## Narrative Findings (AI reviewer)

## Critical Issues

### CR-01: A conflicting retained version can be adopted as a unique value

**Severity:** BLOCKER

**File:** `src/profiles/evidence.rs:301-317,574-586,803-808`

**Issue:** `src/records/live.rs:616-642` retains the first encoded state when a single identity has conflicting observations. It records a scope-wide duplicate count. `src/scan/history/compare.rs:461-473` uses that count to block inferred absence, but the mapping code treats the surviving singleton as unique. The Flatpak fixture at `tests/phase10_properties.rs:909-926` produces versions `1.0` and `2.0` for the same `org.example.Other` slot. It asserts the result for a different app. Mapping the duplicate slot itself lets one arbitrary version drive a match, drift and a confirmed copy. This violates D-04 through D-06.

**Fix:** Carry ambiguity into the shared explanation and selection checks. When the retained format cannot identify which key conflicted, decline to certify unique scalar evidence within that scope. Keep independent factual comparisons and unaffected scopes available. Test the duplicate key itself in both renderers and copy, then remove only the competing row and require successful selection.

### CR-02: Unobserved paths outside the scan can be reported as drift

**Severity:** BLOCKER

**File:** `src/profiles/diff.rs:375-384,442-446`

**Issue:** A field edge for `config/user`, class `configuration`, name `~/.customrc`, null slot and field `presence` passes the generic label check in `src/profiles/evidence.rs:152-168`. A complete config scan never probes that path. It observes only the fixed list in `src/scan/presence.rs:29-43,66-67,106-121`. Nevertheless, the missing identity becomes `required-observation-absent` because the entire scope is eligible. Even an existing file can thus be called absent. An unselected project root or an excluded manifest has the same problem.

**Fix:** Require proof that the specific identity belongs to the retained population before inferring absence. For fixed lists use the recorded presence state and share the collector's membership rules. For project paths require proven root and search coverage or leave missing evidence unknown. Test a checked absent path, a path outside the list and an unscanned project root alongside complete enumerated package coverage.

### CR-03: A changed profile pin suppresses changes on the same target

**Severity:** BLOCKER

**File:** `src/scan/history/compare.rs:628-631,651-663`

**Issue:** The new path compares the entire `Target`, including profile and revision. The existing history comparison at line 150 uses `stable_id()` from `src/scan/history/mod.rs:52-58`. For the workstation upgrade from `base/r1` to `base/r2` in `tests/e2e_lifecycle.rs:3687-3735`, history reports Node changing from 22.1.0 to 22.2.0. The new diff instead produces `different-target` and two unaligned facts. Its reassignment test at `tests/e2e_lifecycle.rs:2710-2721` checks the pins only.

**Fix:** Use the same stable target comparison in both commands. Keep full pins for each side's intent and mapping checks. Exercise unchanged and changed values, disappearance after a repin and a control with a genuinely different target ID.

### CR-04: Adoption restrictions erase supported drift explanations

**Severity:** BLOCKER

**File:** `src/profiles/diff.rs:383-384,434-447`

**Issue:** The verdict uses `select_scalar`, which rejects a safe single version outside the declaration token grammar and every scalar when dependency evidence is invalid (`src/profiles/evidence.rs:579-609`). For example, a mapped Flatpak version `2.0+vendor` is a known retained value that differs from desired `1.0`. The CLI reports `observation-unavailable`. A duplicate dependency between two unrelated settings in the same revision likewise removes a proven compiler match. Neither condition changes the retained value or its direct field correspondence. The cases at `tests/phase10_properties.rs:699-730` check selection only.

**Fix:** Compare safe, unique mapped facts independently of adoption eligibility. Apply the declaration grammar and edit-specific dependency checks to selection. Test a representable version, a safe version containing `+` or `:`, and unrelated invalid dependencies. Preserve unknown verdicts for withheld, missing and genuinely ambiguous evidence.

### CR-05: Hypothetical mappings can advertise an impossible copy

**Severity:** BLOCKER

**File:** `src/profiles/diff.rs:294-314,374-384,435`

**Issue:** A local-unassigned capture compared to an explicit revision can have an exact hypothetical field mapping and a known scalar. The explanation marks it `selectable: true`. The only observed copy path rejects every local-unassigned capture at `src/profiles/evidence.rs:781-790` and checks only the historical revision at lines 791-808. The same mismatch occurs for a declared capture when the only edge belongs to a different hypothetical revision.

**Fix:** Derive selectability from the historical binding the editor can consume. Keep hypothetical explanations visible without offering an impossible selection. Cover unassigned captures, a different hypothetical pin, and a directly mapped historical pin with a successful copy control.

### CR-06: Filtering by declaration key hides its mapping conflict

**Severity:** BLOCKER

**File:** `src/profiles/diff.rs:407-410`, `src/profiles/diff/report.rs:486-512`

**Issue:** Two competing fields for `compiler` correctly produce `mapping-ambiguous` without filters, as in `tests/e2e_lifecycle.rs:2966-2974`. The ambiguous branch drops all associated declaration keys. With `--setting compiler`, neither the factual row nor its explanation passes the filter. Even adding `--reason mapping-ambiguous` gives no matching explanation. The key itself remains visible at lines 531-534 without the reason it could not be evaluated.

**Fix:** Retain the set of affected safe keys internally for filtering, without choosing a winning mapping. Keep the relevant unknown explanations and update counts once per displayed fact. Test competing fields for one key, competing keys for one field and an unrelated key in both formats.

### CR-07: Promotion accepts a value the selected descendant never set

**Severity:** BLOCKER

**File:** `src/profiles/edit.rs:195-199,349-361`

**Issue:** The specification at `docs/SPECIFICATION.md:435` requires the descendant's local value. After checking ancestry, promotion uses the same effective lookup as copy. In a Linux preview with `root/r1` setting GCC, `middle/r1` overriding it with Clang and an empty `leaf/r1`, promotion from leaf to root exited 0 and named middle as the source origin. Adding only a local Clang entry on leaf also exited 0 with leaf as origin. The first request could therefore publish an intermediate override to the shared baseline.

**Fix:** Require a local `Set` on the exact promotion source in addition to strict ancestry. Preserve inherited copy as tested at `tests/e2e_lifecycle.rs:18168-18204`. Exercise local set, inherited set, omission and missing key in promotion preview and confirmation.

## Warnings

### WR-01: Declared copy does not charge source evaluation to the shared budget

**Severity:** WARNING

**File:** `src/profiles/edit.rs:175-182,195-198,349-351`

**Issue:** Destination and successor resolution charge the 10,000-unit edit budget. Declared source resolution calls the unmetered resolver and promotion walks ancestry separately. With the same in-memory declaration, a 10,011-entry source and one-entry destination produced a preview with exit 0. Reversing their roles returned `profiles.preview-too-large` with exit 2. The documented bound at `docs/SPECIFICATION.md:444` includes entry scans and path steps.

**Fix:** Pass the remaining work counter into source selection and charge the source entries and ancestry actually inspected. Share the charged traversal where possible. Include just-under and just-over budget controls with an independent source.

### WR-02: CI can count ordinary tests as generated property coverage

**Severity:** WARNING

**File:** `.github/workflows/property-tests.yml:156-164`

**Issue:** The positive-count check accepts any matching test. The `edit_` filter includes plain tests compiled through the path imports at `tests/phase10_properties.rs:1115-1117,1554-1555`, including `edit_candidate_copy_replaces_in_place_and_preserves_vectors` and `edit_publication_boundaries`. The `diff_` filter also includes ordinary parser and fixture tests at lines 149, 462 and 547. Removing or renaming all generated edit or comparison invariants can leave both selections green.

**Fix:** Put generated cases under dedicated module paths or give them unique prefixes and select those groups explicitly. Exercise a failing control where the generated group is absent but the ordinary tests still pass.

### WR-03: The CI guard test runs every failure case but checks a random subset

**Severity:** WARNING

**File:** `tests/phase10_properties.rs:23-46`

**Issue:** All 21 combinations are executed before the property runner starts. Only randomly selected results are asserted. The dedicated job sets `PROPTEST_CASES=1` at `.github/workflows/property-tests.yml:140`, so that run checks one result. The binary control in `src/profiles/mod.rs:360-365` checks only the first selection. A regression isolated to another invocation can escape this check.

**Fix:** Assert status and exact call prefix for all 21 precomputed results deterministically. Keep generated tests for other input variations. Change the last selection's result in a control and require failure even with one property case.

---

_Reviewed: 2027-01-01T09:35:32Z_
_Reviewer: gsd-code-reviewer_
_Depth: deep_
