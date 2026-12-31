---
phase: 09-snapshots-and-history
verified: 2026-12-31T03:42:00Z
status: passed
score: 32/32 must-haves verified
implementation_head: ac874b22f8eb14f1f2d2004ac6bb019c103f5102
behavior_unverified: 0
overrides_applied: 0
decision_coverage:
  honored: 8
  total: 8
  not_honored: []
covered_files: [
    ".github/workflows/property-tests.yml",
    ".planning/phases/09-snapshots-and-history/09-01-PLAN.md",
    ".planning/phases/09-snapshots-and-history/09-01-SUMMARY.md",
    ".planning/phases/09-snapshots-and-history/09-02-PLAN.md",
    ".planning/phases/09-snapshots-and-history/09-02-SUMMARY.md",
    ".planning/phases/09-snapshots-and-history/09-03-PLAN.md",
    ".planning/phases/09-snapshots-and-history/09-03-SUMMARY.md",
    ".planning/phases/09-snapshots-and-history/09-04-PLAN.md",
    ".planning/phases/09-snapshots-and-history/09-04-SUMMARY.md",
    ".planning/phases/09-snapshots-and-history/09-05-PLAN.md",
    ".planning/phases/09-snapshots-and-history/09-05-SUMMARY.md",
    ".planning/phases/09-snapshots-and-history/09-06-PLAN.md",
    ".planning/phases/09-snapshots-and-history/09-06-SUMMARY.md",
    ".planning/phases/09-snapshots-and-history/09-07-PLAN.md",
    ".planning/phases/09-snapshots-and-history/09-07-SUMMARY.md",
    ".planning/phases/09-snapshots-and-history/09-08-PLAN.md",
    ".planning/phases/09-snapshots-and-history/09-08-SUMMARY.md",
    ".planning/phases/09-snapshots-and-history/09-CONTEXT.md",
    ".planning/phases/09-snapshots-and-history/09-REVIEW-DISPOSITION.md",
    ".planning/phases/09-snapshots-and-history/09-REVIEW-FIX.md",
    ".planning/phases/09-snapshots-and-history/09-REVIEW.md",
    ".planning/phases/09-snapshots-and-history/09-SECURITY.md",
    "docs/PRD-v0.1.md",
    "docs/SPECIFICATION.md",
    "src/cli/mod.rs",
    "src/main.rs",
    "src/profiles/mod.rs",
    "src/records/live.rs",
    "src/records/mod.rs",
    "src/records/model.rs",
    "src/scan/coverage.rs",
    "src/scan/history/codec.rs",
    "src/scan/history/compare.rs",
    "src/scan/history/mod.rs",
    "src/scan/history/report.rs",
    "src/scan/history/scope.rs",
    "src/scan/history/store.rs",
    "src/scan/history/tests.rs",
    "src/scan/history/tests/generated_history_cases.rs",
    "src/scan/history/tests/historical_compare_cases.rs",
    "src/scan/history/tests/history_docs_cases.rs",
    "src/scan/history/tests/last_complete_cases.rs",
    "src/scan/history/tests/publication.rs",
    "src/scan/history/tests/receipt_stability_cases.rs",
    "src/scan/history/tests/unstable_observation_cases.rs",
    "src/scan/history/tests/verification_cases.rs",
    "src/scan/host.rs",
    "src/scan/mod.rs",
    "src/scan/packages.rs",
    "src/scan/presence.rs",
    "src/scan/projects.rs",
    "src/scan/report.rs",
    "src/scan/services.rs",
    "src/scan/tests/docs.rs",
    "src/scan/tests/packages.rs",
    "src/scan/tests/presence.rs",
    "src/scan/tests/projects.rs",
    "src/scan/tests/tools.rs",
    "src/scan/tools.rs",
    "tests/e2e_lifecycle.rs",
    "tests/phase09_properties.rs"
  ]
covered_digest: "v5:sha256:98f90dfb7f02e2c401611eeec638ae6d2a1e3be289da2226b7711b1d901b700a"
---

# Phase 09 Verification

**Goal** Save comparable observations that survive interruptions.

**Verdict** Passed at signed implementation `ac874b22f8eb14f1f2d2004ac6bb019c103f5102`.

## Goal and requirements

| Contract | Result | Evidence |
| --- | --- | --- |
| HIST-01, A4 | Verified | The real CLI saves screened immutable observations, pins validated assignments and names committed IDs. Publication tests cover interruption before catalog replacement, concurrent writer exclusion, reader generation changes, interrupted first-save bootstrap and a resolvable candidate after uncertain sync. The unstable receipt test verifies partial coverage, preserved previous complete history and progress in an unaffected scope. |
| HIST-02, A5 | Verified | The real CLI resolves mixed saved ID and baseline references from one checked catalog. The acceptance test verifies byte-identical prior comparisons in both formats after a profile edit and third save. Complete empty scopes can advance. Unproven, incompatible or incomplete scope evidence cannot establish removal. |

The requirements traceability rows agree with the eight plans and the two roadmap success criteria. No Phase 09 requirement is orphaned.

