---
phase: 03-doctor-cli-hardening
plan: "07"
subsystem: cli
tags: [rust, doctor, cli, mutation-testing, coverage, tdd]
requires:
  - phase: 03-10
    provides: Final init and push error paths
provides:
  - "A 20-row process-level CLI exit-contract table on Unix"
  - "An executable check of the README status example"
  - "Mutation and line and branch coverage records for the phase guards"
affects: [phase-03-verification]
tech-stack:
  added: []
  patterns: ["Reachable exit sets checked independently of the fixture rows", "Mutation controls with isolated local Git fixtures"]
key-files:
  created: []
  modified: [tests/e2e_lifecycle.rs, src/audit/mod.rs, src/main.rs]
key-decisions:
  - "Keep the exit statuses fixed and seed the test home using the host's configuration directory convention."
  - "Use the existing publication-status fixture in the sync mutation scope after the concurrent fixture substitution recorded in plan 03-08."
requirements-completed: [CLI-04, CLI-01, CLI-02, CLI-03, SEC-05]
coverage:
  - id: D1
    description: "The CLI reports each reachable exit and its diagnostic through normal process entry points"
    requirement: CLI-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_exit_contract_table"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_readme_status_example"
        status: pass
    human_judgment: false
  - id: D2
    description: "Scoped mutations exercise the signer, repository audit, semantic policy, publication binding and CLI guards"
    verification:
      - kind: other
        ref: "target/mutants-03-*/mutants.out"
        status: pass
    human_judgment: false
actuals:
  tokens: 5955
  tasks: 3
  commits: 5
commits: 5
plan_head_before: a6301390f62cd6d49099d6fb2be075238be1338b
plan_head_after: 42126d593c43e26706fd02faa4185a5954933a40
duration: "19 min"
completed: 2026-12-10
status: complete
---

# Phase 03 Plan 07: Exit Contract and Phase Gates Summary

A 20-row CLI table proves the seven commands' exit-code contract on Linux and macOS. The executable README example preserves the hard-failure exit. Five mutation scopes exercise the phase guards, with one verified parser timeout and zero survivors.

## Exit contract

| Command | Exit 0 | Exit 1 | Exit 2 |
| --- | --- | --- | --- |
| Doctor | Healthy fixture | Missing canonical agents file | Missing signers, unsupported YAML format |
| Sync status | Clean project | Managed file changed | Corrupt state |
| Sync pull | No pending update | Readable upstream and local changes conflict | Corrupt state |
| Sync push | Publish a managed edit | Reject a synthetic secret | Managed file symlink |
| Sync resolve | Resolve an open conflict | | No open conflict |
| Init | New project | | Regular-file destination, held repository config lock |
| CLI | Help | | Unknown flag |

Rows compare the exit status and expected diagnostics. The independent reachable-set check detects a lost exit, and the row count protects duplicate-code checks. On non-Unix builds the table uses a corrupt push-state fixture in place of the symlink, retains all push statuses, and omits Unix host doctor fixtures and the init lock fixture. Windows compilation passed. Windows process behavior remains unverified. Closed stdout remains outside the planned contract test.

## TDD evidence

| Control | Observed failure | Signed RED | Signed GREEN |
| --- | --- | --- | --- |
| Doctor table omits its critical-signing row | Nextest exited 100 and the reachable set reported `{0,1}` instead of `{0,1,2}` | `28d5524` | `128c804` |
| Expanded table omits its no-conflict resolve row | Nextest exited 100 and the resolve set reported `{0}` instead of `{0,2}` | `b0bc733` | `e9ec218` |

GSD returned `RED_EVIDENCE_OK` for both controls. The tracer passed twice after restoring the row. The expanded table and README example passed after restoring the resolve row. The README block ran unchanged in clean, modified, and corrupt-state fixtures. Its hard failure returned 2.

## Mutation results

cargo-mutants 27.1.0 ran on Intel macOS with Rust 1.100.1. The five original source scopes and regexes were retained. The sync lane used the existing `test_agent_rules_publication_status_rows` in place of the absent concurrent-request test named by the plan. Plan 03-08 records the safe substitution and the concurrent scenario still unverified.

