---
phase: 03-doctor-cli-hardening
plan: "14"
subsystem: sync
tags: [rust, typesafe, snapshots, git, tdd]
requires:
  - phase: 03-08
    provides: Candidate-byte approval and the approved boundary-test substitutions
  - phase: 03-10
    provides: Remote push state-save and no-op handling
  - phase: 03-13
    provides: Proposal remote precondition and local bare-repository controls
provides:
  - "Coherent classification, scan, and request inputs for TypeSafe"
  - "Exact original, local, and prepared candidate approval identities"
  - "Guarded replacement, applied-only ledger, and verified fetched-base identity"
affects: [03-VERIFICATION]
tech-stack:
  added: []
  patterns: ["Capture immutable raw versions in the classifier", "Stage both ledger choices before applying templates", "Verify Git base blobs with existing object checks"]
key-files:
  created: []
  modified: [src/main.rs, src/sync/mod.rs, src/sync/staging.rs]
key-decisions:
  - "Use the existing path mapping and classifier for both evaluation and automatic push eligibility."
  - "Use exact raw hashes at the replacement boundary and the established EOL normalization only at the Git blob boundary."
  - "Record deterministic decision and replacement evidence and keep external request-time concurrency unverified."
requirements-completed: [SEC-05, CLI-04]
coverage:
  - id: D1
    description: "The same captured versions drive classification, scans, request text, and exact approval"
    requirement: SEC-05
    verification:
      - kind: unit
        ref: "src/main.rs#test_typesafe_request_preparation_uses_classified_snapshot"
        status: pass
      - kind: unit
        ref: "src/sync/mod.rs#test_agent_rules_approval_requires_matching_snapshots"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_authorisation_is_bound_to_the_evaluated_bytes"
        status: pass
    human_judgment: false
  - id: D2
    description: "An observed mismatch skips the guarded write and persists only applied changes"
    requirement: SEC-05
    verification:
      - kind: unit
        ref: "src/sync/staging.rs#test_checked_agent_write_keeps_stale_target"
        status: pass
      - kind: unit
        ref: "src/sync/mod.rs#test_push_updates_records_only_applied_agent_write"
        status: pass
      - kind: unit
        ref: "src/sync/mod.rs#test_push_updates_all_skipped_keeps_existing_ledger"
        status: pass
    human_judgment: false
  - id: D3
    description: "Remote publication verifies the approved original against the verified fetched base"
    requirement: SEC-05
    verification:
      - kind: unit
        ref: "src/sync/mod.rs#test_remote_agent_approval_requires_fetched_original"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_authorised_remote_crlf_bytes"
        status: pass
    human_judgment: false
  - id: D4
    description: "The production CLI outcome reports a stale skip and exits 1"
    requirement: CLI-04
    verification:
      - kind: unit
        ref: "src/main.rs#test_push_stale_agent_rules_cli_outcome"
        status: pass
    human_judgment: false
actuals:
  tokens: 21066
  tasks: 3
  commits: 6
commits: 6
plan_head_before: aa961abd3eacc58613ded3a8a594d5a354163aa5
plan_head_after: 251ab0e3156e889791857faf4b8e4bf570280388
duration: "26 min"
completed: 2026-12-11
status: complete
---

# Phase 03 Plan 14: TypeSafe Publication Consistency Summary

