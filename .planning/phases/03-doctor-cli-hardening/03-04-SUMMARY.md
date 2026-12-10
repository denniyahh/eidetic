---
phase: 03-doctor-cli-hardening
plan: "04"
subsystem: doctor
tags: [rust, git, hooks, file-modes, tdd]
requires:
  - phase: 03-03
    provides: "Git toplevel discovery and explicit Fail status for Git read errors"
provides:
  - "Disk and index validation for each repository hook"
  - "Fail status for unreadable hook metadata and index queries"
affects: [03-07]
tech-stack:
  added: []
  patterns: ["One metadata read per hook", "Pure hook validity decisions"]
key-files:
  created: []
  modified: [src/audit/mod.rs, tests/e2e_lifecycle.rs]
key-decisions:
  - "Treat a non-regular hook path as a warning, even when its permission bits include execute."
  - "Report unresolved hook merges by the number of index entries."
requirements-completed: [CLI-02]
coverage:
  - id: D1
    description: "The doctor checks both modes and combines distinct disk and index remedies"
    requirement: CLI-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_hook_modes_disk_and_index"
        status: pass
      - kind: unit
        ref: "src/audit/mod.rs#test_hook_mode_status_rows"
        status: pass
    human_judgment: false
  - id: D2
    description: "Every hook reports Fail if Git cannot read the index, and recovers when the valid index is restored"
    requirement: CLI-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_hook_index_failure_is_fail"
        status: pass
      - kind: unit
        ref: "src/audit/mod.rs#test_hook_index_modes_rows"
        status: pass
    human_judgment: false
  - id: D3
    description: "Missing and empty hook files are warnings, other metadata errors fail, and hook report order is fixed"
    requirement: CLI-02
    verification:
      - kind: unit
        ref: "src/audit/mod.rs#test_hook_disk_status_rows"
        status: pass
      - kind: unit
        ref: "src/audit/mod.rs#test_hook_metadata_error_is_fail_in_audit_repo"
        status: pass
      - kind: unit
        ref: "src/audit/mod.rs#test_hook_reports_keep_fixed_order"
        status: pass
    human_judgment: false
actuals:
  tokens: 5086
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 2b53546b55fbaa51bad1ce42d93d06070a73e17d
plan_head_after: 03b58e01d1d508d55f4715c72e82350eed3a0077
duration: "11 min"
completed: 2026-12-10
status: complete
---

# Phase 03 Plan 04: Repository Hook Audit Summary

Doctor checks each repository hook's disk permissions and Git index mode. It reports one finding per hook and exits 2 when Git cannot read the index.

## Performance

- Duration 11 minutes
- Started 2026-12-10T21:37:08Z
- Completed 2026-12-10T21:48:37.416Z
- 2 tasks and 2 changed files

## Accomplishments

- The three hooks are audited in order: commit-msg, pre-commit, pre-push. The code reads metadata once for each, keeps the existing missing and empty warnings, and reports other metadata errors as Fail.
- A disk or index mismatch produces its applicable remedy, and both appear in the same report when both need correction. The matrix checks owner-only execute permission, unknown index modes, untracked hooks, and the verdict when no Unix permission result is provided.
- The bounded Git index query distinguishes successful empty output from subprocess failure. Doctor preserves the index bytes on read and names unresolved merges by the number of entries. [Git ls-files documentation](https://github.com/git/git/blob/v2.56.1/Documentation/git-ls-files.adoc)

## Task Commits

| Task | RED | GREEN |
| --- | --- | --- |
| 1. Disk and index permission checks | `2e2074c` | `5799f20` |
| 2. Complete mode verdict and Git index failure | `ea11b7b` | `03b58e0` |

## TDD Gate Compliance

All four recorded failures returned `RED_EVIDENCE_OK` before their corresponding implementations.

- Task 1: `test_doctor_hook_modes_disk_and_index` passed its clean fixture control and then observed Pass for a tracked 100755 hook with disk mode 0644. The improved check produced the requested Warning and exit 1.
- Task 2: `test_doctor_hook_index_failure_is_fail` proved Git rejected the temporary corrupt index, then observed Pass from the legacy mode fallback. `test_hook_mode_status_rows` observed Pass for a hook with two entries when the prior behavior used the first. `test_hook_index_modes_rows` expected the real 100755 entry and observed an empty result from its compile-only scaffold.

## Verification

- All three Task 1 focused checks passed twice, including the tracer rerun. All seven Task 2 tests passed, including disk metadata error handling, order, actual staged modes, the corrupt index and the restored index.
- The corrupt fixture and restored index stayed byte-for-byte unchanged across doctor calls. The hook reports went from Fail with exit 2 to Pass with exit 0 after restoring the fixture bytes.
- The source checks detected the previous existence test, zero-length fallback and index-output fallback on the starting revision. The final source passed the same checks and retained two defaults for the host signing reads.
- The full suite passed 516 unit tests and @E2E@ integration tests, with one existing corpus generator ignored. Formatting, Clippy, cargo-deny and cargo-machete exited zero. Graphify was refreshed and the dependency files match the starting revision.

## Deviations from Plan

A hook path that is a directory now reports a Warning. The focused metadata test failed when the regular-file check was temporarily removed, then passed after restoration.

## Next Plan

Plan 03-05 is ready. The shared CLI-02 requirement stays open for the final 03-07 phase verification.

## Self-Check: PASSED

Both changed files and the three hook audit helpers exist. All four signed commits are ancestors of the recorded plan head.
