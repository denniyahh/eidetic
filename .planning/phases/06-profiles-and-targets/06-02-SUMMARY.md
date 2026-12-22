---
phase: 06-profiles-and-targets
plan: "02"
subsystem: profiles
tags: [rust, clap, serde, nextest, profiles, targets]
requires:
  - phase: 06-profiles-and-targets
    provides: Exact revision lookup and effective profile intent with provenance
provides:
  - Read-only target reports with exact assignments, ordered history and effective intent
  - Full target and history validation shared by profiles commands
affects: ["06-03"]
actuals:
  tokens: 5189
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 0842fe1a1c5de5f3b8ffe9fec7fe5ba8931169e8
plan_head_after: 5730d8aabae23dd878e65f63b9342089874a12bf
tech-stack:
  added: []
  patterns: [borrowed report metadata, revision pin validation, buffered text and JSON]
key-files:
  created: []
  modified: [src/cli/mod.rs, src/profiles/input.rs, src/profiles/mod.rs, src/profiles/resolve.rs, tests/e2e_lifecycle.rs, README.md]
key-decisions: []
requirements-completed: [PROF-01]
coverage:
  - id: D3
    description: Preserve independent target identity, current assignment and ordered history and reject invalid catalogs before output.
    requirement: PROF-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_profiles_target_history"
        status: pass
    human_judgment: false
  - id: D4
    description: Resolve the laptop and pinned VM assignments with different compiler values and exact provenance and verify inheritance after removing the VM override.
    requirement: PROF-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_profiles_target_intent_origins"
        status: pass
    human_judgment: false
duration: 14min
completed: 2026-12-21
status: complete
---

# Phase 06 Plan 02 Summary

`ude profiles target` reads a target declaration and reports its metadata, exact current assignment, ordered history, and effective intent with provenance.

## Accomplishments

- Target IDs stay independent when labels, current assignments, or historical record IDs are shared.
- The checked catalog rejects invalid target fields and duplicate IDs, as well as unavailable current and historical revision pins, before either profiles command emits a report.
- The CLI reports the laptop's requested clang-18 and the VM's local clang-17 pin with their exact origins. The A6 fixture compares the same synthetic clang-17 observation and verifies the VM inherits clang-18 when its override is removed.
- README includes the provisional JSON shape and two runnable CLI examples.

## TDD evidence

| Task | RED | GREEN | Evidence |
|---|---|---|---|
| Independent target history | `16f1679` | `5aa8846` | The real CLI failed the success-status assertion in `test_profiles_target_history` with an unrecognized `target` command. Nextest exited 100 and GSD returned `RED_EVIDENCE_OK` for one fresh matching JUnit failure. The same test passed after wiring the target report and passed its tracer rerun. |
| Effective target intent | `1f2eabd` | `5730d8a` | The laptop report's `intent` was absent, failing the planned exact-field assertion in `test_profiles_target_intent_origins`. Nextest exited 100 and GSD returned `RED_EVIDENCE_OK` for one fresh matching JUnit failure. It passed after reusing the revision resolver for both output formats. |

Ignored evidence lives under `.gsd/tdd-evidence/06-02/`. All four task commits are signed. No separate refactor was required.

## Wave verification

- The four real-binary profiles tests passed together. Both README commands ran successfully against the displayed declaration.
- `cargo fmt --check`, strict workspace Clippy, cargo-machete, and cargo-deny passed. Cargo-deny reported existing duplicate and yanked lockfile entries.
- On the local Linux host, `cargo nextest run --locked --no-tests=fail` exited 0 with 822 passed and one existing skip in 433.287 seconds. The loopback-dependent status test passed.

## Advisory self-check

Reviewed README against both command outputs and the token and file contract. The staged Gitleaks checks passed and fixtures use synthetic intent. Cargo manifests, lockfile, Nextest configuration, and CI definitions are identical to the plan baseline. Native macOS and hosted CI remain unverified. The A6 contract exercised here covers declared values and origins. The fixture comparison supplies the synthetic observation. GSD defers PROF-02 completion until plan 06-03 supplies preview evidence.

## Self-Check: PASSED
