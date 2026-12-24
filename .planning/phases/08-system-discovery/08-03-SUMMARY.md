---
phase: 08-system-discovery
plan: "03"
subsystem: discovery
tags: [rust, subprocess, concurrency, isolation, coverage, nextest]
requires:
  - phase: 08-system-discovery
    provides: Collector specs, typed coverage reasons and scope selection from plan 08-02
provides:
  - run_capped, a process runner with a time limit, output limits and typed failures
  - A scan engine that gives each collector a thread, a deadline and a grace period
  - Budget, the time a collector shares between its child processes
  - Partial and failed scopes listed at the top of the text report
affects: [08-05, 08-06, 08-07, 08-08, 08-09, 08-10]
actuals:
  tokens: 11252
  tasks: 2
  commits: 6
commits: 6
plan_head_before: 14a923d8f8ecdcadb95df322dab89d6920bbc2b9
plan_head_after: 2c77258873d20ab141359b0076f0210f5f66d5bc
tech-stack:
  added: []
  patterns: [one spawn and cleanup path with typed failures, abandonable collector threads with a deadline each]
key-files:
  created:
    - src/scan/engine.rs
    - src/scan/tests/engine.rs
  modified:
    - src/process.rs
    - src/scan/mod.rs
    - src/scan/report.rs
    - src/scan/tests/mod.rs
    - src/scan/tests/selection.rs
key-decisions:
  - "[auto] Flag capped output as truncated when a read fails, because output that was not read to its end must not look complete."
  - "[auto] Report a collector whose thread cannot start as failed with collector-error, because std::thread::spawn would panic and lose the whole report."
patterns-established:
  - "Collectors receive a Budget and ask it for the time limit of each child process."
  - "Check CappedOutput.truncated before parsing stdout. A child can pass a limit and still exit 0."
requirements-completed: [SCAN-02]
coverage:
  - id: D1
    description: "A child that writes too much is stopped and flagged, even when it exits 0, and its stderr is never kept."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/process.rs#test_capped_over_limit_is_flagged"
        status: pass
      - kind: unit
        ref: "src/process.rs#test_capped_endless_writer_ends_early"
        status: pass
      - kind: unit
        ref: "src/process.rs#test_capped_stderr_limit_is_flagged"
        status: pass
    human_judgment: false
  - id: D2
    description: "A hung child and its process group are killed at the time limit. Hung, missing, oversized and failing commands give four different typed outcomes."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/process.rs#test_capped_timeout_kills_group"
        status: pass
      - kind: unit
        ref: "src/process.rs#test_capped_missing_program_is_spawn_error"
        status: pass
      - kind: unit
        ref: "src/process.rs#test_capped_reports_exit_status"
        status: pass
    human_judgment: false
  - id: D3
    description: "The three existing runners keep their signatures, messages and cleanup."
    verification:
      - kind: unit
        ref: "cargo nextest run --locked --bin ude --no-tests=fail -E 'test(process::tests::)'"
        status: pass
    human_judgment: false
  - id: D4
    description: "A hung, panicking or late collector changes only its own coverage row."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/engine.rs#engine_hung_collector_keeps_other_results"
        status: pass
      - kind: unit
        ref: "src/scan/tests/engine.rs#engine_panic_is_contained"
        status: pass
      - kind: unit
        ref: "src/scan/tests/engine.rs#engine_waits_for_the_grace_period"
        status: pass
      - kind: unit
        ref: "src/scan/tests/engine.rs#engine_timeout_leaves_slower_collectors_running"
        status: pass
    human_judgment: false
  - id: D5
    description: "A scan in which every scope failed exits 0 and names each failed scope directly below the incomplete line."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/engine.rs#engine_failed_scan_is_success"
        status: pass
      - kind: other
        ref: "target/debug/ude scan with HOME set to a missing directory below a scratch directory: exit 0"
        status: pass
    human_judgment: false
duration: 28min
completed: 2026-12-24
status: complete
---

