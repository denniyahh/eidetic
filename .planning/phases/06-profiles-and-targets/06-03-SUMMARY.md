---
phase: 06-profiles-and-targets
plan: "03"
subsystem: profiles
tags: [rust, clap, serde, nextest, profiles, targets]
requires:
  - phase: 06-profiles-and-targets
    provides: Exact revision lookup, effective profile intent, and validated target assignments
provides:
  - Read-only parent update previews with exact provenance and three-way conflict classification
  - Direct and transitive target impact paths bounded with preview entries
affects: []
actuals:
  tokens: 8788
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 02990280b2f61e1be78d6078ba94dd2db29ed90e
plan_head_after: bb2c20eb974445c04e40758864658faf5ee3e07a
tech-stack:
  added: []
  patterns: [typed preview state, ordered key union, bounded expansion, reverse ancestry traversal]
key-files:
  created: [src/profiles/preview.rs]
  modified: [src/cli/mod.rs, src/profiles/mod.rs, tests/e2e_lifecycle.rs, README.md]
key-decisions: []
requirements-completed: [PROF-02]
coverage:
  - id: D1
    description: Preview and classify exact pinned, proposed, and local operations in both formats, preserving explicit omissions and provenance.
    requirement: PROF-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_profiles_preview_three_way"
        status: pass
    human_judgment: false
  - id: D2
    description: Report exact affected target paths while preserving assignment, intent, history, and filesystem state in the isolated fixture.
    requirement: PROF-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_profiles_preview_target_impact"
        status: pass
    human_judgment: false
duration: 12min
completed: 2026-12-21
status: complete
---

# Phase 06 Plan 03 Summary

`ude profiles preview` compares exact parent revisions against each direct child's explicit intent and reports affected targets without modifying the supplied declaration.

## Accomplishments

- Reports the exact base, proposal, local operation, and candidate with provenance. Classification preserves explicit omissions and flags incompatible overlaps.
- Rejects a cycle-introducing proposal and limits combined child entry and target path expansion to 10,000 units before rendering. A valid conflict report exits 0.
- Reports sorted direct and transitive target paths from current assignments. The CLI fixtures exercise history ordering, independent container intent, stable JSON, and the scratch tree before and after preview.

## TDD Gate Compliance

| Task | RED | GREEN | Evidence |
|---|---|---|---|
| Three-way parent preview | `fc1f65b` | `d8ed87c` | The real CLI rejected the absent preview subcommand and failed the success-status assertion in `test_profiles_preview_three_way`. Nextest exited 100 with one matching fresh JUnit failure and GSD returned `RED_EVIDENCE_OK`. The test and tracer rerun passed after wiring the report. |
| Exact target impact | `90fb0a5` | `bb2c20e` | The tracer returned an empty affected-target array, failing the exact path assertion in `test_profiles_preview_target_impact`. Nextest exited 100 with one matching fresh JUnit failure and GSD returned `RED_EVIDENCE_OK`. The test passed after indexing descendants and rendering the bounded target paths. |

All four task commits are signed. The ignored evidence directory is `.gsd/tdd-evidence/06-03/`. No separate refactor was required.

## Wave verification

- All six profile CLI tests passed together. The README declaration ran successfully against all three commands and showed the documented conflict and affected target.
- Two separate temporary controls removed the extra-key charge and the path-step charge respectively. Each corresponding test failed at the expected overflow status assertion, with exit 0 where it expected exit 2. Both charges were restored, formatting passed, and all six profile CLI tests passed again.
- Formatting, strict workspace Clippy, cargo-machete, and cargo-deny passed. Cargo-deny reported existing duplicate and yanked dependency warnings.
- Host Linux `cargo nextest run --locked --no-tests=fail` exited 0 at source commit `bb2c20e`. 824 tests passed with one existing skip in 213.310 seconds. The loopback-dependent status test passed.

## Advisory self-check

The README example matches the CLI output. The input and output assertions exercise synthetic fixtures, and staged Gitleaks checks passed. Cargo manifests, the lockfile, Nextest configuration, and CI definitions match the plan baseline. Hosted CI and native platform runs remain unverified. The before and after filesystem and target reports cover the isolated fixture, including a planted-and-restored scratch modification. The stale codebase map is an existing advisory drift item.

## Self-Check: PASSED
