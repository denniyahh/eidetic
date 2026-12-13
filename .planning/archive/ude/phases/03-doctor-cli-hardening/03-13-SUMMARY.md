---
phase: 03-doctor-cli-hardening
plan: "13"
subsystem: cli
tags: [rust, git, sync, proposal, tdd]
requires:
  - phase: 03-06
    provides: Proposal-specific diagnostics and local TypeSafe fixtures
  - phase: 03-10
    provides: Checked remote-push state persistence and no-op behavior
  - phase: 03-12
    provides: Verified repository doctor fixes on the phase branch
provides:
  - "Exit 2 before push setup when a proposal lacks a remote"
  - "Offline evidence for local push, CLI-configured proposals, manifest-configured proposals and direct remote pushes"
affects: [03-VERIFICATION]
tech-stack:
  added: []
  patterns: ["Validate the resolved proposal target at dispatch"]
key-files:
  created: []
  modified: [src/main.rs, tests/e2e_lifecycle.rs]
key-decisions:
  - "Treat a missing or empty resolved remote as a hard failure only for proposal mode."
  - "Exercise predicate mutations with a pure unit test and use bare repositories for the normal CLI paths."
requirements-completed: [CLI-04]
coverage:
  - id: D1
    description: "Proposal mode without a configured remote returns exit 2 before a request or state change"
    requirement: CLI-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_sync_push_pr_requires_remote"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_sync_push_pr_requires_remote_before_side_effects"
        status: pass
    human_judgment: false
  - id: D2
    description: "Both remote sources preserve canonical refs and ancestor state during proposals"
    requirement: CLI-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_after_push_line_is_absent_under_pr"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_exit_contract_table"
        status: pass
    human_judgment: false
actuals:
  tokens: 2919
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 82b248c6d0712cc143ef62d685234d5537c5a51b
plan_head_after: 74db57d40143b1482dc64becfb1155ffb7fec0aa
duration: "11 min"
completed: 2026-12-11
status: complete
---

# Phase 03 Plan 13: Push Proposal Precondition Summary

`ude sync push --pr` exits 2 if the resolved remote is missing or empty. The error names `--remote` and `sync.central_repo` in `.ude.toml`. The guard runs before remote preparation, TypeSafe setup, template changes, or state persistence. This addresses CR-03. [Issue #10](https://github.com/denniyahhco/universal-dev-env/issues/10)

## TDD Gate Compliance

| Control | RED result | Signed RED | Signed GREEN |
| --- | --- | --- | --- |
| Proposal without a remote | Both clean local-only invocations returned 0, including the forced invocation. The ordinary local control returned 0 and the fixture template and state bytes stayed unchanged. | `568a026` | `f163ab2` |
| Missing proposal row in the exit contract | Every existing command row passed, then the table's row count failed at 20 versus 21 expected on Unix. | `87a3621` | `74db57d` |

Both intentional failures exited 100 and returned `RED_EVIDENCE_OK` on the fresh nextest JUnit reports. The tracer passed twice after the guard was added.

## Offline CLI evidence

- Clean local proposals failed with and without force and when the explicit remote was empty. The edited fixture also refused an empty manifest remote, made zero requests, and preserved both shared templates and `.ude/state.json`. Issuing an ordinary local push from that fixture updated the eligible ordinary template and reached the counting stub once.
- With a CLI remote or a manifest remote, the proposal created one proposal ref in the bare fixture and kept `main` at its original commit. The proposal contained the edit, had the original canonical commit as its parent, and kept local ancestor state byte-for-byte. The CLI case supplied a separate nonexistent manifest path. The stub recorded one `gh pr create` call in each proposal case.
- The direct bare-remote control advanced `main`, updated local state, and retained the existing direct-publication diagnostic. The named exit-2 row passed as part of the Unix contract table.

## Verification

- The full Linux suite passed 545 unit tests and 154 integration tests, with one existing test ignored. Formatting, Clippy, cargo-deny and cargo-machete exited 0. The dependency scan reported three yank warnings, one duplicate dependency warning, and zero advisory errors.
- The CLI source exit guard exited 0. Windows target test compilation exited 0. macOS and Windows runtime behavior remain unverified.
- The local mutation gate caught all three proposal predicate mutants, with zero missed, unviable, or timed-out candidates and exit 0. Its test calls the predicate on synthetic inputs. See `target/phase03-gap-13/mutants-proposal-remote`.
- Scoped nightly line and branch coverage exited 0 with 1 unit and 4 integration tests. The measured CLI module had 47.84% line and 46.15% branch coverage. See `target/phase03-gap-13/coverage.txt`.
- The phase graph was refreshed and resolves the precondition and edited-fixture test. Phase-level verification remains open.

## Self-Check: PASSED

The changed files, coverage report, and all four signed task commits were verified. The documented counts match the completed runtime logs.
