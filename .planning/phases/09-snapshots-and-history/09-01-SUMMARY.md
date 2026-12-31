---
phase: 09-snapshots-and-history
plan: "01"
subsystem: scan-history
tags: [rust, cli, snapshots, local-state]
provides:
  - Explicit publication of screened local scan captures
  - Checked read-only listing of committed snapshot metadata
affects: [09-02, 09-03]
key-files:
  created:
    - src/scan/history/store.rs
    - src/scan/history/report.rs
  modified:
    - src/scan/mod.rs
    - src/scan/report.rs
    - src/scan/history/mod.rs
    - src/cli/mod.rs
    - src/main.rs
    - tests/e2e_lifecycle.rs
    - docs/SPECIFICATION.md
key-decisions:
  - "DevFlow operator denniyahh chose close-out-manually on question 18f61d69989e8efd."
requirements-completed: [HIST-01]
coverage:
  - id: save
    description: "An explicit save publishes a screened capture. Ordinary inventory leaves the history store untouched."
    requirement: HIST-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_history_cli_save_publishes_screened_capture"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_scan_cli_directories_round_trip"
        status: pass
    human_judgment: false
  - id: list
    description: "Read-only listing reopens committed captures in sequence order and rejects unsafe stores."
    requirement: HIST-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_history_cli_list_reopens_committed_captures"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_history_cli_list_refuses_unsafe_or_missing_entries"
        status: pass
    human_judgment: false
completed: 2026-12-30
status: complete
---

# Plan 09-01 Summary

Linux users can explicitly save a screened observation and reopen its committed metadata via `eidetic history list`. Equal item digests retain distinct references and sequence numbers.

## Task commits

- Save tests and implementation landed in `cdc6799` and `fd152f8`.
- Listing tests and implementation landed in `de7c1b4` and `f8a585c`.

## Verification

- Four Linux lifecycle tests passed by running the existing compiled test executable with the `test_history_cli_` filter and the exact `test_scan_cli_directories_round_trip` selector. The listing controls exercised a corrupt catalog, a missing catalog with a body, an unsafe body mode, and a symlink in a disposable store.
- `cargo check --locked --all-targets --message-format=short`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and `cargo fmt --all -- --check` passed.
- The original queued nextest filter also selected a Wave 2 RED test. An exact-selector rerun completed all four Wave 1 tests successfully, nextest run `4ce30d21-91c4-424b-94e2-9a350dcc7b38`. Hosted and non-Linux verification are pending.

## Advisory self-check

- Checked the CLI specification against the save and list output. The Gitleaks scan of the staged listing and documentation changes reported no leaks. Tests used disposable fixtures and made no live inventory or hosted CI claims.
- The GSD codebase map reported pre-existing structural drift as an advisory. The schema check reported no drift.
- GSD advanced the plan cursor and roadmap to one of eight complete. The generated STATE.md progress caption still shows an inherited `9/9 plans` count. Use the roadmap and disk plan index for the phase count.

## Self-Check: PASSED

The implementation and test commits are present on `feature/phase-09`. Later plans still own assigned profile provenance, body decoding, and the forced concurrent bootstrap control.