The TypeSafe request uses the raw policy versions captured while classifying the managed file. Automatic approval binds the raw original, raw candidate, and prepared publication bytes. A stale observation at replacement withholds the agent edit. The ledger reflects applied changes, and remote publication compares the approved original with the verified fetched base. This addresses CR-01. [Issue #11](https://github.com/denniyahhco/universal-dev-env/issues/11)

## TDD Gate Compliance

| Control | Observed RED | Signed RED | Signed GREEN |
| --- | --- | --- | --- |
| `test_typesafe_request_preparation_uses_classified_snapshot` | The inert recorder received independently prepared candidate text. | `db7d88e` | `48f5efa` |
| `test_agent_rules_approval_requires_matching_snapshots` | Changing only the original retained candidate-only permission. | `db7d88e` | `48f5efa` |
| `test_checked_agent_write_keeps_stale_target` | The read-only replacement check accepted a stale fixture target. | `5722ee6` | `fcf3f38` |
| `test_push_updates_all_skipped_keeps_existing_ledger` | The real skip-only path changed whitespace in the otherwise unchanged ledger. | `5722ee6` | `fcf3f38` |
| `test_remote_agent_approval_requires_fetched_original` | The verified Git no-change check accepted a distinct approved original. | `5722ee6` | `fcf3f38` |
| `test_push_stale_agent_rules_cli_outcome` | The skip-only observation produced a zero-file success count. | `d70d8b4` | `251ab0e` |

Each `cargo nextest run --no-tests=fail --bin ude <named test>` RED exited 100 and received `RED_EVIDENCE_OK` against fresh JUnit evidence. The named GREEN boundary checks passed. The snapshot tracer passed twice, including ordinary CLI request and refusal regressions.

## Evidence Scope

- The request recorder saw both raw versions and both exact transformed versions under the publish-relative path before one inert request. Separate override, logic, and per-buffer scan refusals made zero requests. Ordinary CLI fixtures confirmed parameterization and candidate byte parity.
- The read-only replacement controls compared matching inputs with independent original changes, candidate changes, deletion, and both override forms. Staged scratch-file tests exercised the real replacement and ancestor bookkeeping after the guard was present. They verified skip-only and partial success, exact unchanged ledger bytes for the skip-only case, and the existing I/O failure report after an ordinary replacement.
- An inert Git check compared independent originals through the verified fetched-base path. Ordinary local bare-repository CLI fixtures confirmed CRLF approval, the configured proposal and direct paths, and state-save and remote-failure handling.
- The CLI mapper test passed independent skip-only and partial-success observations through the production outcome mapper. Both returned exit 1 with the stale-path reason. The partial outcome retained the ordinary success count. The skip-only outcome carried no publication success.
- The replacement check and rename are separate operations. A writer that does not coordinate with the operation can change a path after the check. Request-time CLI edit, deletion and override behavior by external writers remains unverified. The existing coverage ledger entry 4 remains open.

## Verification

- The full Linux suite passed 552 unit and 154 integration tests, with one existing test ignored. Formatting, Clippy, cargo-deny, cargo-machete and Windows test compilation exited 0. Cargo-deny reported zero advisory errors, three yank warnings and one duplicate-dependency warning. Native macOS and Windows runtime behavior remain unverified.
- Scoped nightly branch coverage exited 0 after 8 unit and 8 integration tests. The report is `target/phase03-gap-14/coverage.txt`.

| Source | Lines | Branches |
| --- | --- | --- |
| `src/main.rs` | 43.12% | 40.70% |
| `src/sync/mod.rs` | 14.44% | 32.70% |
| `src/sync/staging.rs` | 76.27% | 58.82% |

| Safe mutation scope | Candidates | Caught | Missed | Unviable | Timeout | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Snapshot match, checked replacement, verified base | 14 | 13 | 0 | 1 | 0 | 0 |
| Request, proposal and outcome decisions, approval predicate | 16 | 11 | 0 | 5 | 0 | 0 |

The mutation runs used read-only decisions and inert request recording. All four generated replacements for the request-preparation function were unviable. Its in-process recorder RED and four independent refusal controls provide the executable evidence for that path. Mutation coverage of the write-capable application and ledger-commit paths remains unverified. The explicit failing controls and guarded scratch-file fixtures cover the observed mismatch and ledger outcomes. The signer and repository audit source files match the starting revision, so Plans 03-11 and 03-12 carry their measured mutation evidence. Scope lists and logs are in `target/phase03-gap-14/`.

The repair tree was `251ab0e`. Checks used Cargo and Rust 1.100.1, Rust nightly 1.102.0 for coverage, Git 2.56.1, nextest 0.9.152, cargo-mutants 27.1.0, cargo-llvm-cov 0.9.4, and cargo-deny 0.22.3. Exact gate exits and logs are recorded in `target/phase03-gap-14/gates.tsv` and the adjacent files.

The graph was refreshed and resolved the request, replacement and outcome functions. Phase-level verification remains open.

## Self-Check: PASSED

The changed files, six RED records, verified commits, and coverage report were checked. The documented test counts match the completed runtime logs.
