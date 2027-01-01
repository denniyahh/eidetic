---
phase: 10
fixed: 13
skipped: 0
head: c3d8600
---

# Phase 10 review fixes for issue #36

## Fixed Issues

### CR-01: A conflicting retained version can be adopted as a unique value

A Flatpak slot with conflicting versions still advertised `selectable: true`. Disabling the duplicate scope check reproduced the defect.

`issue36_duplicate_scope_cannot_certify_scalar` checks both row orders, text and JSON, preview and confirmation rejection, and confirmed copy when only one version is retained. A generated selection case also exercises conflicting versions.

### CR-02: Unobserved paths outside the scan can be reported as drift

A complete config scan described the unprobed `~/.customrc` as absent.

`issue36_absence_requires_identity_membership` checks a recorded absent config path, an existing path outside the fixed list, and an existing manifest outside the selected root. It confirms both scopes have complete coverage. The generated Flatpak property confirms the handling of complete and partial enumerated coverage.

### CR-03: A changed profile pin suppresses changes on the same target

Repinning the same target yielded `different-target` for an unchanged value.

`issue36_repin_preserves_fact_alignment` checks equal, changed and removed facts across a repin and unaligned facts for another target ID. The generated absent-side property varies coverage, population and target ID across revisions.

### CR-04: Adoption restrictions erase supported drift explanations

A unique safe `2.0+vendor` version yielded `observation-unavailable`.

`issue36_drift_is_independent_of_adoption` checks representable, plus and colon versions and an intentional match with duplicate dependencies between two unrelated keys. It asserts observed copy eligibility independently. The generated selection property checks that version suffixes rejected by edit still support a drift verdict.

### CR-05: Hypothetical mappings can advertise an impossible copy

An unassigned capture with a hypothetical edge advertised a source rejected by edit.

`issue36_hypothetical_binding_is_not_an_edit_source` checks an unassigned capture, a different hypothetical pin, and a hypothetical view of the exact historical pin with a successful copy. All three explain the observed drift.

### CR-06: Filtering by declaration key hides its mapping conflict

Filtering two competing fields by their shared declaration key returned zero rows.

`issue36_ambiguous_mapping_survives_key_filtering` checks both conflict shapes, each relevant key, an unrelated key, JSON counts and the text reason. The generated mapping-order property checks that conflicts never select a winning key.

### CR-07: Promotion accepts a value the selected descendant never set

An inherited Clang value was accepted for promotion from an empty leaf. Mutating promotion back to effective lookup reproduced the defect.

`test_profiles_edit_cli_issue36_promote_requires_local_set` covers local set, inherited set, omission and missing key in preview and confirmation. The generated ancestry property checks exact pins and confirms inherited copy still works.

### WR-01: Declared copy does not charge source evaluation to the shared budget

A declared copy whose independent source exceeded the total edit budget returned a preview.

`issue36_copy_source_shares_edit_budget` checks 9,999, 10,000 and 10,001 units. `property_edit_copy_source_charges_each_path_step` varies ancestry depth and width, checking success at the remaining budget and failure one unit below it.

### WR-02: CI can count ordinary tests as generated property coverage

With generated tests excluded from the real test binary, the old workflow selectors passed with 3 ordinary diff tests and 11 ordinary edit tests.

In the same control each replacement prefix selected zero tests and the shell exited 1 with the expected group diagnostic. Both generated groups passed in the targeted run.

### WR-03: The CI guard test runs every failure case but checks a random subset

The old property asserted a sampled subset, and its binary control used only the first selection. Changing just the final selection's simulated failure result from 7 to 0 made the new guard fail with `PROPTEST_CASES=1`.

The restored `profiles::tests::phase10_ci_guards` passed. It checks exit status and exact call prefix for all 21 selection and failure combinations and retains the existing guard-removal controls.

## Verification


- Baseline on Linux with the regression tests added to the requested base. Eight behavioral tests ran and failed at the expected assertions.
- Targeted Linux nextest ran 40 tests across Phase 10 properties, lifecycle CLI tests and binary unit tests with `PROPTEST_CASES=8`. All passed. The broader run preceded a behaviorally equivalent fixture borrow change from Clippy.
- The mutation run with `PROPTEST_CASES=1` selected the duplicate-scope, promotion and CI guard regressions. All three failed at the expected assertions. Mutation changes were restored before verification.
- `cargo fmt --all -- --check`, `git diff --check`, and `cargo clippy --locked --bin eidetic --test phase10_properties --test e2e_lifecycle -- -D warnings` passed.
- Exact-source instrumented Linux run via `cargo llvm-cov nextest` with `PROPTEST_CASES=1` selected 11 tests. All passed. Whole-file line coverage from that subset was 297/423 in `diff.rs`, 271/386 in `diff/report.rs`, 211/417 in `edit.rs`, 506/661 in `evidence.rs`, 144/321 in `profiles/mod.rs`, and 313/482 in `history/compare.rs`.
- The Phase 10 workflow retains the ten-minute timeout, test optimization level, single dedicated property case, and seven shell selections. The wildcard job retains its filters and case counts. Hosted runtime, the full post-wave checks, and publication are with the orchestrator.

