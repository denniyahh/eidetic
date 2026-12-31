---
phase: 09-snapshots-and-history
plan: "03"
subsystem: scan-history
tags: [rust, linux, named-baselines, atomic-publication]
requires:
  - phase: 09-snapshots-and-history
    provides: "09-02 opened and validated the bodies in a committed catalog."
provides:
  - Immutable baseline names for saved and existing captures
  - Checked catalog generation selection across atomic replacement
  - Deterministic publication and bootstrap controls
  - Typed unstable-observation coverage reason for following plans
affects: [09-04, 09-06, 09-07, 09-08]
tech-stack:
  added: []
  patterns: [catalog-generation validation, bounded subprocess barriers]
actuals:
  tokens: 29444
  tasks: 2
  commits: 4
commits: 4
plan_head_before: a87b8ed6c06b2268eff3a4596f747951ee51a4d0
plan_head_after: 06c69bb92b2fdfeff20980956636b24a27e1fad9
key-files:
  created:
    - src/scan/history/tests/publication.rs
  modified:
    - src/cli/mod.rs
    - src/scan/mod.rs
    - src/scan/history/mod.rs
    - src/scan/history/report.rs
    - src/scan/history/store.rs
    - src/scan/history/tests.rs
    - src/scan/coverage.rs
    - src/scan/tests/docs.rs
    - tests/e2e_lifecycle.rs
    - docs/SPECIFICATION.md
key-decisions:
  - "[auto] Store baselines in name order in the catalog. Existing empty baseline arrays remain readable and duplicate names can be rejected deterministically."
  - "[auto] Recheck the catalog pathname after opening and bound the retry to three attempts. A valid atomic replacement can change the inode without corrupting either generation."
requirements-completed: [HIST-01, HIST-02]
coverage:
  - id: baseline-lifecycle
    description: "Publish immutable baseline names and preserve the referenced capture's actual coverage."
    requirement: HIST-01
    human_judgment: false
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_history_cli_names_partial_snapshots"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_history_cli_baseline_collision_preserves_mapping"
        status: pass
  - id: catalog-publication
    description: "Observe a committed catalog generation across interruption, contention, and replacement."
    requirement: HIST-02
    human_judgment: false
    verification:
      - kind: integration
        ref: "src/scan/history/tests.rs#publication_interrupted_writer_preserves_the_prior_view"
        status: pass
      - kind: integration
        ref: "src/scan/history/tests.rs#publication_bootstrap_reopens_empty_and_retries"
        status: pass
      - kind: integration
        ref: "src/scan/history/tests.rs#publication_existing_reader_opens_the_replacement_generation"
        status: pass
      - kind: integration
        ref: "src/scan/history/tests.rs#first_save_reader_rechecks_catalog"
        status: pass
      - kind: integration
        ref: "src/scan/history/tests.rs#publication_sequence_and_baselines_survive_nonmonotonic_clocks"
        status: pass
duration: 19min
completed: 2026-12-30
status: complete
---

# Phase 09 Plan 03 Summary

A named baseline points to a committed snapshot with its original coverage. Independent readers can hold or reopen a checked catalog generation while a writer replaces it, and an interrupted save leaves its unpublished body outside the visible catalog.

## Task Commits

- `6f9a2a8` and `17dc988` specify and implement the two baseline entry points.
- `72b6f75` and `06c69bb` force publication interleavings and correct the checked catalog open. The fix references issue #22.

## TDD Gate Compliance

- Task 1 RED was accepted as `RED_EVIDENCE_OK`. Both lifecycle tests compiled and failed on the absent baseline CLI behavior. Their exact selectors subsequently passed.
- Task 2 RED was accepted as `RED_EVIDENCE_OK`. The reader reached the pre-open barrier, a second process committed the replacement, and the reader rejected that legitimate generation as `history.invalid`. The same target passed with the checked generation fix.
- Seven independent guard removals produced the intended test failures for empty-catalog initialization, the first-save recheck, the writer lock, body no-clobber, sequence overflow, clock ordering, and name collision. The source was restored after each control.

## Verification

- Both exact baseline lifecycle nextest selectors in the plan passed with `--locked --no-tests=fail`.
- All four specified binary nextest selectors passed. The publication selector ran nine tests. The fresh-store interruption, scan documentation, and forced first-save recheck selectors ran one each.
- The release-profile build completed. A disposable save and list with the test environment variables set still produced one ordinary committed baseline and no barrier files.
- Formatting, Clippy, Cargo Machete, and the offline Cargo Deny check passed. Cargo Deny reported the existing duplicate `syn` versions and yanked Serde family warnings. Cargo dependency files stayed unchanged.

## Deviations and Advisory Self-Check

- Added a test-only helper module and the CLI's shared scan/history dispatch changes within plan scope. The write and read helpers use disposable paths. A bounded generation retry returns `history.busy` if replacements prevent checking an opened generation.
- The scan specification now lists the typed `unstable-observation` reason. Collector paths that emit it are part of 09-04 and 09-06.
- Staged baseline, publication, and generation changes passed Gitleaks. The in-process generated sequence property runs in the repository's existing `scan::` CI filter. Local Linux verification did not exercise hosted CI or other platforms.
- The planning summary stays in the assigned worktree for reconciliation on the workspace branch.

## Self-Check: PASSED

The four signed commits are reachable on `feature/phase-09`. The baseline CLI, checked generation reader, publication probes, documentation, and coverage entries are present.