# Phase 08 Plan 03: Collector Isolation Summary

**Each collector now runs on its own abandonable thread with a deadline, and `run_capped` gives collectors a process runner with output limits and typed failures.**

## Performance

- **Duration:** 28min
- **Started:** 2026-12-24T20:53:25Z
- **Completed:** 2026-12-24T21:21:09Z
- **Tasks:** 2
- **Files:** 7 code and test files

## Accomplishments

- `run_capped` reads one byte past each limit, closes the pipe and flags the output. An endless writer ended in 23 ms under a 10 second timeout.
- Its error type holds no text and its result has no stderr field. The capped stderr reader drops the bytes as they arrive.
- All four runners share one spawn, wait and cleanup path. Typed failures become the old messages in one place.
- A stalled or panicking collector costs only its own scope. The engine waits for the limit plus 3 seconds, so a collector can first kill and reap its own child.
- The text report names each partial or failed scope, with reasons and hints, between the incomplete line and the digest.

## Task Commits

| Task | RED | GREEN | Added tests |
|---|---|---|---|
| 1. Cap a child process | `46efdbf` | `2843fb3` | |
| 2. Isolate collectors | `f04c578` | `a5655b5` | `b68a387`, `2c77258` |

Both GREEN commits also add test code. `2843fb3` adds `test_capped_read_error_is_flagged`, and `a5655b5` adds a check of the new summary lines to `selection_report_explains_projected_coverage`. Neither had its own RED run. The two later test commits passed at once, because the behavior was already there. Their controls are below.

## TDD Evidence

The classifier returned `RED_EVIDENCE_OK` for both records. They are in the ignored `.gsd/tdd-evidence/08-03/` directory, so this table is the durable record.

| Task | Target and failing assertion | Semantic assessment |
|---|---|---|
| 1 | `test_capped_over_limit_is_flagged`: `one byte over the limit is flagged` | The stub ran the child without a limit and never set the flag. Four more of the six planned tests failed. |
| 2 | `engine_hung_collector_keeps_other_results`: `the hung collector is reported as timed out`, left `CollectorError`, right `TimedOut` | The stub engine started no collector. Four more of the seven planned tests failed. |

`test_capped_reports_exit_status`, `engine_spec_order_does_not_change_the_report` and `engine_write_error_is_a_fixed_code` passed at RED. They are regression tests without a control of their own.

## Controls

Each control was one temporary source change. The source was restored before the next one, and the named test passed again in the full run.

| Change | Named test | Result |
|---|---|---|
| Drop the extra byte from the stdout limit | `test_capped_over_limit_is_flagged` | `one byte over the limit is flagged` |
| Drop the extra byte from the stderr limit | `test_capped_stderr_limit_is_flagged` | `stderr over its limit is flagged` |
| Kill only the leader | `test_capped_timeout_kills_group` | `background grandchild … survived the timeout: the process group was not killed` |
| Replace `recv_timeout` with a blocking receive | `engine_hung_collector_keeps_other_results` | No assertion. The test hung until the outer `timeout 30` ended it with exit 124, as the plan expects. |
| Remove `catch_unwind` | `engine_panic_is_contained` | `the panic is reported as a collector error`, left `TimedOut` |
| Remove the grace period | `engine_waits_for_the_grace_period` | `a result within the grace period is kept`, left `TimedOut` |
| Leave withheld values out of the reasons | `selection_report_explains_withheld_values_and_duplicates` | Reasons held only `duplicate-identity` |
| Leave duplicates out of the reasons | `selection_report_explains_withheld_values_and_duplicates` | Reasons held only `value-withheld` |
| Give up on every collector at the first timeout | `engine_timeout_leaves_slower_collectors_running` | The slower collector was `TimedOut` instead of `ProviderError` |

## Verification

All results are for commit `2c77258`, the final code commit, unless noted.

