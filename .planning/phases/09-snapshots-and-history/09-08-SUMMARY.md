---
phase: 09-snapshots-and-history
plan: "08"
subsystem: history-verification
tags: [rust, cli, snapshot-history, proptest, ci]
requires:
  - phase: 09-07
    provides: Offline comparison with checked selectors, pinned profiles, and typed coverage gaps
provides:
  - Generated persistence and comparison invariants through the CLI and the in-process writer and reader
  - Independent positive-count CI checks for Phase 9 properties and history CLI lifecycle tests
  - An executable specification contract for commands, formats, diagnostics, and limits
affects: [semantic-diffs, history-ci]
actuals:
  tokens: 30497
  tasks: 3
  commits: 3
commits: 3
plan_head_before: 97daf9cae7c18fa0dfa90c4388f87fb3bf4f766d
plan_head_after: f6f59da0e8cfa743c011f9f1ada3c0616a23caa3
key-files:
  created:
    - tests/phase09_properties.rs
    - src/scan/history/tests/generated_history_cases.rs
    - src/scan/history/tests/verification_cases.rs
    - src/scan/history/tests/history_docs_cases.rs
  modified:
    - .github/workflows/property-tests.yml
    - src/scan/history/tests.rs
    - docs/SPECIFICATION.md
key-decisions:
  - "[auto] Split the generated history model across the named real-CLI target and an in-process persistence property. This preserves end-to-end checks and exercises screening, names, profile pins, and meaningful records without repeating sanitizer startup in each CLI process."
  - "[auto] Exercise the actual CI step bodies with a synthetic Cargo executable. This tests both successful output and controls that admit empty runs or swallow Cargo failures when the corresponding guard is removed."
requirements-completed: [HIST-01, HIST-02]
coverage:
  - id: generated-history
    description: "Reopened captures and their comparisons preserve identities, names, profile pins, and completeness guards across changing source populations and subsequent saves."
    requirement: HIST-02
    verification:
      - kind: e2e
        ref: "tests/phase09_properties.rs#phase09_prop_cli_preserves_empty_and_partial_history"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests/generated_history_cases.rs#generated_named_pinned_history_matches_scope_model"
        status: pass
    human_judgment: false
  - id: property-target-gate
    description: "The required job runs the named Phase 9 property target and rejects empty, missing, and failed selections."
    requirement: HIST-01
    verification:
      - kind: unit
        ref: "src/scan/history/tests.rs#phase09_property_gate_requires_a_nonempty_target"
        status: pass
    human_judgment: false
  - id: history-cli-gate
    description: "The required job independently verifies a nonempty history CLI lifecycle run and retains the Phase 8 selection."
    requirement: HIST-01
    verification:
      - kind: unit
        ref: "src/scan/history/tests.rs#phase09_history_cli_gate_requires_nonempty_selection"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_history_cli_compare_survives_later_edits"
        status: pass
    human_judgment: false
  - id: history-specification
    description: "The specification describes explicit local saves, selectors, comparable coverage, the default output format, and uncertainty and storage limits."
    requirement: HIST-02
    verification:
      - kind: unit
        ref: "src/scan/history/tests.rs#history_docs_match_cli_contract"
        status: pass
    human_judgment: false
duration: 55min
completed: 2026-12-30
status: complete
---

# Phase 9 Plan 08 Summary

History now has generated persistence checks, two independently counted Linux CI selections, and a CLI specification checked against the executable command tree.

## Signed commits

- `299f286` tests generated history from the CLI and through the production writer, reader, and comparator.
- `8b20060` requires a named Phase 9 property smoke run and a separate history CLI lifecycle selection in the property job.
- `f6f59da` documents history defaults, scope compatibility, retry and storage limits, and uncertain-commit lookup.

## Verification

| Command | Observed result |
| --- | --- |
| `PROPTEST_CASES=128 cargo nextest run --locked --test phase09_properties --no-tests=fail -E 'test(phase09_prop_)'` | 1 passed in 21.909 s |
| `PROPTEST_CASES=1024 cargo nextest run --locked --test phase09_properties --no-tests=fail -E 'test(phase09_prop_)'` | 1 passed in 138.866 s |
| `PROPTEST_CASES=1024 cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::generated_history_cases::generated_named_pinned_history_matches_scope_model)'` | 1 passed in 119.574 s |
| `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::phase09_property_gate_requires_a_nonempty_target)'` | 1 passed |
| `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::phase09_history_cli_gate_requires_nonempty_selection)'` | 1 passed |
| `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(test_history_cli_)'` | 11 passed |
| `PROPTEST_CASES=1 cargo test --locked --test phase09_properties` | 1 passed with a positive libtest count |
| `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(=scan::history::tests::history_docs_match_cli_contract)'` | 1 passed |
| `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(scan::tests::docs::)'` | 1 passed |
| `cargo test --workspace --locked -- --test-threads=1` at `f6f59da0e8cfa743c011f9f1ada3c0616a23caa3` | Exit 0, 1,104 passed across seven targets, 0 failed, 2 intentionally ignored entries |

The full suite ran on the Linux host through buildq. It reported 849 binary unit, 228 lifecycle, 13 naming, 1 naming property, 5 Phase 7 property, 7 Phase 8 property, and 1 Phase 9 property tests passed. The ignored entries were the parity-corpus generator and the isolated publication child. The publication suite invokes the latter as a helper. The exact head and suite output are kept under `.gsd/tdd-evidence/09-08/` in the phase worktree.

The A4 fixtures observed an empty valid store after a first publication interruption, successful reader recheck during bootstrap, bounded receipt retry, and retention of the previous complete snapshot when instability remained. The A5 fixture reproduced the original offline comparison after later saves and profile edits. These observations use disposable stores. The specification describes the required Linux filesystem primitives and the uncertainty path when the catalog replacement cannot be confirmed durable.

The last-complete control suppressed eligible references and failed with zero references where two were expected. GSD accepted the original nextest JUnit as `RED_EVIDENCE_OK`. The restored property passed. Each CI fixture rejected empty output, a missing target, and a nonzero exit after a passing summary. Removing the count check admitted the empty result. Removing pipefail admitted the nonzero Cargo result. The history fixture also rejected omitted and wrong filters. The docs check failed when the uncertain-commit label was removed and passed after restoration.

## Advisory self-check

- The specification examples parse with the real CLI definitions, and the docs contract checks the actual text defaults, selector grammar, gap and coverage labels, and storage bounds.
- The worktree’s Wave 8 code and docs diff passed a redacted Gitleaks scan. Fixtures use disposable roots and invented markers. Cargo manifests and the lockfile are unchanged.
- Workspace Clippy with warnings denied and formatting passed at the final head. Cargo Machete and offline Cargo deny passed with the existing duplicate Syn and yanked Serde warnings. The installed macOS and Windows targets passed offline all-target compile checks with existing warnings outside the phase changes.
- The 1,024-case local timings measure the new properties. Hosted Actions results and non-Linux runtime coverage remain unverified.

## Deviations

The generated model pairs fast CLI captures with in-process named and pinned cases to keep the full case count affordable. The first CI contract run exposed stray patch markers in the synthetic Cargo script. The marker-free fixture passed the exact rerun and each control. The recorded token count is a lower bound from the committed diff and retained verification output.

## Self-Check: PASSED

The three signed commits and all named artifact paths were checked in the active phase worktree.
