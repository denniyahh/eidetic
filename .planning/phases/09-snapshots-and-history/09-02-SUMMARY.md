---
phase: 09-snapshots-and-history
plan: "02"
subsystem: scan-history
tags: [rust, linux, snapshot-codec, profile-provenance]
requires:
  - phase: 09-snapshots-and-history
    provides: "09-01 published and listed screened captures."
provides:
  - Exact, screened profile and revision pins in saved captures
  - Checked decoding of immutable bodies against a single committed catalog
affects: [09-03, 09-04, 09-07, 09-08]
tech-stack:
  added: []
  patterns: [shared snapshot wire DTO, role-checked retained identifiers]
actuals:
  tokens: 41167
  tasks: 2
  commits: 4
commits: 4
plan_head_before: f8a585c438814dbc7fb039e0d48c92165ff8b69a
plan_head_after: a87b8ed6c06b2268eff3a4596f747951ee51a4d0
key-files:
  created:
    - src/scan/history/codec.rs
    - src/scan/history/tests.rs
  modified:
    - src/cli/mod.rs
    - src/profiles/mod.rs
    - src/records/live.rs
    - src/records/model.rs
    - src/scan/coverage.rs
    - src/scan/mod.rs
    - src/scan/history/mod.rs
    - src/scan/history/report.rs
    - src/scan/history/store.rs
    - tests/e2e_lifecycle.rs
key-decisions:
  - "[auto] Put the generated pin invariant in the production decoder's in-process tests. The discarded CLI prototype took 518.967 seconds, and the required CI scan:: binary filter already runs the decoder tests."
  - "[auto] Apply the existing checked reference grammar to retained Flatpak slots, including a missing branch from a partial capture."
requirements-completed: [HIST-01, HIST-02]
coverage:
  - id: profile-pin
    description: "Assign a screened exact profile revision at capture time and preserve it after the declaration changes."
    requirement: HIST-01
    human_judgment: false
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_history_cli_saves_exact_profile_pin"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_history_cli_refuses_invalid_profile_pin"
        status: pass
  - id: stored-snapshot-decoding
    description: "Reopen committed typed evidence with its original coverage and reject corrupt, unscreenable, or incompatible bodies."
    requirement: HIST-02
    human_judgment: false
    verification:
      - kind: integration
        ref: "src/scan/history/tests.rs#stored_round_trip_opens_only_the_committed_snapshot"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests.rs#stored_body_rejects_invalid_shapes_and_membership"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests.rs#stored_prop_profile_pins_round_trip_independently_of_content"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests.rs#stored_prop_unobserved_catalog_entries_have_no_items_or_withholding"
        status: pass
duration: 22min
completed: 2026-12-30
status: complete
---

# Phase 09 Plan 02 Summary

A saved scan can pin an exact, screened target assignment. The stored reader preserves screened items, omission counts, coverage, and the capture time and verifies them against the committed catalog and canonical item digest.

## Accomplishments

- Resolve both profile options before opening the writer. Unknown targets, dangling references, unsafe tokens, and incomplete options fail without touching the catalog.
- Reopen a body only through its catalog membership. Validate the opened file and byte limit, strict wire shape, item roles, coverage and counts, profile tokens, and digest before returning typed evidence.
- Preserve old unassigned captures and existing representation fixtures. The next plan connects the reader to selectors.

## Task Commits

- Task 1 RED `ad7d60e`, GREEN `6c22ae3`.
- Task 2 RED `82307a3`, GREEN `a87b8ed`.

Both RED records passed GSD's JUnit evidence check. The existing CLI rejected the new profile options before Task 1. The existing catalog validator accepted items with no observed coverage before Task 2.

## Verification

- The separate nextest selectors for `history::tests::stored_`, `records::live_tests::`, and `records::fixtures::` each returned zero with `--no-tests=fail`.
- Both profile pin lifecycle selectors passed before the first feature commit. At the final implementation head, the full history CLI filter plus the existing directory scan control passed all six tests.
- `cargo check --locked --all-targets --message-format=short`, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and `cargo machete` passed.
- `cargo deny --offline --locked check` passed using the cached database. It reported existing duplicate `syn` versions and yanked Serde warnings. Dependency files stayed at their incoming versions.

## Deviations and Advisory Self-Check

- The exact pin uses both CLI entry points. The plan's source file list did not include the scan entry-point pairing check, history text renderer, or the existing closed enums needed by the wire decoder. The commit adds only the corresponding wiring and deserialization support there.
- The measured CLI property prototype was too slow for the shared required CI job. The in-process replacement runs through the production codec in the existing `scan::` CI filter. The CLI examples still cover saving, reassigning, listing without a declaration, and refusing a screened marker.
- The saved-snapshot documentation still needs its planned profile-option and selector examples in 09-08. Gitleaks on the staged decoder and tests found no leaks. Test inputs were disposable and all reported runs are local Linux results.
- The checked reader remains internal until selector integration. No hosted CI or non-Linux execution was verified here.

## Self-Check: PASSED

All four scoped commits are signed and reachable from `feature/phase-09`. The generated pin and coverage properties execute in the same binary filter required by the repository CI. This planning record is left for workspace reconciliation.
