---
phase: "10"
slug: "semantic-diffs-and-profile-editing"
status: verified
threats_open: 0
asvs_level: 1
register_authored_at_plan_time: true
created: "2027-01-01"
---

# Phase 10 — Security

## Trust Boundaries

The CLI accepts local declarations, mappings and saved evidence. Screen values before display and adoption. Recheck the reviewed proposal before creating a new user-selected file. CI validates the published workflow and the documented CLI journey.

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|---|---|---|---|---|---|---|
| T-10-01 | Information disclosure | src/main.rs and src/profiles/diff.rs | high | mitigate | Intercept new-path parser errors and sanitize IDs and values before rendering. Verify a present synthetic marker never appears on either stream. src/main.rs:69–96 and src/profiles/diff.rs:616–677 screen parser output, keys and values. Marker checks at tests/e2e_lifecycle.rs:1278–1358. | closed |
| T-10-02 | Tampering | src/profiles/diff.rs | high | mitigate | Require validated exact pin pairs, checked ancestry and assignment equality. Test reordered history and invalid expected pins. src/profiles/diff.rs:540–570 checks pins. src/profiles/resolve.rs:101–118 resolves the assignment. | closed |
| T-10-03 | Tampering | src/scan/history/mod.rs | high | mitigate | Resolve both references using one checked reader and reject corrupt or incompatible captures. Validate by baseline/ID equivalence and invalid-body controls. src/scan/history/mod.rs:281–306 uses one reader. src/scan/history/codec.rs:108–119 validates catalog agreement. | closed |
| T-10-04 | Information disclosure | src/scan/history/compare.rs | high | mitigate | Reduce private proofs to typed gaps and expose only screened facts. Test moved roots, withheld names, duplicate identities and partial coverage. src/scan/history/compare.rs:450–473 limits absence. tests/phase10_properties.rs:1713–1810 exercises coverage loss. | closed |
| T-10-05 | Spoofing | src/profiles/diff.rs | high | mitigate | Compare the captured revision directly and label alternatives and supplied evidence. Test reassignment and wrong-revision controls. src/profiles/diff.rs:249–295,395–397 distinguishes supplied pin from hypothetical binding. | closed |
| T-10-06 | Tampering | src/profiles/evidence.rs | high | mitigate | Enforce bounded named objects, exact endpoints and conflict checks. Verify that missing, wrong-slot and contradictory mappings fail closed for adoption. src/profiles/evidence.rs:227–281,630–681 bounds edges and requires exact identity. | closed |
| T-10-07 | Tampering | src/profiles/diff/report.rs | medium | mitigate | Use exact typed filters, preserve applicable gaps and derive both renderers from one count pass. Check ambiguous names and empty selections. src/profiles/diff/report.rs:462–565 filters while retaining shared counts and gaps. | closed |
| T-10-08 | Information disclosure | src/profiles/diff.rs and src/profiles/evidence.rs | high | mitigate | Screen metadata, diagnostics and scalar selection before projection. Require positive marker controls across both formats and adoption eligibility. src/profiles/evidence.rs:668–737,1015–1025 screens selection and tests the control without screening. | closed |
| T-10-09 | Tampering | src/profiles/input.rs and src/profiles/edit.rs | high | mitigate | Append to original vectors, validate fresh IDs, enforce strict ancestry and reparse bounded bytes. Exercise preservation, cycles and label omission. src/profiles/edit.rs:155–176,219–247,304–322 checks ancestry and reparses the appended successor. | closed |
| T-10-10 | Information disclosure | src/profiles/edit.rs | high | mitigate | Reuse screened selection, check the entire declaration and serialize only a safe preview. Test unsafe unselected entries and parser errors. src/profiles/edit.rs:329–357 checks the whole declaration before rendering. | closed |
| T-10-11 | Tampering | src/profiles/edit.rs | high | mitigate | Require exact screened scalar and dependency endpoint validation. Change only the slot, representation, map or dependency and assert refusal or explicit uncertainty. src/profiles/evidence.rs:411–453,869–919 checks endpoints and unique mapped scalars. | closed |
| T-10-12 | Denial of service | src/profiles/edit/impact.rs | high | mitigate | Use checked expansion charges, iterative traversal and visited sets. Test wide and deep catalogs at and beyond the budget. src/profiles/preview.rs:174–178 and src/profiles/edit/impact.rs:122–132 bound traversal. | closed |
| T-10-13 | Tampering | src/profiles/edit.rs and src/profiles/save.rs | high | mitigate | Bind screened full inputs and candidate with sha2, reload and compare at the last controlled boundary. Test unrelated mutations and restoration. src/profiles/save.rs:99–102,132–147 reloads and compares the staged proposal. src/profiles/evidence.rs:959–965 binds the mapping. | closed |
| T-10-14 | Tampering | src/profiles/save.rs | high | mitigate | Stage privately, sync, persist_noclobber and distinguish failures after installation. Exercise links, alias, interruption and competing writers. src/profiles/save.rs:37–55,107–159 uses private staging, sync and exclusive installation. | closed |
| T-10-15 | Repudiation | docs/SPECIFICATION.md and tests/e2e_lifecycle.rs | medium | mitigate | Execute the documented journey, including token review, original pins and a stale refusal. Compare both human and JSON reports. tests/e2e_lifecycle.rs:551–725 exercises documented commands and stale confirmation. | closed |
| T-10-16 | Tampering | .github/workflows/property-tests.yml | high | mitigate | Require successful exit and positive counts per selection. Exercise the real scripts with empty, missing and failed synthetic Cargo calls. .github/workflows/property-tests.yml:149–169 and src/profiles/tests.rs:39–103 verify independent successful nonempty selections. | closed |
| T-10-SC | Tampering | Locked Cargo dependencies | high | mitigate | Keep Cargo.toml and Cargo.lock unchanged. Run locked checks. No installs. Any new install requires a legitimacy audit and blocking human verification for [ASSUMED] or [SUS]. Cargo.toml and Cargo.lock unchanged from 5ee0cb7. CI uses locked tests and pinned checkout. | closed |

## Accepted Risks Log

None accepted or transferred.

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|---|---|---|---|---|
| 2027-01-01 | 17 | 17 | 0 | gsd-security-auditor |

## Sign-Off

Static ASVS L1 mitigation verification at c3d8600 covered 15 high and two medium entries. The common supply-chain row counts once. No separate runtime audit was performed. Tests vary assignment and history independently. A permutation of multiple history rows was not verified.
