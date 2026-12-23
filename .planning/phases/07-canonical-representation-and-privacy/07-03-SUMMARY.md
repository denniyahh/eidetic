---
phase: 07-canonical-representation-and-privacy
plan: "03"
subsystem: verification
tags: [rust, proptest, privacy, canonical-records, github-actions]
requires:
  - phase: 07-canonical-representation-and-privacy
    provides: Shared checked comparison, artifact retention, and export preview from plans 07-01 and 07-02
provides:
  - Standalone generated checks over the actual fixture model and report
  - Dedicated read-only property workflow for pull requests, integration pushes, and scheduled develop coverage
affects: [discovery, snapshots, property-tests]
actuals:
  tokens: 4391
  tasks: 2
  commits: 2
commits: 2
plan_head_before: cbfe515df9d9b63d3d07094b2335f83fc602cf41
plan_head_after: f728fd1e2ac366600886e3e62e606bb654716ba5
tech-stack:
  added: []
  patterns: [path-imported shared modules, generated cases with deterministic negative witnesses, locked property job]
key-files:
  created:
    - tests/phase07_properties.rs
    - .github/workflows/property-tests.yml
  modified: []
key-decisions:
  - "[auto] Exercise a deterministic negative witness for each prerequisite alongside generated inputs so small case counts still cover every gate."
  - "[auto] Suppress generated regression-file writes and retain the Proptest default environment handling so the property job can set its case count."
patterns-established:
  - "Execute the same checked implementation in the binary fixture harness and the standalone property target."
  - "Check workflow configuration with one changed value per disposable copy and rerun the original locked command after each control."
requirements-completed: [DATA-01, DATA-02]
coverage:
  - id: 07-03-canonical-contract
    description: Generated installations preserve canonical equivalence under permutations and volatile evidence and report only supported changes with sufficient coverage.
    requirement: DATA-01
    verification:
      - kind: integration
        ref: "tests/phase07_properties.rs#phase07_prop_canonical_equivalence, phase07_prop_contract_and_coverage"
        status: pass
    human_judgment: false
  - id: 07-03-privacy-authorization
    description: Generated artifacts and requests preserve independent retention and export authorization and opaque marker isolation.
    requirement: DATA-02
    verification:
      - kind: integration
        ref: "tests/phase07_properties.rs#phase07_prop_retention_authorization, phase07_prop_export_authorization"
        status: pass
    human_judgment: false
  - id: 07-03-workflow-local
    description: The read-only workflow configuration targets the exact locked Cargo property command.
    verification:
      - kind: other
        ref: "07-03-PLAN.md Task 2 YAML contract and cargo test --locked --test '*_properties'"
        status: pass
    human_judgment: false
duration: 9min
completed: 2026-12-23
status: complete
---

# Phase 07 Plan 03 Summary

Four generated checks exercise the private fixture model and report directly. A dedicated GitHub Actions job runs the same locked Cargo property target.

## Performance

- Verification recorded from 2026-12-23T19:56:23.994Z through 2026-12-23T20:05:21Z.
- Two tasks finished in two signed commits across two files.

## Accomplishments

- `phase07_prop_canonical_equivalence` reverses pairs of distinct installations, changes each volatile field independently, and checks that each reproducible change modifies the same installation.
- `phase07_prop_contract_and_coverage` checks exact unsupported version and axis diagnostics, absent and incomplete coverage, keyed uncertainty, and a complete-coverage removal.
- `phase07_prop_retention_authorization` varies selection, policy, artifact kind, encoding, and screening, and checks exact bytes and content identifiers for retained artifacts.
- `phase07_prop_export_authorization` varies intent, field selection, and redaction independently, and checks that marker changes preserve safe references, canonical bytes, digest, and the preview.
- The workflow runs on PRs to and pushes on `main` and `develop`. It uses 128 cases for those events and 1,024 for the 03:17 UTC schedule with the explicit `develop` checkout ref. The pinned checkout disables credential persistence. The job reports Rust and Cargo versions.