## Decisions

- [auto] Duplicate counts make retained scalars in the affected scope ineligible for intent and copy because the stored count cannot identify the conflicting key. Factual comparisons and other scopes keep their evidence.
- [auto] Missing project paths stay unknown because retained evidence cannot establish that the specific path fell within the capture's roots, search depth and manifest rules.
- [auto] An explicit view of the exact historical pin can advertise the same selectable source as the historical view because edit uses that pin.
- [auto] Used the existing host SSH agent socket after the elevated shell omitted it. All signatures were verified.

## Fixed Issues

### CR-08: An ambiguous or uncopyable alternative silently becomes a missing provider

2bbe53902cb81c5a923afa3a5060f26e61d0f58c

- **Base evidence.** A clean direct Python binding regained a direct verdict when the competing Flatpak scope added a conflicting version. The same fallback occurred for an observed provider with an unparsed or withheld version. When only the alternative was present, a `2.0+vendor` version made the expected provider appear `required-observation-absent` despite the correspondence.
- **Fix.** An absent alternative permits the direct binding. A competing provider, a duplicate-affected scope, or an observed alternative without a screened unique scalar yields an ambiguous, unselectable binding. A screened unique scalar can justify explicit substitution. Declaration token grammar still gates copying a direct scalar.
- **Controls and adjacent behavior.** The CLI fixtures cover the expected and alternative roles in separate scopes, clean and duplicate evidence, an empty alternative population, a missing executable, an existing executable with an unparsed version, and an alternative whose value is withheld. The synthetic withheld value is absent from JSON and text, and copy rejects the binding. Plain, plus and colon versions all support substitution when the expected provider is absent. Removing the correspondence restores the direct absence reason for the complete Flatpak scope.
- **Generated invariant.** `property_diff_alternative_conflicts_cannot_enable_copy` varies retained versions and duplicate row order. CR-08 nextest selection passed 5 of 5 with four generated cases. Run `baa25b04-5101-4e3a-891d-bc0b5c0ed759`.

### CR-09: Single-runtime probes still certify absence for names they never checked

4dab3572717b02261a2d9797ef299b0d59d9aeee

- **Base evidence.** A complete Python probe emitted `python` but an edge for `python3` got `required-observation-absent`. The generated witness reduced to `python0` and showed the same false absence.
- **Fix.** Inferred absence requires a collector that enumerates its population. Python and Node each check one executable, so an unmatched identity remains unknown. Explicit fixed-path absence still counts. Missing projects outside selected roots stay unknown.
- **Controls and adjacent behavior.** Canonical Python and Node names retain their observed values and copy eligibility. Unmatched names on both complete scopes produce `observation-unavailable`. Complete empty Flatpak proves absence. The existing fixed-path, project and partial-scope tests also passed. The Linux executable fixture accounts for Python looking up `python3` while emitting `python`.
- **Generated invariant.** `property_diff_singleton_probes_do_not_enumerate_names` generates unmatched names for both probes while keeping canonical and enumerated controls. CR-09 nextest selection passed 4 of 4 with four generated cases. Run `fee2c655-f702-44fd-85da-5468e286e1f2`.

### CR-10: Dependency validation can still make a selectable observation impossible to copy

68d5aa22302f0a0122cf588b4d1bf6bf979f009b

- **Base evidence.** A duplicate on another revision left `selectable: true`. The generated test also failed with reversed and dangling edges. A dependency lookup beyond the edit work limit left diff advertising eligibility.
- **Fix.** Diff copy eligibility and edit use the same mapping-wide validation. Diff still reports dependencies for the explained side and explains the screened fact when other dependencies are invalid or the mapping-wide check exceeds its budget. The edit's remaining work budget still includes destination and preview work.
- **Controls and adjacent behavior.** Duplicate, reversed and self edges, missing keys and missing revisions outside the explained revision block copy with exit 2 and `profiles.edit.invalid-dependencies`. Removing each invalid edge restores selection and successful preview. Local dependency evidence remains known and the drift reason is stable. The 4,900-entry and 5,000-entry dependency fixtures respectively preserve eligibility and disable it, with the latter returning `profiles.preview-too-large` for edit while diff still succeeds.
- **Generated invariant.** `property_edit_dependency_validity_does_not_depend_on_explained_revision` varies versions and invalid edge shapes. CR-10 nextest selection passed 5 of 5 with four generated cases. Run `92f8b3da-780c-4aee-85ed-d02fe740a48b`.
