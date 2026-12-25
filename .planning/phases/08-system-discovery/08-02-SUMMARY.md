---
phase: 08-system-discovery
plan: "02"
subsystem: discovery
tags: [rust, cli, scan, coverage, selection, nextest]
requires:
  - phase: 08-system-discovery
    provides: The ude scan command, the shared projection and the directory-presence collector from plan 08-01
provides:
  - Typed coverage reasons with labels, one fixed hint and result constructors
  - Repeatable --include and --exclude flags that select a collector or one scope
  - The config collector for 13 configuration paths, by kind only
  - Test helpers that run synthetic hosts through the real parser and registry
affects: [08-03, 08-05, 08-06, 08-07, 08-08, 08-09, 08-10]
actuals:
  tokens: 11408
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 1e4cddc30792037906db418c62f924a74bf56f8f
plan_head_after: 0022b077afae84abf10560d66f7ee05073aaba8a
tech-stack:
  added: []
  patterns: [collector result built only by constructors, selection decided before any collector runs]
key-files:
  created:
    - src/scan/coverage.rs
    - src/scan/plan.rs
    - src/scan/tests/mod.rs
    - src/scan/tests/presence.rs
    - src/scan/tests/selection.rs
  modified:
    - src/cli/mod.rs
    - src/scan/mod.rs
    - src/scan/presence.rs
    - src/scan/report.rs
key-decisions:
  - "[auto] Report a home directory that does not exist as failed with home-unknown, because an unmounted home would otherwise look like nine removed directories."
  - "[auto] Print NAME/SCOPE in the hint on a coverage row, because the hint must leave out that row and no other. Item hints keep the collector name."
patterns-established:
  - "Only a complete or partial result can hold items. Failed, unsupported and excluded results carry a reason instead."
  - "Tests take specs from the registry and an environment from ScanEnv::for_tests."
requirements-completed: [SCAN-01, SCAN-02]
coverage:
  - id: D1
    description: "Absent, denied and unknown paths give different typed coverage."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/presence.rs#presence_denied_entry_is_partial"
        status: pass
      - kind: unit
        ref: "src/scan/tests/presence.rs#presence_absent_is_an_observation"
        status: pass
      - kind: unit
        ref: "src/scan/tests/presence.rs#presence_unreadable_home_fails"
        status: pass
      - kind: unit
        ref: "src/scan/tests/presence.rs#presence_unknown_home_fails"
        status: pass
    human_judgment: false
  - id: D2
    description: "Selected configuration files are reported by presence and kind only."
    requirement: SCAN-01
    verification:
      - kind: unit
        ref: "src/scan/tests/presence.rs#presence_config_reports_kind_only"
        status: pass
    human_judgment: false
  - id: D3
    description: "Users include or exclude a collector or scope by name. Exclusion wins, an excluded collector never runs, and its row stays in the report with a reason."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "cargo nextest run --locked --bin ude --no-tests=fail -E 'test(scan::tests::selection::)'"
        status: pass
    human_judgment: false
duration: 17min
completed: 2026-12-24
status: complete
---

# Phase 08 Plan 02: Typed Coverage and Scope Selection Summary

**`ude scan` now says why a scope is incomplete, reports 13 configuration paths by kind, and takes `--include` and `--exclude` with exclusion always winning.**

## Performance

- **Duration:** 17min
- **Started:** 2026-12-24T20:04:46Z
- **Completed:** 2026-12-24T20:21:26Z
- **Tasks:** 2
- **Files:** 9 code and test files

## Accomplishments

- A denied entry gives `partial` with `items-unreadable`, and its label is left out. A denied home gives `failed` with `access-denied`. An unknown home gives `failed` with `home-unknown`. Restoring access restores the same digest.
- The `config` collector never opens a file. It cannot detect an edited preference, and its doc comment says so.
- Every known pair is decided before a collector runs. An unselected or excluded pair keeps its coverage row with `not-selected` or `excluded-by-request`.
- An unknown name exits 2 with empty stdout and lists the known names.
- Text and JSON show the reasons. Every partial or failed row has at least one.

## Task Commits

| Task | RED | GREEN |
|---|---|---|
| 1. Coverage and configuration presence | `8dcab8b` | `b7131dc` |
| 2. Select and exclude by name | `21d3d0d` | `0022b07` |

No GREEN commit changes a test.

## TDD Evidence

The classifier returned `RED_EVIDENCE_OK` for both records. They are in the ignored `.gsd/tdd-evidence/08-02/` directory, so this table is the durable record.

| Task | Target and failing assertion | Semantic assessment |
|---|---|---|
| 1 | `presence_denied_entry_is_partial`: `a denied entry makes the scope partial`, left `"failed"`, right `"partial"` | One unreadable entry failed the whole scope. 6 of 7 tests failed. `presence_absent_is_an_observation` passed, because plan 08-01 already had that behavior. |
| 2 | `selection_exclusion_wins`: `exclusion wins over inclusion`, left `"complete"`, right `"excluded"` | The flags parsed but nothing used them. All 9 tests failed on their own assertions. |

