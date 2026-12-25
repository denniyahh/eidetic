---
phase: 08-system-discovery
plan: "08"
subsystem: discovery
tags: [rust, testing, e2e, privacy, fault-isolation, nextest]
requires:
  - phase: 08-system-discovery
    provides: all eleven collectors, the engine, the report and FakeHost from plans 08-01 to 08-07
provides:
  - Whole-command tests of ude scan on a complete synthetic host
  - A fault matrix over the real collector registry with a completeness check
  - Scan code without dead_code allowances
affects: [08-09, 08-10]
actuals:
  tokens: 13462
  tasks: 2
  commits: 3
commits: 3
plan_head_before: cdd96e331b839a5a0e61951e8bcccb896ce69b82
plan_head_after: b0d10f2ed504cecc63f8fe74efff16cc781c55ac
tech-stack:
  added: []
  patterns: [expected rows written out in full, a fault table checked against the registry, a search for a marker together with proof that each input was read]
key-files:
  created:
    - src/scan/tests/isolation.rs
  modified:
    - tests/e2e_lifecycle.rs
    - src/scan/tests/mod.rs
    - src/records/live.rs
    - src/process.rs
    - src/scan/coverage.rs
    - src/scan/engine.rs
key-decisions:
  - "[auto] Key the fault matrix by collector and scope pair, so a fault in one Flatpak scope must leave the other scope unchanged."
  - "[auto] Add an unsafe package name as a ninth private input, because no other listed input reaches the raw labels that the report.rs control prints."
  - "[auto] Count an unsafe directory name as the malformed case, and too many directory entries as the oversized case, of the mise and projects collectors."
patterns-established:
  - "A new collector fails isolation_matrix_is_complete until it has an entry for every kind of fault."
requirements-completed: [SCAN-01, SCAN-02]
coverage:
  - id: D1
    description: "One scan of a synthetic host reports every SCAN-01 class, with collector, scope and source on each item, and a literal text row for every pair."
    requirement: SCAN-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_scan_cli_full_inventory"
        status: pass
    human_judgment: false
  - id: D2
    description: "Each applicable fault of each collector changes only that collector's rows, and restored access restores the digest."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/isolation.rs#isolation_fault_changes_one_collector"
        status: pass
      - kind: unit
        ref: "src/scan/tests/isolation.rs#isolation_recovery_restores_the_digest"
        status: pass
      - kind: unit
        ref: "src/scan/tests/isolation.rs#isolation_matrix_is_complete"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_scan_cli_failures_keep_other_results"
        status: pass
    human_judgment: false
  - id: D3
    description: "A marker in nine private inputs appears in neither format and not in stderr."
    requirement: SCAN-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_scan_cli_private_marker_is_absent"
        status: pass
    human_judgment: false
  - id: D4
    description: "Selection, wrong input and a failed write have the documented exit codes and outputs."
    requirement: SCAN-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_scan_cli_selection"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_scan_cli_invalid_input"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_scan_cli_output_error"
        status: pass
    human_judgment: false
  - id: D5
    description: "A scan starts no package or version manager and leaves the home and working directory unchanged."
    requirement: SCAN-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_scan_cli_never_runs_managers"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_scan_cli_full_inventory"
        status: pass
    human_judgment: false
duration: 23min
completed: 2026-12-24
status: complete
---

# Phase 08 Plan 08: Whole-Command Tests and Fault Matrix Summary

**The built `ude scan` reports all SCAN-01 classes on a synthetic host, and each of 45 faults through the real registry stays within the rows of its own collector.**

## Performance

- **Duration:** 23min, of which 4min was the full suite
- **Started:** 2026-12-25T01:27:26Z
- **Completed:** 2026-12-25T01:50:22Z
- **Tasks:** 2
- **Files:** 7 code and test files

## Accomplishments

- Seven new command tests cover the inventory, broken providers, privacy, selection, wrong input, a failed write and programs that must never run.
- The fault table has one entry for each of the 60 combinations of a collector and scope pair with a kind of fault: 46 are tested by 45 cases, and 14 state why the source cannot have the fault.
- The tests found no defect in a collector, so there is no `fix` commit.
- All 17 `dead_code` allowances that this phase had marked for removal are gone. Clippy reports no unused variant, so none was deleted. The allowances on `mod model;` and the clippy allowance on `Requested` stay.

## Task Commits

| Task | Commit | Type |
|---|---|---|
| 1. Whole scan through the built command | `21a1e45` | test |
| 2. Break each collector in turn | `36267c6` | test |
| 2. Remove the allowances | `b0d10f2` | refactor |

## TDD Gate Compliance

There is no failing RED run and no `feat` commit. The plan expected this: the tests check behavior that earlier plans built, and all of them passed on their first run. The controls below are the evidence that each test can fail.

## Controls

Each control was a temporary source change, followed by the named test and a restore of the source. The restored tree passed the tests again before each commit.

