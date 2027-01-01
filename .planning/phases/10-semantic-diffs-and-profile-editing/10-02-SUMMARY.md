---
phase: 10-semantic-diffs-and-profile-editing
plan: "02"
subsystem: eidetic-diff
tags: [rust, cli, history, coverage, tdd]
actuals:
  tasks: 2
  commits: 5
requirements-completed: [DIFF-01]
coverage:
  - id: D1
    description: Saved diff resolves baselines and IDs offline and preserves equal observations.
    requirement: DIFF-01
    verification:
      - kind: e2e
        ref: tests/e2e_lifecycle.rs#test_diff_cli_saved_identity
        status: pass
    human_judgment: false
  - id: D2
    description: Comparable complete evidence establishes absence while partial and unrelated scopes preserve uncertainty.
    requirement: DIFF-01
    verification:
      - kind: e2e
        ref: tests/e2e_lifecycle.rs#test_diff_cli_coverage_recovery
        status: pass
      - kind: integration
        ref: tests/phase10_properties.rs#diff_coverage_
        status: pass
    human_judgment: false
completed: 2027-01-01
status: complete
---

# Phase 10 Plan 02 Summary

`eidetic diff` compares checked saved observations offline, shows equal and changed retained fields, and gates inferred absence on comparable population evidence and complete coverage on the absent side.

## Worktree and commits

- Worktree `agent-p10-02-52bdc39` on `worktree-agent-p10-02-52bdc39`.
- Verified base `acbee6135cae396663834a3758cee0d142028667` and clean final head `a2528284ab36f30fa9a4b6aca19970d23ba52564`.
- All five commits have verified SSH signatures and `Co-Authored-By: GPT-6.2 Sol <noreply@openai.com>`.

| Commit | Gate | Change |
|---|---|---|
| `b1f8ee4` | RED | Specify saved selector identity |
| `16c76c0` | GREEN | Compare checked saved observations |
| `764dfe3` | RED | Specify coverage-gated observed changes |
| `9ab51d1` | GREEN | Gate observed changes on comparable evidence |
| `a252828` | Refactor | Expose screened retained facts to internal callers |

## TDD gate compliance

Evidence lives in `agent-p10-02-52bdc39/.gsd/tdd-evidence/10-02/`. Each RED record retains the actual nextest command, exit status, fresh unedited JUnit, console log, semantic assessment and GSD verdict.

| Task | RED witness | Result | Semantic assessment |
|---|---|---|---|
| 1 | `test_diff_cli_saved_identity` | Exit 100, one failed in 0.011 s, `RED_EVIDENCE_OK` in `task1.verdict.json` | Help ran successfully. The intended assertion failed because `diff` help lacked `baseline:NAME`. |
| 2 | `test_diff_cli_coverage_recovery` | Exit 100, one failed in 5.191 s, `RED_EVIDENCE_OK` in `task2.verdict.json` | The test observed actual access denial, restored access, and got complete recovery coverage. It failed at the intended removal assertion. |

Both RED commits precede their GREEN commits.

## Verification

| Locked offline nextest selection | Passed | Test time | Run ID |
|---|---:|---:|---|
| `test_diff_cli_saved_identity` | 1 | 8.006 s | `a64deac5-b5e7-439a-bc18-4657740827bf` |
| `test_history_cli_compare_survives_later_edits` | 1 | 7.478 s | `574568ff-cece-43ef-aa68-c5b108e21c4a` |
| `diff_declared_` | 4 | 714.311 s | `1a68f1f8-ce61-489d-93d3-ed8dbcf2ec11` |
| `test_diff_cli_coverage_recovery` | 1 | 4.325 s | `3f1dae28-99b0-4335-9b2b-181390866640` |
| `diff_coverage_` | 3 | 28.377 s | `7a7ae9f7-1390-49d5-97e6-efef41097525` |
| `test_history_cli_compare_with_scope_gap` | 1 | 1.471 s | `574e7ad5-e94f-493f-a053-9683b07b21d5` |
| `test_diff_cli_` and invalid retained inputs | 7 | 22.132 s | `ebc72301-f17c-416d-8b60-4866dfd2732f` |
| Final-head LLVM instrumented comparison checks | 7 | 37.248 s | `9b28edf0-c253-4b0b-a652-efca848b0c84` |

- Formatting, staged diff checks, and locked Clippy with warnings denied passed for the binary and both affected test targets.
- Targeted LLVM coverage measured 389/481 lines and 44/68 branches in `src/scan/history/compare.rs`, and 198/230 lines and 34/58 branches in `src/scan/history/mod.rs`. Full per-file results are in `llvm-coverage.json`.
- The mutation baseline passed. All five selected target-equality and absence mutations were caught in 2 minutes. These controls cover explicit absence, present evidence, and both directions of the complete-coverage guard. Logs are in `mutation/mutants.out/`.

## Controls and decisions

- T-10-03. Baseline and ID selectors yielded identical output against the same saved IDs in text and JSON. Provider fixtures were removed before diff. Unknown baselines, invalid selectors, corrupt bodies and unsupported retained schemas produced fixed diagnostics. The store's file inventory and bytes survived comparison.
- T-10-04. Real denial and an unrelated project root yielded side facts and gaps. Restored complete coverage proved one removal, and reversing sides proved one addition. A matched partial empty scope withheld the removal verdict. Generated Flatpak fixtures varied target, population, completeness, slot, withheld identity, duplicate identity and field knowledge. Known changes remained visible beside gaps. Separate fixtures proved explicit presence transitions, service field knowledge, and that an edit to file contents leaves the retained presence fact equal.
- T-10-SC. Cargo checks used the existing locked dependencies offline. The commit range contains the six declared Rust files.
- [auto] Run declaration properties through the installed binary with a cap of 24 cases per property after the direct comparison moved behind the checked history reader. The earlier full declaration property run passed, and the cap keeps future subprocess-heavy runs within the shared CI budget. Saved-coverage properties have a cap of 12 cases plus a deterministic partial-empty control.
- Intermediate GREEN runs caught two fixture issues. The inventory was narrowed to the saved store to avoid traversing a fixture directory symlink, and the duplicate-identity fixture was corrected to hold the second app in both captures. The mutation launcher was retried with the host user bus and its required memory cap after it exited before testing.

## Remaining verification

- The portable unsupported-history test requires a non-Linux host. Linux was the exercised platform.
- The orchestrator owns the full post-wave suite and pre-push checks.

## Integrated verification

Linux locked build passed at 6bf2dbe with code from a252828. Summary [ 332.424s] 1135 tests run: 1135 passed (1 slow), 2 skipped