| Check | Result |
|---|---|
| `cargo fmt --check` | Exit 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Exit 0 |
| `cargo nextest run --locked --no-tests=fail --no-fail-fast` | 889 passed, 1 skipped. No loopback test failed. The skipped test is the existing ignored gitleaks corpus writer. |
| `test_capped_` and `engine_` tests, five more runs | 15 passed each time |
| `test_scan_cli_` tests | 2 passed, in the full run |
| `cargo machete` and `cargo deny check` | No finding |
| `ude scan` with a home that does not exist, at `b68a387` | Exit 0 in text and JSON, 2 failed scopes, `Incomplete` on line 2 |
| `ude scan` with stdout on a full device, at `b68a387` | Exit 2 with `scan.output-error` |
| `cargo mutants` on the changed lines, at `b68a387` | 46 mutants: 21 caught, 22 unviable, 1 timeout, 2 missed |

Only a test file changed between `b68a387` and `2c77258`.

One missed mutant showed that no test had a slower collector still running after a timeout. `2c77258` adds that test, and the same change now fails it. The other changes `>` to `>=` in the deadline check. It differs only when a deadline equals the current instant, and then the loop checks again, so I treat it as equivalent. The mutation run used the guard's documented `AGENTS_LOCAL_HEAVY=1` fallback because `mac-run` could not resolve its host name.

## Decisions Made

- A failed read counts as truncated output in `run_capped`. The uncapped runners still ignore read errors, as before.
- A thread that cannot start gives `failed` with `collector-error`. This uses `std::thread::Builder`, because `std::thread::spawn` panics in that case. No test covers it.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical] Read errors are flagged**
- **Found during:** Task 1
- **Issue:** The existing reader ignores read errors. In the capped runner that would present partial output as complete, which D-06 forbids.
- **Fix:** A read error sets `truncated`. `test_capped_read_error_is_flagged` covers both readers.
- **Files modified:** src/process.rs
- **Committed in:** `2843fb3`

**2. [Rule 2 - Missing critical] A failed thread start does not end the scan**
- **Found during:** Task 2
- **Issue:** The plan names `std::thread::spawn`, which panics when the system cannot create a thread.
- **Fix:** `std::thread::Builder::spawn` returns the error, and the scope is reported as failed.
- **Files modified:** src/scan/engine.rs
- **Committed in:** `a5655b5`

**Total deviations:** 2 auto-fixed. **Impact:** None on the interfaces that later plans use.

Two tests go beyond the plan. One takes a withheld value and a duplicate through `run_with` in both formats, as the orchestrator asked. The other closes the mutation gap. The fake-item helper and the Flatpak scopes moved from `selection.rs` to `src/scan/tests/mod.rs`, so both test files can use them.

The executor notes in 08-VALIDATION.md have no entry for this plan.

## Known Stubs

None. `run_capped`, `OutputCaps`, `CappedOutput`, `CappedError` and `Budget::allow` have no caller outside tests until plan 08-05. Each has a `dead_code` allowance that names plan 08-08.

## Issues Encountered

- When a tool exits but a background process in its group holds the pipes until the time limit, the group is killed and the output is returned without a flag. `run_capped` inherits this from `run_bounded`, where a test requires it. Plan 08-05 should decide whether a collector can trust such output.
- A child that ignores the closed pipe and keeps running ends as `TimedOut`, not as flagged output.
- The capped runner was not compiled or run on Windows. Six of its seven tests are limited to Unix, one of them to Linux.
- Line coverage was not measured. The property tests are assigned to plan 08-09.

## User Setup Required

None.

## Next Phase Readiness

- Plan 08-05 can start. It is the first caller of `run_capped` and `Budget::allow`.
- Collectors must not call `unwrap`, `expect` or unchecked slicing on collected data. The panic would be contained, but the default hook prints its message to stderr.
- SCAN-02 stays pending until every plan that shares it is done.
- No GSD output was corrected by hand.

## Self-Check: PASSED

The two created files and the six commits exist, and every acceptance criterion was run.
