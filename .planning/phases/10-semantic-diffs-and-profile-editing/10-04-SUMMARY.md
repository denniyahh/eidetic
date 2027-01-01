---
phase: 10-semantic-diffs-and-profile-editing
plan: "04"
status: complete
requirements-completed: [DIFF-01]
plan_head_before: 9c3ee4c73ec43e339b7f092063d650dc1ef87621
plan_head_after: fcdaaf1c19f09c7a2d032c79d63df261c2626be5
actuals:
  tasks: 2
  commits: 4
commits: 4
duration: 25min
completed: 2027-01-01
coverage:
  - id: D1
    description: "Exact setting and reason filters preserve side identity, scope gaps, and mapping provenance."
    requirement: DIFF-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_diff_cli_filters"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_diff_cli_compiler_pins"
        status: pass
    human_judgment: false
  - id: D2
    description: "Text and JSON agree on ordered rows, safe values, origins, and totals."
    requirement: DIFF-01
    verification:
      - kind: integration
        ref: "tests/phase10_properties.rs#diff_report_projection_order_intersection_and_privacy"
        status: pass
      - kind: integration
        ref: "tests/phase10_properties.rs#diff_report_malformed_identity_is_never_echoed"
        status: pass
    human_judgment: false
  - id: D3
    description: "Unsafe and ambiguous observations are withheld from reports and adoption."
    requirement: DIFF-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_diff_cli_private_inputs"
        status: pass
      - kind: unit
        ref: "src/profiles/evidence.rs#diff_screened_selection"
        status: pass
    human_judgment: false
---

# Eidetic plan 10-04 summary

## Accomplishments

- Added exact setting and reason filters to the installed `eidetic diff` command. Parallel slots and different targets stay distinct. Empty results retain side headers, scope coverage, gaps, and mapping provenance.
- Both renderers consume one ordered projection. Counts separate factual deltas from per-side intent reasons. Generated controls compare the output with an independent expected model.
- Withheld unsafe and ambiguous observations before filtering and scalar selection. Synthetic controls cover saved evidence, both renderers, errors, malformed history, and the value available to adoption.

## Self-Check

| Task | Signed RED | Signed GREEN | Actual RED evidence |
| --- | --- | --- | --- |
| Exact setting and reason filters | `83c6a43` | `cbb4057` | `test_diff_cli_filters` succeeded at help invocation, then failed the assertion for `--setting <SETTING>`. Nextest exited 100 with one failure in 0.014 s. GSD returned `RED_EVIDENCE_OK`. |
| Unsafe and ambiguous evidence | `ed30ee4` | `fcdaaf1` | `test_diff_cli_private_inputs` saved the isolated observation, checked the synthetic input and stored bytes, and reached a successful mapped diff. It failed because the version fact exposed both candidates instead of a withheld state. Nextest exited 100 with one failure in 0.954 s. GSD returned `RED_EVIDENCE_OK`. |

- `.gsd/tdd-evidence/10-04/` contains the unchanged JUnit reports and the classifier's `01.verdict` and `02.verdict`. Git verified all four SSH signatures and the exact `GPT-6.2 Sol <noreply@openai.com>` trailer. The committed diff matches the instrumented patch. The checkout is clean and the base-to-head diff contains only the six declared files.
- The locked Linux nextest selection passed 14 tests in 155.218 s on the final tree under nightly line and branch instrumentation. It included the complete Linux `test_diff_cli_` selection, the direct selection test and both report properties. See `coverage-junit.xml` and `coverage.json`. The first uninstrumented selection also passed 14 tests before the CLI witness optimization and dashed-key check.
- Targeted Clippy with warnings denied, formatting, and the staged diff check passed. The locked dependency manifests match the plan base.

| Changed file | Lines covered | Branches covered |
| --- | ---: | ---: |
| `src/profiles/diff.rs` | 394/410 | 66/72 |
| `src/profiles/diff/report.rs` | 372/376 | 61/70 |
| `src/profiles/evidence.rs` | 434/462 | 115/166 |

The installed CLI tests exercised argument routing. LLVM attributed zero covered instrumentable lines to `src/cli/mod.rs` in this selection.

- The scoped mutation baseline passed both selected tests. Six mutants were caught in about two minutes, with zero survivors, timeouts, or build failures. Tests discriminated removal or inversion of filter conjunction, canonical identity matching, scalar identity screening, multi-version withholding, label screening, and version screening. See `mutation-guard/mutants.out/outcomes.json`. The first wrapper invocation exited before running Cargo because the sandbox could not reach the user service bus.
- T-10-07 is covered by the distinct-slot and distinct-target controls, empty filtered results, and the independent counts model. T-10-08 is covered by synthetic marker controls on storage, output, diagnostics, and the shared selection path. T-10-SC is covered by locked, offline runs and matching dependency manifests.

## Decisions and remaining checks

- [auto] Encode each observed setting as canonical JSON prefixed with `observed:`. The full identity includes an explicit slot and the capture target ID so names can contain delimiters and parallel targets remain distinguishable.
- [auto] Preserve scope coverage and mapping provenance through filtering. Their relevance can extend beyond the displayed rows.
- [auto] Keep the configured proptest case count and reuse CLI executions for duplicate generated inputs. This reduced the measured projection witness from 481.205 s uninstrumented to 127.574 s instrumented.
- [auto] Run the six mutations within the agent's verified 8 GiB memory cgroup, with one mutation job and two compiler jobs, because the sandbox cannot open a nested user scope.
- The orchestrator owns the full post-wave suite, pre-push checks, and integration. Non-Linux behavior remains unverified.

<worktree_metadata>
{"agent_id":"10-04","worktree_path":"/var/home/denniyahh/Github/eidetic/.claude/worktrees/agent-p10-04-1c87d15","branch":"worktree-agent-p10-04-1c87d15","expected_base":"9c3ee4c73ec43e339b7f092063d650dc1ef87621","head":"fcdaaf1c19f09c7a2d032c79d63df261c2626be5"}
</worktree_metadata>

## Integrated verification

Linux locked build passed at 1b65b7e with code from fcdaaf1. Summary [ 449.389s] 1148 tests run: 1148 passed (2 slow), 2 skipped
