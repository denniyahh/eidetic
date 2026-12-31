---
phase: 09-snapshots-and-history
reviewed: 2026-12-31T03:03:26Z
reviewed_head: f6f59da0e8cfa743c011f9f1ada3c0616a23caa3
diff_base: 8cbc9a5
depth: deep
files_reviewed: 39
files_reviewed_list:
  - .github/workflows/property-tests.yml
  - docs/SPECIFICATION.md
  - src/cli/mod.rs
  - src/main.rs
  - src/profiles/mod.rs
  - src/records/live.rs
  - src/records/mod.rs
  - src/records/model.rs
  - src/scan/coverage.rs
  - src/scan/history/codec.rs
  - src/scan/history/compare.rs
  - src/scan/history/mod.rs
  - src/scan/history/report.rs
  - src/scan/history/scope.rs
  - src/scan/history/store.rs
  - src/scan/history/tests.rs
  - src/scan/history/tests/generated_history_cases.rs
  - src/scan/history/tests/historical_compare_cases.rs
  - src/scan/history/tests/history_docs_cases.rs
  - src/scan/history/tests/last_complete_cases.rs
  - src/scan/history/tests/publication.rs
  - src/scan/history/tests/receipt_stability_cases.rs
  - src/scan/history/tests/unstable_observation_cases.rs
  - src/scan/history/tests/verification_cases.rs
  - src/scan/host.rs
  - src/scan/mod.rs
  - src/scan/packages.rs
  - src/scan/presence.rs
  - src/scan/projects.rs
  - src/scan/report.rs
  - src/scan/services.rs
  - src/scan/tests/docs.rs
  - src/scan/tests/packages.rs
  - src/scan/tests/presence.rs
  - src/scan/tests/projects.rs
  - src/scan/tests/tools.rs
  - src/scan/tools.rs
  - tests/e2e_lifecycle.rs
  - tests/phase09_properties.rs
findings:
  critical: 3
  warning: 2
  info: 0
  total: 5
  necessity: 0
status: issues_found
---

# Phase 09 Code Review

## Summary

The review traced the production collection, publication, decode and comparison paths, and checked the CI commands and specification against them. The full suite recorded 1,104 passes on this head. Three additional normal-entry CLI probes reproduced correctness failures in disposable Linux stores. The two warnings follow from code and documentation inspection. Hosted and non-Linux runtime behavior remain unverified.

## Narrative Findings (AI reviewer)

### CR-01: Published rpm-ostree captures can fail their own decoder

**Severity:** BLOCKER

**File:** `src/scan/history/codec.rs:285`

**Issue:** The retained decoder rejects each non-Flatpak item with a slot. The rpm-ostree collector uses slots for base removals and several other request kinds in `src/scan/packages.rs:119` and `src/scan/packages.rs:194`. A disposable CLI save using a synthetic booted deployment with a requested base removal returned exit 0 and published an item with slot `base-removal`. Comparing that committed ID to itself returned exit 2 with `history.invalid`. Naming that capture after the save also needs the same decoder through `src/scan/history/store.rs:535`.

**Fix:** Share the existing bounded rpm-ostree slot vocabulary with the retained decoder. Accept each legitimate fixed slot for the corresponding item role and keep rejecting unexpected combinations. Add a save-and-reopen regression covering the slotted request categories, alongside the existing unslotted and Flatpak cases.

### CR-02: A moved project root can prove removal at its old label

**Severity:** BLOCKER

**File:** `src/scan/projects.rs:211`

**Issue:** The project proof records directory identity, parent index and whether a root lies under home. The emitted label also depends on the root's exact location under home, through `src/scan/projects.rs:351`. An in-filesystem rename preserves the proof while changing the meaning of the item labels. In a disposable CLI test, I saved a root with `~/alpha/Cargo.toml`, moved that root to `~/beta`, recreated the old path with a manifest, and saved only the beta root. The comparison showed complete coverage on both sides with no gap and reported `~/alpha/Cargo.toml` removed while the path still existed outside the second requested scope. The equal proof also permits the new capture to replace the previous last-complete reference for that lineage.

**Fix:** Use a stable root-relative comparison identity or withhold comparability when the label mapping cannot be established from safe retained evidence. Preserve the prohibition on raw path metadata and path-derived fingerprints. Test relocated roots, nested root mappings and the legitimate complete-to-empty removal control.

### CR-03: Executable reselection inside one directory advances complete history

**Severity:** BLOCKER

**File:** `src/scan/host.rs:531`

**Issue:** `observe_tool` resolves an executable before and after a provider call, then discards the executable identity from the second lookup and compares parent-directory proofs only. A synthetic Python CLI fixture changed its selected symlink from a `python3.11` executable to a distinct `python3.12` executable in the same directory while the first version call ran. Save returned the old version as complete, with no instability reason, and advanced the Python last-complete reference. The selection changed during the observation even though the stable parent proof stayed equal.

**Fix:** Compare the resolved executable and its available file identity around the call using an in-memory witness. Send a witnessed change through the existing capped retry and partial-coverage path. Retain the parent-based lineage between separate stable observations so an ordinary runtime upgrade stays comparable. Verify both the same-directory retarget and a stable after-upgrade capture.

### WR-01: Catalog-size rejection leaves a body on every retry

**Severity:** WARNING

**File:** `src/scan/history/store.rs:594`

**Issue:** Publish installs and syncs the final snapshot body before staging and bounding the new catalog at line 598. If the new catalog exceeds its 8 MiB limit, it can reject the operation after the body is durably installed. The committed catalog remains below the limit, so repeatedly attempting the same save can install more orphan bodies. That is avoidable accumulation during a normal handled error.

**Fix:** Stage and sync the candidate catalog before installing the body. Keep catalog replacement as the visibility point after the body sync. Add a small deterministic size-bound test that checks the prior catalog and installed-body set when staging rejects the update.

### WR-02: Existing-capture naming needs different uncertainty recovery advice

**Severity:** WARNING

**File:** `docs/SPECIFICATION.md:372`

**Issue:** The storage instructions tell users to look up the ID after `history.uncertain-commit`. A standalone `history baseline NAME id:SNAPSHOT_ID` uses that same error through `src/scan/history/store.rs:533` and `src/scan/history/store.rs:538`. Its ID already exists even when the baseline is missing. Checking just the ID cannot establish whether the naming operation took effect.

**Fix:** Document that a standalone naming retry requires checking the requested baseline-to-ID mapping in the listing. Keep the capture-ID lookup advice for an uncertain save and add a documentation or fault-control assertion for the naming case.