## Controls

Each control was one temporary source change. The named test failed with exit 100, and passed again after the revert.

| Change | Named test | Failing assertion |
|---|---|---|
| Treat a permission error as absent | `presence_denied_entry_is_partial` | `a denied entry makes the scope partial`, left `"complete"` |
| Report `complete` for an unknown home | `presence_unknown_home_fails` | Status equality in `assert_failed`. The report read `Complete: 1 complete`. |
| Check exclusion before inclusion | `selection_exclusion_wins` | `exclusion wins over inclusion`, left `"complete"` |
| Leave unselected pairs out of the report | `selection_unselected_pairs_stay_visible` | Coverage row count equals the number of known pairs |
| Run a collector even when it is excluded (extra) | `selection_excluded_collector_never_runs` | `an excluded collector never runs`, left 2, right 0 |

## Verification

All results are for commit `0022b07`, the final code commit.

| Check | Result |
|---|---|
| `cargo fmt --check` | Exit 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Exit 0 |
| `cargo nextest run --locked --no-tests=fail --no-fail-fast` | 860 passed, 1 skipped. No loopback test failed. The skipped test is the existing ignored gitleaks corpus writer. |
| `scan::tests::presence::` | 7 passed as a non-root user, so the permission tests did not skip |
| `scan::tests::selection::` | 9 passed |
| `scan_cli_` end-to-end tests | 2 passed, unchanged |
| `cargo machete` and `cargo deny check` | Exit 0 |
| Phase 07 fixtures, report and property sources against `origin/develop` | No difference |
| `cargo mutants` on the five `src/scan/` source files, `scan::` unit tests only | 34 caught, 21 unviable, 1 missed. The missed one empties `run`, which only the end-to-end tests call. |

The acceptance commands were also run with the built binary in an isolated home. `--include nosuch` exited 2 with empty stdout. `--exclude config --format json` gave a `config` row with `excluded`, `excluded-by-request` and 0 items.

## Decisions Made

- A home directory that does not exist is `failed` with `home-unknown`. The plan covers only a home that is not known.
- The hint on a coverage row is now `--exclude NAME/SCOPE`. It was `--exclude NAME` in plan 08-01. Item hints are unchanged.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `CollectorSpec::collect` is private to the scan module**
- **Found during:** Task 1
- **Issue:** The interface block makes both the field and `Collected` `pub(super)`. In `src/scan/mod.rs` that means the whole crate, but in `coverage.rs` it means the scan module. The `private_interfaces` lint rejects the pair.
- **Fix:** The field has no visibility modifier. Every module below `src/scan/` can still name it and build a `CollectorSpec`.
- **Files modified:** src/scan/mod.rs
- **Committed in:** `b7131dc`

**2. [Rule 2 - Missing behavior] A missing home no longer reads as empty**
- **Found during:** Task 1
- **Issue:** With a home path that does not exist, every label read as `absent` under `complete` coverage. An unmounted home would look like removed contents, which D-06 forbids.
- **Fix:** The home check reports `home-unknown`. `presence_missing_home_fails` covers it and failed before the change.
- **Files modified:** src/scan/presence.rs, src/scan/tests/presence.rs
- **Committed in:** `8dcab8b` and `b7131dc`

**Total deviations:** 2 auto-fixed. **Impact:** Plan 08-03 should keep `collect` without a modifier when it changes the field.

Four tests go beyond the plan: the missing home, printed hints passed back to the parser, a withheld identifier, and the reasons that come from the projection.

The executor notes in 08-VALIDATION.md have no entry for this plan.

## Known Stubs

None. The open ledger entry about empty coverage reasons is closed by `b7131dc` and `0022b07`. `presence_denied_entry_is_partial` and `selection_report_explains_projected_coverage` are the evidence.

`CoverageReason` and `Collected::unsupported` have the two `dead_code` allowances the plan names. The `root-too-broad` hint names `--root`, which plan 08-07 adds. No collector produces that reason yet, so the hint cannot be printed today.

## Issues Encountered

- `value-withheld` and `duplicate-identity` were tested by setting the projection's counters directly. Plan 08-04 makes real items reach them.
- The error branch for a home that fails with neither "not found" nor "denied" has no test. It reports `failed` with `items-unreadable`.
- Line coverage was not measured. The selection and coverage properties are assigned to plan 08-09.

## User Setup Required

None.

## Next Phase Readiness

- Plan 08-04 can start. This plan changed nothing in `src/records/`.
- Later collectors return `Collected` and add their pair to `registry`. Most selection tests read the registry, so they pick up new pairs. Plan 08-03 must update the three tests that build fake specs.
- SCAN-01 and SCAN-02 stay pending until every plan that shares them is done.
- No GSD output was corrected by hand.

## Self-Check: PASSED

The five created files and the four task commits exist, and every acceptance criterion was run.
