---
phase: 09-snapshots-and-history
plan: "07"
subsystem: retained-comparison
tags: [rust, cli, history, coverage, comparison]
requires:
  - phase: 09-06
    provides: Checked retained snapshots, scope proofs, and typed instability reasons
provides:
  - Offline comparison of committed observations with per-scope coverage and original target pins
  - Mixed snapshot and baseline selectors resolved from one catalog generation
affects: [09-08, semantic-diffs]
actuals:
  tokens: 39149
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 84b96752c564336980f4d9ca4861f0821c496527
plan_head_after: 97daf9cae7c18fa0dfa90c4388f87fb3bf4f766d
key-files:
  created:
    - src/scan/history/compare.rs
    - src/scan/history/tests/historical_compare_cases.rs
  modified:
    - src/cli/mod.rs
    - src/records/mod.rs
    - src/records/model.rs
    - src/scan/mod.rs
    - src/scan/history/mod.rs
    - src/scan/history/report.rs
    - src/scan/history/store.rs
    - src/scan/history/tests.rs
    - tests/e2e_lifecycle.rs
key-decisions:
  - "[auto] Keep scope gaps separate from item changes when populations cannot be aligned. Relative root labels are only meaningful within a proven population."
  - "[auto] Compare known state fields independently of unavailable fields. A record can establish a version change and still report uncertainty about another field."
  - "[auto] Render resolved capture identities in either format. Equivalent selector spellings then give byte-identical output."
requirements-completed: [HIST-02]
coverage:
  - id: comparable-records
    description: "A comparable complete scope can prove absence, changed populations produce coverage gaps, and unavailable values produce uncertainty."
    requirement: HIST-02
    verification:
      - kind: unit
        ref: "src/scan/history/tests/historical_compare_cases.rs#historical_compare_only_reports_absence_with_complete_missing_side"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests/historical_compare_cases.rs#historical_compare_equal_items_do_not_qualify_different_roots"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests/historical_compare_cases.rs#historical_compare_unknown_fields_do_not_create_known_changes"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests/historical_compare_cases.rs#historical_compare_checks_contract_before_examining_changes"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests/historical_compare_cases.rs#historical_compare_generated_removals_require_matching_population"
        status: pass
    human_judgment: false
  - id: offline-selector-parity
    description: "The CLI resolves mixed selectors in one catalog and reproduces the same text and JSON after profile changes and later saves."
    requirement: HIST-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_history_cli_compares_complete_to_empty"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_history_cli_compare_survives_later_edits"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_history_cli_compare_with_scope_gap"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_history_cli_compare_refuses_invalid_retained_inputs"
        status: pass
    human_judgment: false
duration: 37min
completed: 2026-12-30
status: complete
---

# Phase 09 Plan 07 Summary

Eidetic compares two committed observations without collecting provider data or loading profile declarations. Both formats carry the original target pins, known changes and scope gaps.

## Accomplishments

- The retained comparator shares the key-ordered merge and absence rule with the record model. It qualifies keys by target, contract and stored population evidence, then checks coverage on the missing side before inferring absence.
- The history CLI accepts explicit IDs and baseline names in either position. One catalog resolves both selectors, and the report uses only their checked snapshots. The A5 fixture reproduced identical bytes within each format after a new capture, a changed assignment, removal of the declaration and fixture provider, and corruption of an unrelated body.

## Task commits

| Task | RED | GREEN |
| --- | --- | --- |
| Coverage-aware stored comparison | `3065ba2` | `b10840d` |
| Offline named selectors and A5 | `a1c49e6` | `97daf9c` |

All four commits have verified local SSH signatures. Duration includes build-queue waits. Actuals approximate changed text, code read, and captured test output divided by four.

## Verification

- Nextest run `235c5681-f9ef-4d48-a013-c1544e583ad3` reached the complete-to-empty fixture assertion and found the comparison command missing. Nextest run `2e5860a1-ba16-4ff3-9111-f59ebbf1a5d5` passed the ID-pair assertions and rejected the first mixed baseline selection. GSD returned `RED_EVIDENCE_OK` for both runs.
- Removing the missing-side completeness guard, ignoring population mismatch, treating an unavailable field as known, and guessing a missing baseline each failed its targeted assertion. The checks below ran after restoring the source for each control.

| Nextest target | Filter | Passed |
| --- | --- | ---: |
| `--bin eidetic` | `test(history::tests::historical_compare_)` | 5 |
| `--bin eidetic` | `test(records::fixtures::)` | 11 |
| `--bin eidetic` | `test(records::live_tests::)` | 13 |
| `--test e2e_lifecycle` | `test(=test_history_cli_compares_complete_to_empty)` | 1 |
| `--test e2e_lifecycle` | `test(=test_history_cli_compare_survives_later_edits)` | 1 |
| `--test e2e_lifecycle` | `test(=test_history_cli_compare_with_scope_gap)` | 1 |
| `--test e2e_lifecycle` | `test(=test_history_cli_compare_refuses_invalid_retained_inputs)` | 1 |

- All listed invocations used `cargo nextest run --locked --no-tests=fail -E`. On the final restored sources, the full history CLI filter passed 11 cases and the combined fixture, live-record and history binary filter passed 64 cases.
- Formatting, Linux workspace Clippy with warnings denied, Machete and offline Cargo deny passed. Cargo deny reported duplicate Syn and yanked Serde versions that were already locked. Offline all-target checks for `x86_64-apple-darwin` and `x86_64-pc-windows-msvc` passed with existing process and sync warnings.

## Deviations from Plan

- The ID-pair CLI and renderer were wired during Task 1 so the real complete-to-empty acceptance test could move from RED to GREEN in the same task. Task 2 added baseline resolution and finished the mixed-selector, diagnostics and offline A5 checks.

## Advisory self-check

- Help and output agree on `history compare BEFORE AFTER --format text|json`. Detailed comparison documentation belongs to Plan 09-08.
- The disposable A5 test checked both formats for path and marker leakage. Staged Gitleaks scans found zero leaks. The renderer exposes fixed gaps and screened record facts, and keeps numeric population evidence private.
- The existing required `scan::` binary filter reaches the new comparison property. The existing locked dependency graph and CI configuration stayed intact.
- All runtime evidence here is local Linux fixture execution. Hosted CI, the final full project suite, and non-Linux runtime results remain outside this plan's verification.

## Self-Check: PASSED

The two created modules exist, the four implementation and test commits are reachable, and the recorded coverage matches the passing selectors.