## Plan truths and artifacts

All 30 plan truths and both roadmap criteria have implementation and behavioral evidence. The artifact query passed all 18 declarations, including repeated declarations of shared files.

| Plan | Verified observations and implementation |
| --- | --- |
| 09-01 | Ordinary scan takes the print-only path in `src/scan/mod.rs:280–316`. Explicit save and history list use the committed store. Lifecycle checks cover independent reopen, empty list without creation and equal digests with independent IDs. Publication checks establish sequence order under tied and decreasing clocks. Linux save/history dispatch and the typed unsupported branch are explicit at `src/scan/mod.rs:253–295`. |
| 09-02 | `history::save` resolves the screened declaration once through `profiles::history_pin`. A saved target and pin are independent of the item digest. `src/scan/history/codec.rs:108–203` validates version, membership, ordered known scopes, screened values, accounting, digest, summary and exact committed coverage. Lifecycle and codec controls check bad pins, malformed or incompatible bodies, valid partial Flatpak, and all six rpm-ostree request roles. |
| 09-03 | `src/scan/history/store.rs:311–372, 492–610` handles missing bootstrap generations, nonblocking writer locking, existing-name rejection, bounded staging, body synchronization, atomic catalog visibility and uncertain final sync. Paused writers and active readers exercise both previous and new views. Naming partial evidence retains coverage. Collision, clock, overflow, no-clobber, interrupted bootstrap and retry outcomes pass. |
| 09-04 | `projects::read_evidence` observes effective roots and numeric label namespaces. Scope eligibility uses final projected coverage in `history::complete_scopes` and checked lineage in `store::Catalog::latest_complete`. Tests cover complete empty, missing, failed, excluded, unsupported, privacy-downgraded and partial observations. Home and outside-HOME nested relocation controls suppress false removals and preserve prior references, while stable complete-to-empty observations still report real removals. |
| 09-05 | `scan::tools`, `scan::packages` and `scan::services` feed bounded installation and program observations through `ProviderWork` and role-checked proof in `history::valid_scope_proof`. Tests cover configurable relocation, stable empty or absent populations, fixed-provider independence, ambiguous programs and mid-command replacement. Public reports expose coverage and safe references rather than private numeric witnesses. |
| 09-06 | `src/scan/host.rs:219–304` bounds the second receipt attempt by the original budget and verifies the named and opened file. Homebrew calls it through the existing work allowance. Receipt tests cover the exact byte limit, deadline expiration, replacement and unrecovered instability. Typed reasons persist in the checked body and a healthy scope advances while the unstable scope keeps its earlier complete reference. |
| 09-07 | `src/scan/history/mod.rs:249–270` resolves both endpoints against one reader and dispatches checked bodies to `compare::between`. At `src/scan/history/compare.rs:128–253`, the comparator checks representation, target and population before aligning records. The missing side must establish absence before a known removal. Tests cover equal digests with differing populations, legacy unproven labels, incomplete scopes, unavailable values, malformed selectors and reopened A5 comparisons. The same comparison model renders both formats. |
| 09-08 | `.github/workflows/property-tests.yml` invokes the named generated target and an independent `test_history_cli_` selection with `pipefail` and positive counts. The shell contract tests reject missing targets, empty selections and nonzero Cargo exits after passing-looking output. The property target and in-process companion cover committed identity, collision, partial evidence and reproducibility. The executable contract reads specification syntax, defaults, limits and recovery advice. |

## Wiring and data flow

The pathname matcher reported false negatives on the 15 link declarations because Rust uses modules and symbol names and Cargo uses target names. I verified these links from source and runtime output.

| Link group | Actual connection |
| --- | --- |
| CLI, save, list and names | `main` dispatches to `scan::run` and `scan::run_history`. `history::save`, `list` and `name_baseline` use the same catalog format through `Writer` and `Reader`. |
| Assignment and body decoding | `profiles::history_pin` returns screened target, profile and revision values for the capture. `Store::read_capture` looks up the committed entry and calls `codec::decode` before an observation reaches comparison. |
| Source and coverage | Project root and provider witnesses flow through `Collected` into `acquire` and through private proof into retained coverage. `Writer::publish` derives per-capture complete memberships from final projected coverage. Catalog publication calls `latest_complete` and installs the updated references with the capture. |
| Receipt and comparison | Homebrew consumes the receipt helper's stability result as typed coverage. The codec reads and validates the same reason type. The comparator uses retained evidence and normal record pairing to populate the shared text/JSON comparison model. |
| Workflow and tests | The two Linux workflow steps name the Cargo targets and filters that correspond to the generated properties and CLI fixtures. The workflow contract exercises the actual step bodies. |

## Behavioral checks

The accepted full Linux run used `cargo test --workspace --locked -- --test-threads=1`. The suite head file and current Git head agree. The suite log records **1,114 passed, 0 failed and 2 intentional ignores** across seven targets. The ignored unit entries are subprocess helpers exercised by their owning tests.

I independently reran four named cases using the executable paths recorded in the full-suite log. Each passed and finished within ten seconds.

