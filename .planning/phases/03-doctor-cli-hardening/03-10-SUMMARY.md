---
phase: 03-doctor-cli-hardening
plan: "10"
subsystem: cli
tags: [rust, init, sync, state, tdd]
requires:
  - phase: 03-09
    provides: "Checked init Git steps and preserved read diagnostics"
provides:
  - "Exit 2 for remote push state-save failures"
  - "Skipped post-push state handling for an empty update set"
  - "Exit 2 for required init reads and missing-file comparison failures"
affects: [03-07]
tech-stack:
  added: []
  patterns: ["State persistence gated by actual updates", "Permission-fault fixtures with restored controls"]
key-files:
  created: []
  modified: [src/main.rs, tests/e2e_lifecycle.rs]
key-decisions:
  - "Skip the post-push state handler when the result has no updates or deletions."
  - "Treat only NotFound as absence during the managed-file baseline read."
requirements-completed: [CLI-04]
coverage:
  - id: D1
    description: "A successful remote operation followed by a failed local state save exits 2 with a neutral recovery diagnostic"
    requirement: CLI-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_push_exits_2_when_state_cannot_be_saved_after_publishing"
        status: pass
    human_judgment: false
  - id: D2
    description: "A no-op remote push succeeds on read-only state and leaves the state and remote unchanged"
    requirement: CLI-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_noop_push_leaves_read_only_state_alone"
        status: pass
    human_judgment: false
  - id: D3
    description: "Init reports permission failures in its baseline read and missing-file comparison"
    requirement: CLI-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_exits_2_when_it_cannot_read_or_compare"
        status: pass
    human_judgment: false
actuals:
  tokens: 3106
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 9fc0bc014acd916c8a8a41505f0767f9d503fbaa
plan_head_after: aecab54fc02fcd14690d893f836b2113ffab0d2e
duration: "9 min"
completed: 2026-12-10
status: complete
---

# Phase 03 Plan 10: Push State and Init Read Errors Summary

A remote push with state updates now exits 2 if the local save fails. A no-op skips the post-push state handler. Init returns exit 2 for required read and comparison failures.

## Performance

- Duration 9 minutes
- Started 2026-12-10T23:03:39Z
- Completed 2026-12-10T23:12:47Z
- 2 tasks and 2 changed files

## Accomplishments

- A failed state save after a changed remote push reports the error and asks the operator to run `ude sync status` before pushing again. The new failure message is neutral about publication. The fixture verified the remote edit and unchanged local ancestor bytes.
- Remote push skips its post-push state load and save when the result carries neither updates nor deletions. A read-only no-op succeeds without a save warning or changes to the state and remote ref.
- Init preserves its missing-file treatment. Other read errors and failed comparisons of missing tracked files now return exit 2 with the relevant diagnostic.

## Task Commits

| Task | RED | GREEN |
| --- | --- | --- |
| 1. Remote push state handling | `1978f2d` | `051dce6` |
| 2. Init read and comparison errors | `15c878f` | `aecab54` |

## TDD Gate Compliance

All three recorded nextest failures returned `RED_EVIDENCE_OK` before implementing their changes.

- `test_push_exits_2_when_state_cannot_be_saved_after_publishing` observed exit 0 and the old warning after the changed local-remote push.
- `test_noop_push_leaves_read_only_state_alone` reproduced the old save warning on a no-op.
- `test_init_exits_2_when_it_cannot_read_or_compare` observed exit 0 for both the required baseline read failure and the failed missing-template comparison. Both read-permission probes failed as intended and both fault-removed controls returned 0.

## Verification

- All three focused push checks passed twice, including the tracer rerun. All three focused init checks passed.
- The changed-push fixture observed exit 2 after its remote received the edit and confirmed that local state stayed unchanged. Its writable control exited 0 and recorded the new ancestor. The no-op fixture returned 0 and left the read-only state and remote ref unchanged; its edited control returned 2.
- The write-only file fixture proved init wrote the template before the subsequent baseline read failed. The unreadable-template fixture reached the missing-file comparison. Both produced their specific hard-failure messages and both succeeded after permissions were restored.
- Formatting, Clippy, cargo test, cargo-deny and cargo-machete exited zero. The full suite passed 539 unit tests and @E2E@ integration tests with one existing test ignored. Cargo-deny reported three yank warnings and one duplicate-dependency warning. The refreshed graph has 4,293 nodes and 8,730 edges. The dependency files match the starting revision.

## Deviations from Plan

The fixtures also compare unchanged local state and the no-op remote ref. Both init faults run before the final assertion so their independent RED outcomes are captured together.

## Next Plan

Plan 03-07 owns the remaining phase-wide verification. CLI-04 stays open until that plan completes.

## Self-Check: PASSED