| Task | Change | Named test | Failing assertion |
|---|---|---|---|
| 1, plan | Print raw collector labels in `report.rs` | `test_scan_cli_private_marker_is_absent` | `stdout of the text report has no marker` |
| 1, plan | Print provider stderr with a reason | `test_scan_cli_private_marker_is_absent` | `stdout of the text report has no marker`, with the stderr text next to `provider-error` |
| 1, plan | Leave the item rows out of the text | `test_scan_cli_full_inventory` | `text has the row "  rpm-ostree system packages example-tool: ..."` |
| 1, plan | Print item rows without their state | `test_scan_cli_full_inventory` | The same assertion |
| 1 | Drop the exclusion text of unclassified items | `test_scan_cli_full_inventory` | `text has the row "  directories user unclassified ~/.config: directory (exclude with --exclude directories)"` |
| 1 | Run excluded collectors | `test_scan_cli_selection` | `runs only what it selects`, left seven pairs, right the two Flatpak pairs |
| 1 | Ignore a wrong root | `test_scan_cli_invalid_input` | Exit code 0 instead of 2 |
| 1 | Ignore a write error | `test_scan_cli_output_error` | Exit code 0 instead of 2 |
| 1 | Run `mise` from its collector | `test_scan_cli_never_runs_managers` | `a scan runs no manager`, left `["mise"]` |
| 1 | Stop the engine at the first failure | `test_scan_cli_failures_keep_other_results` | The totals in text and JSON differ. See the note below. |
| 2, plan | Stop the engine at the first failure | `isolation_fault_changes_one_collector` | `a fault changes only its own rows`, for example `["rpm-ostree/system"] Malformed: other coverage changed` |
| 2, plan | Remove all denied cases | `isolation_matrix_is_complete` | `flatpak/system has 0 entries for Denied` and eight more |
| 2, plan | Remove the tool cases of Python | `isolation_matrix_is_complete` | `python/system has 0 entries for Malformed`, `Oversized` and `Hung` |
| 2 | Accept truncated output | `isolation_fault_changes_one_collector` | Seven `Oversized` rows with the reason `malformed-output` |
| 2 | Remember a denial after access is restored | `isolation_recovery_restores_the_digest` | `system/var/lib/flatpak is repaired`, two different digests |

- The raw label control needed three temporary changes, because `report.rs` never receives raw text: one made the raw text readable, one passed it on and one printed it.
- The stderr control needed changes in `process.rs` too, because the runner drops stderr.
- In the last control of Task 1, the test stopped at its comparison of the two formats, before its comparison with the healthy run. Which collectors were lost differed between the two runs. The Task 2 control shows the intended assertion.

## Verification

All results are for commit `b0d10f2`, the final code commit.

| Check | Result |
|---|---|
| `cargo fmt --check` | Exit 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Exit 0, no `dead_code` diagnostic |
| `cargo nextest run --locked --no-tests=fail --no-fail-fast` | Exit 0. 977 passed, 0 failed, 1 skipped. No test was rerun. |
| `scan_cli_` tests | 9 passed, and the JUnit report lists all nine |
| `scan::tests::isolation::` tests | 3 passed, as a user that is not root |
| `cargo machete` and `cargo deny check` | No finding |

`cargo mutants` was not run, because the only changes outside tests delete attributes.

Every scan ran in a temporary host with fakes as the only PATH entries. No scan read the real home.

## Decisions Made

- **Pairs and not collectors.** Flatpak has two scopes. The matrix breaks one of them and requires the other to stay equal. Only a missing tool affects both.
- **A ninth private input.** The plan lists eight. A requested package named `--private-marker` is a raw label that the projection rejects.
- **Proof that the inputs were read.** The marker test also checks the coverage and items that the inputs cause. An input that nobody read would make the search pass for the wrong reason.
- **Denied unit directory.** `systemctl` still answers when the user's unit directory is denied, so this row is `partial` with `items-unreadable` and not `failed`.
- **Missing project root.** It is `failed` with `items-unreadable` and not `unsupported`, as plan 08-07 decided.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Two existing tests share the new comparison helpers**
- **Found during:** Task 1
- **Issue:** The checks of the text rows and totals would have existed twice.
- **Fix:** They moved from the two tests of plan 08-01 into helpers that the new tests use too. No check was dropped.
- **Files modified:** tests/e2e_lifecycle.rs
- **Committed in:** `21a1e45`

**Total deviations:** 1. **Impact:** None outside tests.

## Known Stubs

None.

## Issues Encountered

- The prohibition in the plan stays unverified in general. The marker test covers its nine inputs and three error paths, not every possible input.
- In a debug build a scan with provider text needs about one second of processor time before it prints. The likely cause is that the sanitizer compiles its rules once for each process. This was not profiled, and a release build was not measured. Plan 08-10 measures one.
- The mise alias that leads outside its root was left as it is, as instructed. No other row was found that says `complete` although something was skipped. That was checked only for the faults in the table and the hosts in these tests.
- The tests were not compiled or run on Windows or macOS. The new tests are limited to Unix, and the failed write to Linux.

## User Setup Required

None.

## Next Phase Readiness

- Plan 08-09 can add the property tests. The scan modules compile without allowances in the binary. A test that compiles them by path may need its own.
- SCAN-01 and SCAN-02 stay pending until every plan that shares them is done.
- No GSD output was corrected by hand.

## Self-Check: PASSED

The created and modified files and the three commits exist. Every acceptance criterion was checked, every named test and control was run, and the full suite passed.
