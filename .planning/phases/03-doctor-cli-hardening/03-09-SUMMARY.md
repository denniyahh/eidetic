---
phase: 03-doctor-cli-hardening
plan: "09"
subsystem: cli
tags: [rust, clap, git, init, tdd]
requires:
  - phase: 03-02
    provides: "The CLI exit-code contract"
  - phase: 03-03
    provides: "The repository include contract and bounded Git diagnostics"
provides:
  - "Case-sensitive doctor format validation"
  - "Failure propagation for init Git and executable-mode steps"
  - "Preserved local Git include lists"
affects: [03-10, 03-07]
tech-stack:
  added: []
  patterns: ["Checked Git command results", "Permission changes tied to template writes"]
key-files:
  created: []
  modified: [src/cli/mod.rs, src/main.rs, tests/e2e_lifecycle.rs]
key-decisions:
  - "Read Git's NUL-delimited values so an embedded newline remains part of one include value."
  - "Apply executable permissions only to a script init wrote."
requirements-completed: [CLI-04]
coverage:
  - id: D1
    description: "Doctor rejects unsupported and uppercase format names before producing a report"
    requirement: CLI-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_format_accepts_only_text_and_json"
        status: pass
      - kind: unit
        ref: "src/main.rs#test_doctor_format_parse_rows"
        status: pass
    human_judgment: false
  - id: D2
    description: "Git write failures stop init and removing each temporary lock restores successful initialization"
    requirement: CLI-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_exits_2_when_a_git_step_fails"
        status: pass
      - kind: unit
        ref: "src/main.rs#test_run_git_step_maps_failures"
        status: pass
    human_judgment: false
  - id: D3
    description: "Init preserves local include values and applies executable permissions only to written scripts"
    requirement: CLI-04
    verification:
      - kind: unit
        ref: "src/main.rs#test_run_git_values_maps_exit_codes"
        status: pass
      - kind: unit
        ref: "src/main.rs#test_set_executable_reports_errors"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_exits_2_when_a_git_step_fails"
        status: pass
    human_judgment: false
actuals:
  tokens: 5711
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 257940d3c91819cd6ad6b45d1bd7b90b9490e027
plan_head_after: 97a948dde41a89215e1f1d764b13a59b3896a636
duration: "13 min"
completed: 2026-12-10
status: complete
---

# Phase 03 Plan 09: Doctor Format and Init Error Summary

Doctor rejects unsupported formats at argument parsing. Init reports failed Git and script permission steps with exit 2, and keeps existing include values while registering the root configuration.

## Performance

- Duration 13 minutes
- Started 2026-12-10T22:48:34Z
- Completed 2026-12-10T23:02:00.626Z
- 2 tasks and 3 changed files

## Accomplishments

- The format parser accepts lowercase text and json. The CLI returns exit 2 for yaml and uppercase JSON, lists the two supported values, and leaves stdout empty.
- Init uses bounded Git commands, reports a failed step with the label, exit code and stderr excerpt, and preserves the existing include list. Reinitialization adds no duplicate root include.
- Init skips indexing a missing tracked hook. Optional templates record whether a destination was written, so only newly materialized scripts receive an executable-mode change.

## Task Commits

| Task | RED | GREEN |
| --- | --- | --- |
| 1. Doctor output format parsing | `7b5c39c` | `c3709e5` |
| 2. Init Git and permission errors | `21e85d6` | `97a948d` |

## TDD Gate Compliance

All six recorded nextest failures returned `RED_EVIDENCE_OK` before their corresponding changes.

- Task 1 observed a text report and exit 0 from the CLI for yaml, while the unit parser accepted a value that should return InvalidValue.
- Task 2 observed exit 0 under the temporary Git config lock. Its test-only adapters also failed assertions for a nonzero Git result, missing returned config values, and missing script metadata.

## Verification

- All three doctor checks passed twice, including the tracer rerun. The six planned init checks and the unreadable committed-file regression passed.
- Separate config-lock and index-lock fixtures verified exit 2 for include.path, core.hooksPath and update-index. Removing each lock let the same project initialize with exit 0 and produced the expected config values and 100755 hook index entry.
- The config-value unit test verified an unset key, separate ordered values with an embedded newline, and an invalid Git repository. Init preserved two existing includes, added the root include once, kept a removed tracked hook absent, and succeeded on a partial template tree.
- The permission unit test verified a missing-script metadata failure, a skipped optional script and successful execute-bit application. The production helper propagates errors from the permission change itself.
- Formatting, Clippy, cargo test, cargo-deny and cargo-machete exited zero. The full suite passed 539 unit and @E2E@ integration tests. One existing corpus generator stayed ignored. Graphify was refreshed and the dependency files match the starting revision.

## Deviations from Plan

During Task 2, the first full suite showed that Git opened an unreadable committed .gitconfig before init reported its established file-read error. Init now prepares the baseline in memory before registering Git settings and saves state only after registration succeeds. The existing regression assertion stayed intact.

The Git config reader uses the NUL-delimited form of the planned get-all query to preserve multiline values. The integration rows separately exercise the core.hooksPath lock failure by installing the correct include before taking the lock.

## Next Plan

Plan 03-10 owns the remaining init read failures and push state-save reporting. CLI-04 remains open for those checks and the phase verification.

## Self-Check: PASSED

All three changed files and the init helpers exist. All four signed task commits are ancestors of the recorded plan head.
