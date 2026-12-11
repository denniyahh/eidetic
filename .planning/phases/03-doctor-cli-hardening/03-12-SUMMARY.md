---
phase: 03-doctor-cli-hardening
plan: "12"
subsystem: doctor
tags: [rust, git, hooks, tdd]
requires:
  - phase: 03-03
    provides: Worktree repository discovery and origin-relative config checks
  - phase: 03-04
    provides: Disk and Git index hook mode checks
  - phase: 03-11
    provides: Host doctor gap fixes and fixture controls
provides:
  - "One ordered hook finding with both disk and index observations"
  - "Stage-aware validation of exact Git index records"
  - "Byte-preserving comparison of the Git-effective hooks path"
affects: [03-VERIFICATION]
tech-stack:
  added: []
  patterns: ["Combine independent hook findings at maximum severity", "Validate NUL-framed Git records before classification"]
key-files:
  created: []
  modified: [src/audit/mod.rs, tests/e2e_lifecycle.rs]
key-decisions:
  - "Always observe both managed hook sources and keep both applicable messages."
  - "Report a valid nonzero index stage as unresolved. Invalid or ambiguous records fail the read."
  - "Compare existing paths by filesystem identity after resolving them from the worktree root."
requirements-completed: [CLI-02, CLI-03, CLI-04]
coverage:
  - id: D1
    description: "A disk warning and Git index failure remain visible together at exit 2"
    requirement: CLI-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_hook_reports_both_disk_and_index"
        status: pass
    human_judgment: false
  - id: D2
    description: "A hook with an unresolved index entry warns and exact stage-zero controls pass"
    requirement: CLI-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_hook_requires_stage_zero"
        status: pass
      - kind: unit
        ref: "src/audit/mod.rs#test_hook_index_records_preserve_stages_and_reject_invalid_output"
        status: pass
    human_judgment: false
  - id: D3
    description: "Doctor evaluates the effective repository hook directory without mutating config or index"
    requirement: CLI-03
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_uses_git_effective_hooks_path"
        status: pass
    human_judgment: false
actuals:
  tokens: 7314
  tasks: 3
  commits: 6
commits: 6
plan_head_before: f77e82156c1a268c1f79c31259ff741b7f82ee2a
plan_head_after: c5b9a16135f004d768481ad9cb64752defab962a
duration: "18 min"
completed: 2026-12-11
status: complete
---

# Phase 03 Plan 12: Repository Hook Verification Gaps Summary

Doctor reports disk and index findings together, requires a resolved stage-zero executable entry for tracked hooks, and checks the effective hooks directory selected by Git. This addresses CR-04, CR-05 and CR-06. [Issue #9](https://github.com/denniyahhco/universal-dev-env/issues/9)

## TDD Gate Compliance

| Control | RED result | Signed RED | Signed GREEN |
| --- | --- | --- | --- |
| Empty hook and corrupt index | Git independently rejected the corrupt index. The named hook initially returned only a disk Warning. Restoring the index alone left exit 1. | `63c75b6` | `654fc12` |
| One unresolved executable entry | Git listed the same mode and object at stage 2. The stage-zero control passed, then doctor incorrectly gave stage 2 a Pass. | `e8d548e` | `203a4bc` |
| Existing hooks directory with trailing whitespace | The canonical control passed. Git reported the distinct whitespace-bearing directory, then doctor incorrectly accepted it. | `3060ead` | `c5b9a16` |

All three target tests failed with nextest exit 100 on the named assertions, and their fresh JUnit evidence returned `RED_EVIDENCE_OK`. The combined disk and index tracer passed twice after the fix.

## Verification

- The hook fixtures verified both disk findings with unreadable and readable index controls, the highest severity, the existing mode remedies, and one report per hook. Fixed report order and healthy executable controls passed.
- The parser retained stages and checked record shape, path, mode, and 40- or 64-digit object IDs. The real Git fixture preserved the same worktree file and object ID while switching from stage zero to one or three unresolved entries. [Git index output](https://git-scm.com/docs/git-ls-files#_output)
- Git and doctor agreed on the relative, absolute, symlink-equivalent and distinct path controls. The typed query preserved whitespace and non-UTF-8 bytes, and a missing value produced Fail and exit 2. Doctor left fixture config and index bytes unchanged and continued auditing the managed hook files. [Git hook worktree rules](https://git-scm.com/docs/githooks#_description)
- The full Linux suite passed 544 unit tests and 152 integration tests, with one existing test ignored. Formatting, Clippy, cargo-deny and cargo-machete exited 0. Cargo-deny reported three yank warnings and one duplicate dependency warning.
- Windows test compilation exited 0. Native macOS and Windows runtime behavior remain unverified.
- Scoped nightly line and branch coverage exited 0 with 7 unit and 5 integration tests. The measured audit module had 63.42% line and 54.62% branch coverage. See `target/phase03-gap-12/coverage.txt`.

| Mutation scope | Candidates | Caught | Missed | Unviable | Timeout | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Hook mode assessment and index records | 25 | 22 | 0 | 3 | 0 | 0 |
| Git-effective hooks path | 4 | 3 | 0 | 1 | 0 | 0 |

The graph was refreshed and both new symbols resolve at their current source locations. The plan advances the official roadmap count. The phase verification and init findings CR-02 and CR-08 remain separate.

## Self-Check: PASSED

The changed files, coverage report, and all six signed task commits were verified. The reported test counts match the runtime logs.