| Scope | Candidates | Caught | Missed | Unviable | Timeout | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| `src/audit/ssh.rs` | 71 | 69 | 0 | 1 | 1 | 3 |
| `src/semantic/mod.rs` | 47 | 45 | 0 | 2 | 0 | 0 |
| `src/audit/mod.rs` | 52 | 43 | 0 | 9 | 0 | 0 |
| `src/main.rs` | 32 | 32 | 0 | 0 | 0 | 0 |
| `src/sync/mod.rs` | 16 | 15 | 0 | 1 | 0 | 0 |

The first pass missed five audit mutants and two CLI mutants. Added failure controls for Git exit 1 with stdout or stderr, and audit checks for worktree-only configuration, a linked worktree including the main config, and a tracked state file ignored by Git. The reruns caught all seven first-pass survivors using the original filters. The first pass and retest artifacts live under `target/phase03-first-pass` and `target/mutants-03-*`. The SSH `split_unquoted` offset mutant timed out again alone on its one-candidate anchored run. See `target/mutants-03-ssh-isolated`.

## Final verification

| Check | Exit | Result |
| --- | --- | --- |
| `cargo fmt --check` | 0 | Passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | Passed |
| Full `cargo test`, x86_64 Linux | 0 | 542 unit tests and @E2E@ integration tests passed. One existing corpus generator stayed ignored. |
| Targeted exit table and README tests, x86_64 macOS | 0 | Both passed |
| `cargo check --locked --tests --target x86_64-pc-windows-msvc` | 0 | Compiled, with five existing warnings |
| `cargo deny --format json check` | 0 | No advisory errors |
| `cargo machete` | 0 | No unused dependencies |
| CLI source exit guard | 0 | All exits use `EXIT_DRIFT`, `EXIT_HARD_FAILURE`, or a computed doctor code |
| Nightly LLVM line and branch coverage | 0 | Five file rows present, with no threshold |

Stable Rust 1.100.1 ran the Linux gate. Rust nightly 1.102.0 with LLVM tools ran coverage locally because the Mac lacks cargo-llvm-cov. The Linux coverage report measures unit tests under `--bin ude`. See `target/llvm-cov-03.txt`.

| Source | Lines | Branches |
| --- | --- | --- |
| `src/audit/ssh.rs` | 99.49% | 98.28% |
| `src/audit/mod.rs` | 84.45% | 76.25% |
| `src/semantic/mod.rs` | 81.01% | 75.71% |
| `src/sync/mod.rs` | 96.31% | 77.67% |
| `src/main.rs` | 24.64% | 77.50% |

The pinned 03-01 baseline `62737bc0e957024d4f0733c593dc563e45304932` exited 1 with RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659. The final tree exited 0 with all three resolved by the serde_json 1.0.157 upgrade in `6c56e47`. There were no new or persistent advisory errors. Three yank warnings and one duplicate-dependency warning persisted. [Issue #6](https://github.com/denniyahhco/universal-dev-env/issues/6)

## Deviations

- The held-lock row checks Git's error against the config path under the C locale, which Git emits even though the held file ends in `.lock`.
- The Mac's first run failed on the healthy doctor fixture because macOS resolves config under `Library/Application Support`. The fixture now uses that location on macOS. Both focused Mac tests then passed without changes to production behavior.
- The Mac's offline dependency preflight initially stopped before testing any mutants. Fetching the existing locked dependencies let all five scopes run offline. A toolchain check also triggered rustup's configured nightly auto-install on the Mac. The Rust coverage measurement used the already-installed Linux toolchain.
- The Git failure controls and host fixture adjustment were committed as `42126d5`. The code changes are test-only. The refreshed graph has 4,315 nodes and 8,806 edges.

## Self-Check: PASSED

All three changed files, both executable CLI tests, and the five mutation result directories were verified. The five signed task commits are ancestors of the recorded plan head.