| Behavior | Exact test | Result |
| --- | --- | --- |
| First save can recover after interruption | `scan::history::tests::publication_bootstrap_reopens_empty_and_retries` | One pass. The orphan remains invisible and a later writer commits. |
| An unstable receipt preserves the prior complete scope | `scan::history::tests::unstable_observation_cases::unresolved_receipt_preserves_the_prior_complete_snapshot` | One pass. Partial coverage and an unaffected scope are verified. |
| Saved comparison and pins survive edits | `test_history_cli_compare_survives_later_edits` | One pass. The test compares both formats before and after a later capture. |
| A nested root relocation beyond the outer depth cap cannot prove absence | `test_history_cli_moved_nested_roots_withhold_removals_beyond_outer_walk` | One pass. The recreated old label yields no false removal. Stable empty evidence still proves removal. |

The report cross-checks the exact source and final suite log at `.gsd/tdd-evidence/09-08/review-fix-final-suite-head` and `.gsd/tdd-evidence/09-08/review-fix-final-suite.log`. No separate phase probe scripts or human checks were declared.

## Prohibitions and negative controls

| Guard | Verified enforcement |
| --- | --- |
| Ordinary scans create no retained history | The ordinary path cannot enter the writer and the save/list lifecycle cases compare the disposable filesystem before and after ordinary scanning and an empty list. |
| History excludes raw host paths and detected secret values | The writer encodes the screened projection. Reopen validates field roles and screens retained values before producing a report. The saved-body, lifecycle and generated controls exercise synthetic markers, rejected paths and withheld values. This evidence covers the declared screening rules. |
| Coverage gaps never establish removal | The comparator suppresses changes when population alignment fails and requires complete missing-side coverage for removal. The generated removal guard and relocated-root lifecycle controls distinguish a true removal from a gap. |

The final security audit has zero open threats. The final review identifies the same implementation head and the disposition ledger has zero open findings. The retained cases cover the publication reader race in #22, all rpm-ostree request slots in #23, root relocation in #24, selected executable changes in #25, bounded catalog rejection without installing another body in #26, and baseline recovery instructions in #27.

## Decision coverage and evidence limits

All eight trackable locked decisions are represented in the implementation, tests and specification. All 18 artifact declarations were substantive and wired. The changed-source scan found no unresolved debt markers or executable stubs. No override or human sign-off was used.

The observed runtime is local Linux using disposable fixtures. macOS and Windows evidence consists of compile checks. Hosted CI runtime is pending. Interruption evidence applies to the controlled process and rename scenarios. Power-loss durability depends on the documented filesystem synchronization guarantees.

**Human verification required** None for the scoped Phase 09 criteria.

## Draft PR review follow-up

The Claude and agy review of [PR #28](https://github.com/denniyahh/eidetic/pull/28) covered `97019c1`. The five reproduced findings are tracked in [issue #29](https://github.com/denniyahh/eidetic/issues/29) and fixed at `bd3bcb461bc40f774ff2ac11c9756d23de35ad0e`.

| Invariant | Verification on the fix |
| --- | --- |
| A missing item from incomplete coverage can remain uncertain even when the other capture explicitly saw absence. | Generated cases check both comparison directions and suppress an absent-to-missing row if the missing side is complete. |
| A stable project population retains one latest complete reference across unrelated directory edits. | Generated cases distinguish stable screened labels from moved labels. CLI fixtures cover HOME and nested roots, and the existing relocation controls still withhold removals. |
| A rejected save leaves history unopened. | An invalid-root CLI fixture checks the exit diagnostic and the absence of a new application state directory. |
| A normal application parent still protects private history. | A 0755 parent permits empty listing, save and baseline naming. Group-writable and symlink parents and a broad history directory remain refused. |
| Future catalog and body formats report incompatibility. | Generated and CLI cases exercise a future version with extra fields and a current version with forbidden fields. |

The exact fix commit passed 29 focused checks and the full locked Linux suite with 1,121 passing tests and two intentional ignores. Formatting, workspace Clippy, dependency use and the pre-push dependency policy checks passed. All six GitHub checks passed, including the [independent history CLI and named property steps](https://github.com/denniyahh/eidetic/actions/runs/52958581646/job/163965553132). The updated PR head is a draft. The external reports describe the earlier reviewed head.

## Merge verification

Issue #30 separated project metadata probes from walked entries. The new regression failed on `bd3bcb4` and passed at `0979279` for shallow roots, deep disjoint roots, shared ancestors, and true overflow. The existing retry properties passed. The original 19,648-entry CLI fixture reported complete coverage at both depths. The reviewed commit passed 1,122 local tests with two intentional ignores and all six [PR checks](https://github.com/denniyahh/eidetic/pull/28/checks).

Claude and agy completed review of `0979279`. [PR #28](https://github.com/denniyahh/eidetic/pull/28) merged at `5ee0cb7` with an identical tree. Follow-up issues #31–#33 cover inherited setgid, session identity, and catalog capacity. The session check used disposable runtime directories. Actual reboot behavior remains unverified.
