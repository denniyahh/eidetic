---
phase: 08-system-discovery
plan: "01"
subsystem: discovery
tags: [rust, cli, scan, canonical-records, privacy, nextest]
requires:
  - phase: 07-canonical-representation-and-privacy
    provides: Safe projection, coverage-aware comparison and canonical encoding for fixture records
provides:
  - Read-only `ude scan` command with text and JSON output from one report
  - Live record vocabulary with contract version 2 behind the shared Phase 07 projection
  - Collector registry with the directory-presence collector
affects: [08-02, 08-03, 08-04, 08-05, 08-09, snapshots]
actuals:
  tokens: 13399
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 5ef1474bf65033106d0af59f6b3502acaee941ab
plan_head_after: 1227ba89c201171fec2ee839d94c1a71ba66624a
tech-stack:
  added: []
  patterns: [schema type parameter, checked identifier with one constructor, report built only from the projection]
key-files:
  created:
    - src/records/live.rs
    - src/scan/mod.rs
    - src/scan/presence.rs
    - src/scan/report.rs
  modified:
    - src/cli/mod.rs
    - src/main.rs
    - src/records/mod.rs
    - src/records/model.rs
    - tests/e2e_lifecycle.rs
key-decisions:
  - "[auto] Keep LiveState without a type parameter until plan 08-04 adds a state that holds an identifier, because Rust rejects an unused parameter."
  - "[auto] Report a scope that no collector declared as failed, so only the five D-06 statuses can be printed."
patterns-established:
  - "Collectors return raw items and a status. Only project_scan turns them into something a report can hold."
  - "Closed enums serialize through the same name function that the text report prints."
requirements-completed: [SCAN-01, SCAN-02]
coverage:
  - id: D1
    description: "ude scan reports nine directory labels as JSON and text from one result, and changes nothing in the home or working directory."
    requirement: SCAN-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_scan_cli_directories_round_trip"
        status: pass
    human_judgment: false
  - id: D2
    description: "The text report has one row per item with its state, and says how to exclude an unclassified item."
    requirement: SCAN-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_scan_cli_text_lists_each_item"
        status: pass
    human_judgment: false
  - id: D3
    description: "Version 1 bytes and the Phase 07 rules hold on unchanged test source."
    verification:
      - kind: unit
        ref: "cargo nextest run --locked --bin ude --no-tests=fail -E 'test(records::fixtures::)'"
        status: pass
      - kind: unit
        ref: "cargo nextest run --locked --test phase07_properties --no-tests=fail -E 'test(phase07_prop_)'"
        status: pass
    human_judgment: false
duration: 15min
completed: 2026-12-24
status: complete
---

# Phase 08 Plan 01: Directory Presence Scan Summary

**`ude scan` reports nine directory labels in text and JSON through a schema-parameterized Phase 07 projection, with live records on contract version 2.**

## Performance

- **Duration:** 15min
- **Started:** 2026-12-24T19:34:57Z
- **Completed:** 2026-12-24T19:50:00Z
- **Tasks:** 2
- **Files:** 9 code and test files

## Accomplishments

- `ude scan` works without setup in an isolated home. It exits 0, writes only to stdout and gives the same digest on a second run.
- The record projection takes its vocabulary as a type parameter. The Phase 07 test and report sources are byte-identical to `origin/develop` and pass.
- Every identifier passes a character rule and the sanitizer before it can be encoded or printed. A rejected one keeps only its scope and lowers the coverage.
- The text report lists every JSON item in the same order with its state.

## Task Commits

| Task | RED | GREEN |
|---|---|---|
| 1. Report directory presence | `9b6d53e` | `32ce7b5` |
| 2. List every item in text | `6f5984d` | `1227ba8` |

## TDD Evidence

The classifier returned `RED_EVIDENCE_OK` for both records. They are in the ignored `.gsd/tdd-evidence/08-01/` directory, so this table is the durable record.

