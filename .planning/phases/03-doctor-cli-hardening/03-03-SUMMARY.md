---
phase: 03-doctor-cli-hardening
plan: "03"
subsystem: doctor
tags: [rust, git, worktree, config, tdd]
requires:
  - phase: 03-02
    provides: "A shared doctor severity mapping that exits 2 on Fail"
provides:
  - "Repository discovery and audit paths anchored at the Git toplevel"
  - "Canonical include validation for shared and worktree config files"
  - "Explicit failure status for failed include, hooksPath and sync-state Git reads"
affects: [03-04, 03-07]
tech-stack:
  added: []
  patterns: ["Origin-aware Git path resolution", "Bounded Git config reads"]
key-files:
  created: []
  modified: [src/audit/mod.rs, tests/e2e_lifecycle.rs]
key-decisions:
  - "Preserve native Git path bytes on Unix when comparing include targets."
  - "Accept the main checkout configuration in a linked worktree when the common Git directory is named .git."
requirements-completed: [CLI-03]
coverage:
  - id: D1
    description: "Doctor discovers the enclosing Git repository and uses its toplevel for each repo check"
    requirement: CLI-03
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_from_subdirectory_audits_enclosing_repo"
        status: pass
      - kind: unit
        ref: "src/audit/mod.rs#test_repo_paths_from_rev_parse"
        status: pass
    human_judgment: false
  - id: D2
    description: "Doctor checks the resolved Git include targets in shared and worktree configuration without changing config"
    requirement: CLI-03
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_include_resolution_rows"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_include_passes_in_linked_worktree"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_worktree_only_include"
        status: pass
    human_judgment: false
  - id: D3
    description: "Failed Git reads for include.path, hooksPath and sync-state tracking produce Fail"
    requirement: CLI-03
    verification:
      - kind: unit
        ref: "src/audit/mod.rs#test_include_check_fails_when_config_cannot_be_read"
        status: pass
      - kind: unit
        ref: "src/audit/mod.rs#test_hooks_path_check_fails_when_config_cannot_be_read"
        status: pass
      - kind: unit
        ref: "src/audit/mod.rs#test_sync_state_check_fails_when_git_fails"
        status: pass
    human_judgment: false
actuals:
  tokens: 8455
  tasks: 3
  commits: 6
commits: 6
plan_head_before: c240de7566f919cda2af59d319d1dcb1bb10e11b
plan_head_after: 908ce6eb090b92343d898ad760e9fd9b246b895d
duration: "14 min"
completed: 2026-12-10
status: complete
---

# Phase 03 Plan 03: Repository and Git Include Audits Summary

Doctor audits the enclosing Git checkout from a subdirectory and compares the actual include targets in repository and worktree configuration to the expected project configuration.

## Performance

- Duration 14 minutes
- Started 2026-12-10T21:20:45Z
- Completed 2026-12-10T21:35:14.676Z
- 3 tasks and 2 changed files

## Accomplishments

- One bounded Git discovery call obtains the toplevel, Git directory and common directory. The integration test verifies the same repository include, hooks path, on-disk hook and tracked-state checks when invoked by cwd or explicit nested path.
- Git reports each include's origin and expands home-relative values. Doctor resolves relative values against those origins and compares the canonical paths. It accepts the main checkout's root config in a linked worktree and checks worktree-local includes when enabled. [Git configuration documentation](https://github.com/git/git/blob/v2.56.1/Documentation/git-config.adoc)
- Unexpected Git query failures for the two config scopes, hooksPath and per-machine state produce Fail. Documented unset and absent results retain their existing statuses.

## Task Commits

| Task | RED | GREEN |
| --- | --- | --- |
| 1. Repository discovery and toplevel paths | `84beb09` | `e6b3c8c` |
| 2. Canonical includes and worktree scope | `66b3639` | `074d602` |
| 3. Git query failure classification | `d52dbb4` | `908ce6e` |

## TDD Gate Compliance

All eleven recorded failing nextest cases returned `RED_EVIDENCE_OK` before the corresponding implementation.

- Task 1: `test_doctor_from_subdirectory_audits_enclosing_repo` observed the old non-repository error for a real subdirectory. `test_repo_paths_from_rev_parse` observed the compile-only discovery scaffold's error. The malformed Git file fixture independently returned exit 128, with exit 0 from the real repository control.
- Task 2: `test_doctor_include_resolution_rows` observed a false Pass for `.gitconfig` inside `.git/`. `test_doctor_include_passes_in_linked_worktree` observed a warning that omitted the configured other path. `test_doctor_worktree_only_include` observed Warning for a valid worktree-local include. `test_parse_show_origin_z`, `test_resolve_include` and `test_include_status_rows` failed their planned parser, resolver and match assertions against the compile-only helpers.
- Task 3: `test_include_check_fails_when_config_cannot_be_read`, `test_hooks_path_check_fails_when_config_cannot_be_read` and `test_sync_state_check_fails_when_git_fails` observed Warning for unexpected Git failures. The config result mapping already passed because Task 2 introduced the shared helper.

## Verification

- All six focused discovery checks passed twice, including the tracer rerun. The eight focused include and worktree checks passed. The final audit test filter passed 22 cases, including all four Task 3 controls.
- Integration controls verified relative, absolute and home-relative include values, another existing file, a missing file and both shared and worktree-only config. Config bytes matched before and after each checked doctor run.
- Fixture worktrees and their registration files were confined to temporary repositories. The Phase 03 repository's registered worktree paths matched before and after the test suite.
- Formatting, Clippy with warnings denied, cargo test, cargo-deny and cargo-machete exited zero. The full suite passed 511 unit and @E2E@ e2e tests with one existing corpus generator ignored. Graphify was refreshed and the dependency files match the starting revision.

## Deviations from Plan

- Task 2 introduced the shared Git config result reader when it added worktree scope. Task 3 then reused it for the hooks path and made shared include failures explicit.
- The origin parser returns native paths to preserve filename bytes on Unix. The binary-path fixture confirms the raw bytes survive parsing.

## Next Plan

Plan 03-04 owns the hook index read and executable mode audit. The two host signing reads and that hook index read are the three remaining default-value conversions. The shared CLI-03 requirement remains open until plan 03-07 closes.

## Self-Check: PASSED

Both changed source files exist. All six signed commits are ancestors of the recorded plan head. The repository's registered worktree list retained the same paths.