## Task Commits

1. Task 1, standalone property target — `aaee9d4d3bfc7fc9dddbfba863cb59e34b27db2c`.
2. Task 2, dedicated property job — `f728fd1e2ac366600886e3e62e606bb654716ba5`.

Planning evidence is ready for the parent workflow to reconcile onto `workspace/denniyahh`.

## TDD and Control Evidence

- The exact nextest property command exited 100 with one named failure and three passes after removing only canonical row sorting. The failing assertion was `permuted captures have identical preimages`. GSD returned `RED_EVIDENCE_OK` from `.gsd/tdd-evidence/07-03/01-red.json`. Restoring sorting gave four passes on the same command. The saved JUnit report shows two distinct scopes reordered in the shrunk example.
- Fourteen further controls independently changed a comparison axis, complete or keyed-unknown coverage, artifact selection, absent or inapplicable policy, artifact kind, encoding or screening, and export intent, empty selection, field selection or redaction. Each exited 100 on its intended assertion and each restored run exited 0 with four passes. The two shared source files match their Wave 2 commits byte for byte.
- The workflow parser rejected the missing baseline file. It also rejected a wrong target, swapped case counts, and swapped event and schedule ref outcomes in individual disposable copies, each with exit 1 and the corresponding `target`, `cases`, or `ref` diagnostic. Cargo rejected the unmatched target with exit 101. The unchanged parser and locked wildcard command passed after each repair, with four property tests per run.

## Verification

Host Linux evidence covers `f728fd1e2ac366600886e3e62e606bb654716ba5`.

| Command | Result |
| --- | --- |
| `cargo fmt --check` | Passed |
| `cargo build --locked` | Passed with existing unused `walkdir` manifest warning |
| `cargo nextest run --locked --no-tests=fail -E 'test(phase07)'` | 12 passed |
| `cargo nextest run --locked --no-tests=fail -E 'test(profiles) or test(taxonomy)'` | 37 passed |
| `cargo test --locked --test '*_properties'` | 4 passed at each of `PROPTEST_CASES=128` and `PROPTEST_CASES=1024` |
| `cargo nextest run --locked --no-tests=fail` | 838 passed and 1 existing skip, 246.877 seconds on retry |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Passed |
| `cargo machete` | Passed |
| `cargo deny --locked --offline check` | Cached advisories, bans, licenses and sources passed. The cache reported existing duplicate `syn` and yanked Serde entries. |
| Commit range Gitleaks and signatures | Both signed commits verified. The scan found no leaks. |

The first full run stopped at `test_typesafe_skips_project_only_agent_rules` with 203 passes, one failure, and one skip among the tests it reached. The marked row reported two loopback connections, while the CLI reported that its TypeSafe check was skipped. The test and implementation are unchanged from the prior wave. The isolated test passed, then it and the full suite passed at the same head. The cause of the initial observation is unverified. Both attempts are preserved under `.gsd/tdd-evidence/07-03/`.

## Hosted Evidence

This wave verified the workflow and both case counts locally. The PR check at the publication head, integration-branch required status, and a scheduled run remain unverified. GitHub requires the workflow file on its default branch before the schedule can trigger. [GitHub Actions schedule event](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#schedule)

## Deviations and Checkpoints

The property target used one targeted assertion RED against a disposable mutation because the shared implementation was already present. The committed property target passes against the restored implementation. No operator checkpoint arose.

## Self-Check: PASSED

Both committed artifacts exist, both task commits are reachable from the tested head, and the worktree has no changes to the shared modules, workflow, or tests.

## Advisory wave self-check

The committed scope is the property target and its read-only workflow. The local YAML controls and both case counts support the job's stated behavior. The first full run hit an existing loopback test failure. The isolated test and full retry passed at the same commit, with the cause unverified. Gitleaks found no leaks in the two wave commits. GitHub reports `main` as the default branch and zero required status checks on `develop`. Hosted PR and scheduled execution are distinct evidence. The existing structural-map advisory remained at 32 elements.
