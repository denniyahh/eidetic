---
phase: 10-semantic-diffs-and-profile-editing
plan: "08"
subsystem: [cli, ci, testing]
tags: [eidetic, semantic-diff, profile-edit, tdd]
requires:
  - phase: 10-07
    provides: Confirmed publication of an exact reviewed successor
provides:
  - An executable review, save and reopen journey
  - Independently guarded Phase 10 workflow selections
affects: [phase-10-verification]
actuals:
  tasks: 2
  commits: 4
tech-stack:
  added: []
  patterns: [Executable documentation, isolated Cargo verdict fixtures]
key-files:
  created: [src/profiles/tests.rs]
  modified: [README.md, docs/SPECIFICATION.md, tests/e2e_lifecycle.rs, .github/workflows/property-tests.yml, src/profiles/mod.rs, tests/phase10_properties.rs]
key-decisions:
  - "[auto] Run the seven focused selections in a parallel job to preserve the 10-minute budget and keep event-count property generation in the existing job."
  - "[auto] Use finite shell verdicts as inputs to the generated check so increasing the case count does not increase process launches."
requirements-completed: [DIFF-01, DIFF-02]
coverage:
  - id: D1
    description: "The README's offline comparison, preview, token confirmation and reopen run on the actual binary with the original pins preserved."
    requirement: DIFF-02
    verification:
      - kind: e2e
        ref: tests/e2e_lifecycle.rs#test_diff_cli_documented_journey
        status: pass
      - kind: e2e
        ref: tests/e2e_lifecycle.rs#test_profiles_edit_cli_save_reopen
        status: pass
    human_judgment: false
  - id: D2
    description: "The specification documents selectors, screened reports, mapping evidence, historical intent and all four edit previews."
    requirement: DIFF-01
    verification:
      - kind: e2e
        ref: tests/e2e_lifecycle.rs#test_diff_cli_relationship_evidence
        status: pass
      - kind: e2e
        ref: tests/e2e_lifecycle.rs#test_diff_cli_historical_intent
        status: pass
      - kind: e2e
        ref: tests/e2e_lifecycle.rs#test_diff_cli_documented_journey
        status: pass
      - kind: unit
        ref: src/scan/history/tests.rs#history_docs_match_cli_contract
        status: pass
    human_judgment: false
  - id: D3
    description: "The workflow requires positive counts and successful Cargo exit status for every named property, CLI and binary selection."
    verification:
      - kind: unit
        ref: src/profiles/mod.rs#phase10_ci_guards
        status: pass
      - kind: integration
        ref: tests/phase10_properties.rs#diff_ci_one_bad_selection_fails_the_gate
        status: pass
      - kind: integration
        ref: ".github/workflows/property-tests.yml#Run Phase 10 selections"
        status: pass
    human_judgment: false
duration: 22min
completed: 2027-01-01
status: complete
---

# Phase 10 Plan 08 Summary

The worked example compares two exact declarations, reviews a selective compiler copy, confirms it to a fresh file and resolves the saved revision. The specification covers saved intent and mapping evidence, and the parallel CI job requires each Phase 10 selection to report passing tests.

## TDD Gate Compliance

| Task | RED | GREEN | Evidence |
| --- | --- | --- | --- |
| Documented journey | `423a20c` | `6d1829b` | [JUnit](task1-junit.xml), [record](task1.json), [verdict](task1-verdict.json), [GREEN run](task1-final.log) |
| CI selections | `9836350` | `9eaea3d` | [JUnit](task2-junit.xml), [record](task2.json), [verdict](task2-verdict.json), [GREEN run](task2-nextest.log) |

Both RED runs selected one test, exited 100, returned `RED_EVIDENCE_OK` and were semantically checked. Task 1 failed at the explicit assertion for the missing README commands. Task 2 failed at the explicit assertion for the missing workflow step. Each RED commit precedes its corresponding GREEN commit. The first workflow attempt exposed a fixture extractor that stopped at a blank line. The extractor now preserves blank lines, and the rerun records the workflow script's actual exit status.

## CI Invariants

- `phase10_ci_guards` checks all seven exact Cargo invocations and distinct result logs. Its positive fixture passes. A zero-test summary, a missing target, and failure after a passing-looking summary all stop the actual script. Disposable controls widen only the count rule, remove only pipefail or errexit, or append to a stale success log. Each control admits its matching bad result.
- `diff_ci_one_bad_selection_fails_the_gate` generates the position and type of a bad result among otherwise successful selections. It tests the script's actual exit status and invocation prefix using 21 isolated shell trials. The original wildcard property job exercises the invariant under the existing event case policy. The parallel job runs the explicitly named `phase10_properties` target as separate `diff_` and `edit_` selections with one generated case. Both jobs use test optimization level 1 and have a 10-minute limit.
- The comparison and edit evidence addresses T-10-15. The shell and generated guard controls address T-10-16. Locked local checks and the unchanged Cargo manifests address T-10-SC for this plan.

## Self-Check: PASSED

- **Scope.** The linked checkout remained on `worktree-agent-p10-08-26c8472` from `7846322f624e47839b2a2f60df6e67240d027560`. Exactly the seven declared files changed. The working tree is clean and the commits are local. The summary uses the ignored worktree fallback because the sibling path is read-only in this session.
- **Commits.** Verified the signatures and exact `Codex GPT-6.2 Sol <noreply@openai.com>` trailers on `423a20c`, `6d1829b`, `9836350` and `9eaea3d`. Final head is `9eaea3d4b5bf6832607562368082c623b06bb3cd`. All seven file hashes match the [verification manifest](verified-files.sha256).
- **Documentation.** The [final Task 1 run](task1-final.log) passed five tests in 4.08s, including the offline journey, all four save/reopen operations, the shipped mapping example, historical intent and the history documentation contract. The journey rejects stale review and occupied output, and the executable provider witness leaves no invocation during review.
- **Workflow.** The [actual workflow script](workflow-green.log) exited 0 in 3m25s on the local Linux checkout. It passed 15 diff properties, 20 edit properties and related tests, 12 diff CLI tests, 9 edit CLI tests, 1 screened-selection test, 6 publication-boundary tests and 1 CI guard test. The [Task 2 nextest run](task2-nextest.log) passed four tests in 3.51s, including the guard property with `PROPTEST_CASES=1024` and both Phase 9 controls.
- **Static checks.** Formatting, diff checks, Bash syntax, ShellCheck, and [targeted Clippy](targeted-clippy.log) with warnings denied passed. Parsed YAML before and after was identical after removing the new parallel job. Guard mutations were scoped to the new shell logic.
- **Coverage metadata.** The [GSD coverage classifier](coverage-verdict.json) accepted all three entries as automatically covered.
- **Remaining checks.** The orchestrator owns the full post-wave suite, coverage and pre-push gates. Hosted timing, hosted check status and non-Linux platform behavior are unverified in this checkout.

## Integrated verification

Linux build passed at 6ff4237 with code from 9eaea3d. The full nextest run passed 1,191 tests with two skipped. Phase review findings are tracked in issue #36.