| Task | Target and failing assertion | Semantic assessment |
|---|---|---|
| 1 | `test_scan_cli_directories_round_trip`: `ude scan exits 0 for an isolated home`, left `Some(2)`, right `Some(0)` | Clap rejected the unknown subcommand. The help test also failed as planned with `ude help must list scan`. |
| 2 | `test_scan_cli_text_lists_each_item`: `text lists ~/.config with its state` | The text report ended after the coverage rows. |

## Controls

Each control was one temporary source change. The named test failed with exit 100, and passed again after the revert.

| Change | Named test | Failing assertion |
|---|---|---|
| Build labels from the absolute path | `test_scan_cli_directories_round_trip` | `JSON omits the home path` |
| Leave unclassified items out of the text | `test_scan_cli_text_lists_each_item` | `text lists ~/.config with its state` |
| Print rows without their state | `test_scan_cli_text_lists_each_item` | `text lists ~/.config with its state` |

## Verification

All results are for commit `1227ba8`, the final code commit.

| Check | Result |
|---|---|
| `cargo fmt --check` | Exit 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Exit 0 |
| `cargo nextest run --locked --no-tests=fail` | 844 passed, 1 skipped. The skipped test is the existing ignored gitleaks corpus writer. |
| `phase07_prop_` properties | 5 passed |
| `records::fixtures::` | 11 passed, including the pinned version 1 order |
| Phase 07 sources against `origin/develop` | No difference |

`cargo machete` and `cargo deny check` exited 0 on the same source just before that commit.

## Decisions Made

- `LiveState` has no type parameter yet. See the first deviation.
- A scope that no collector declared prints as `failed`.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `LiveState` is not generic yet**
- **Found during:** Task 1
- **Issue:** The interface block names `LiveState<RawId>` and `LiveState<SafeId>`. The only state in this plan is `Presence`, which holds no identifier, and Rust rejects an unused type parameter. A variant that uses it would need a `dead_code` allowance the plan does not permit.
- **Fix:** `LiveState` is a plain enum. `src/scan/` never writes the type with a parameter, so plan 08-04 can add one inside `src/records/live.rs`.
- **Files modified:** src/records/live.rs
- **Committed in:** `32ce7b5`

**2. [Rule 1 - Test order] The home-path check moved ahead of the label checks**
- **Found during:** Task 1 control
- **Issue:** In the RED version the label comparison came first, so the absolute-path control would not have reached the home-name assertion that the acceptance criterion names.
- **Fix:** The round-trip test checks both formats for the home path first. No assertion was removed.
- **Files modified:** tests/e2e_lifecycle.rs
- **Committed in:** `32ce7b5`, which therefore changes a test in a GREEN commit

**Total deviations:** 2 auto-fixed. **Impact:** Plan 08-04 must add the type parameter itself.

The executor notes for this plan were applied. `project_live` is `pub(super)`. `withheld` is the sum of withheld names and values, and the text coverage row shows it only when it is not zero.

## Known Stubs

| Location | Stub | Resolved by |
|---|---|---|
| src/scan/report.rs | `reasons` is always an empty list, as the plan specifies. A failed scope does not yet say why. | 08-02 |
| src/records/live.rs | `withheld_values` and `duplicate_identities` are always 0. No current state can hold an unsafe value. | 08-04 |

The hint `--exclude directories` names a flag that plan 08-02 adds. Until then the command rejects it.

## Issues Encountered

- No test yet covers the failed branch of the presence collector, a rejected identifier or a contract mismatch in `observe_capture`. Plans 08-02 and 08-04 assign those tests.
- Mutation testing and line coverage were not run.
- A debug-build scan took one to two seconds in the tests. Release time is unmeasured. Plan 08-10 measures it.
- When `HOME` is unset, the `directories` crate falls back to the account database. The home is unknown only when both fail or the value is relative.

## User Setup Required

None.

## Next Phase Readiness

- Plans 08-02 and 08-04 can start. SCAN-01 and SCAN-02 stay pending until every plan that shares them is done.
- The four `dead_code` allowances in `src/records/live.rs` name plan 08-08, which removes them. The one on `mod model;` stays for Phase 09.
- No GSD output was corrected by hand.

## Self-Check: PASSED

The four created source files and the four task commits exist, and every acceptance criterion was run.
