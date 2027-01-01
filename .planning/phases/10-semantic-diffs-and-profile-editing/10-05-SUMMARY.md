---
phase: 10-semantic-diffs-and-profile-editing
plan: "05"
subsystem: profiles
requirements-completed: [DIFF-02]
coverage:
  - id: D1
    description: "Preview copying one screened declared value to a fresh revision while preserving the ordered declaration."
    requirement: DIFF-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_profiles_edit_cli_copy"
        status: pass
      - kind: unit
        ref: "src/profiles/edit.rs#edit_candidate_copy_replaces_in_place_and_preserves_vectors"
        status: pass
      - kind: unit
        ref: "src/profiles/edit.rs#edit_candidate_rejects_output_over_input_limit"
        status: pass
      - kind: unit
        ref: "src/profiles/edit.rs#edit_candidate_parser_accepts_exact_byte_limit"
        status: pass
    human_judgment: false
  - id: D2
    description: "Preview reversions and value-free tombstones with distinct effective states and origins."
    requirement: DIFF-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_profiles_edit_cli_revert_omit"
        status: pass
      - kind: integration
        ref: "tests/phase10_properties.rs#edit_local_round_trip_preserves_vectors"
        status: pass
      - kind: integration
        ref: "tests/phase10_properties.rs#edit_local_single_edge_cycle_is_rejected"
        status: pass
    human_judgment: false
  - id: D3
    description: "Preview promotion to a strict ancestor identified by its exact pin."
    requirement: DIFF-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_profiles_edit_cli_promote"
        status: pass
      - kind: integration
        ref: "tests/phase10_properties.rs#edit_ancestry_promotion_follows_exact_pin_path"
        status: pass
    human_judgment: false
completed: 2027-01-01
status: complete
---

# Eidetic plan 10-05 summary

## Accomplishments

- Added read-only text and versioned JSON previews for copying an exact resolved setting. The builder screens the full declaration, appends one successor, then reparses and resolves the bounded candidate bytes.
- Added revert and omit. Reverting a local set or tombstone exposes inheritance or absence. Omitting a setting writes a value-free tombstone in the candidate.
- Added promotion to a strict exact ancestor. Generated cases compare the full candidate with an independent expected declaration, including old revisions, assignments and ordered target history.

## Self-Check

| Task | Signed RED | Signed GREEN | Actual RED evidence |
| --- | --- | --- | --- |
| Copy | `e25a2e2` | `7205f4d` | `test_profiles_edit_cli_copy` successfully ran profiles help and failed because it lacked `edit`. Nextest exited 100 after one failure in 0.014 s. |
| Revert and omit | `ecc3c7a` | `bf7a289` | `test_profiles_edit_cli_revert_omit` successfully ran edit help and failed because it lacked `revert` and `omit`. Nextest exited 100 after one failure in 0.011 s. |
| Promotion | `22c6c53` | `7087e72` | `test_profiles_edit_cli_promote` successfully ran edit help and failed because it lacked `promote`. Nextest exited 100 after one failure in 0.006 s. |

- All three fresh JUnit reports passed semantic review and GSD returned `RED_EVIDENCE_OK` for each. The unedited reports and `task1.verdict` through `task3.verdict` are under `.gsd/tdd-evidence/10-05/`.
- The task selections passed on Linux. Copy, strict named-object compatibility, and two candidate tests passed after Task 1. The revert and omit CLI test plus two generated properties passed after Task 2. The promotion CLI test and its generated exact-ancestry property passed after Task 3.
- The final locked Linux selection passed 13 tests in 12.037 s, including all three edit CLI tests, three generated properties, three candidate tests, and four resolver, target, parser and diff compatibility tests. The same 13 passed in 10.980 s under nightly line and branch instrumentation at `7087e7223b02cea6136eb63249d2b24ee4d309e8`. See `targeted.junit.xml`, `coverage.junit.xml` and `coverage.json`.
- `cargo fmt --all -- --check` and locked Clippy for the binary and two targeted test targets passed with warnings denied. Git verified all six SSH signatures and the exact `GPT-6.2 Sol <noreply@openai.com>` trailer. The clean base-to-head diff is limited to the six declared files. Cargo manifests and lockfile match the base.

| File | Lines covered | Branches covered |
| --- | ---: | ---: |
| `src/profiles/edit.rs` | 270/273 | 31/40 |
| `src/profiles/input.rs` | 129/144 | 22/24 |
| `src/profiles/mod.rs` | 81/172 | 2/8 |
| `src/cli/mod.rs` | 0/6 | 0/0 |

LLVM reported zero covered lines in `src/cli/mod.rs`. Help, successful invocation and duplicate-argument rejection exercised the generated Clap parser through the binary.

- The memory-capped mutation baseline passed all nine scoped tests. Seven of eight mutants were caught in four minutes, with zero survivors and zero timeouts. The eighth was unviable because the generated `as u64 <` expression parsed as a generic argument. The executable size-boundary mutant (`>` to `>=`) failed the exact-limit test. See `mutation/mutants.out/outcomes.json`. The first wrapper request was rejected before running Cargo, and the completed run used the installed 8 GiB cap.

- T-10-09 has full-vector comparisons and controls that change one ancestry edge, move the candidate over the byte limit, or introduce a cycle. T-10-10 has selected and unselected synthetic credential-marker controls covering settings, keys, labels and ordered history. CLI checks compare recursive fixture inventories, including a retained history fixture. T-10-SC has locked runs and matching dependency files.

## Decisions and remaining checks

- [auto] Use the existing diff sanitizer and resolver for declared-value selection. Diff's observed scalar adapter is tied to retained evidence and is outside this plan's declared-revision path.
- [auto] Keep checked bytes internal. The property target compiles the same builder so it can compare the full candidate without adding a CLI path that exposes those bytes.
- [auto] Represent local absence as null and effective absence as a distinct state so the preview also distinguishes inherited and locally omitted values.
- The orchestrator owns the full post-wave suite, pre-push gates and integration. Non-Linux behavior remains unverified. This summary covers plan 10-05's contribution to DIFF-02.

<worktree_metadata>
{"agent_id":"10-05","worktree_path":"/var/home/denniyahh/Github/eidetic/.claude/worktrees/agent-p10-05-00f56be","branch":"worktree-agent-p10-05-00f56be","expected_base":"fcdaaf1c19f09c7a2d032c79d63df261c2626be5","head":"7087e7223b02cea6136eb63249d2b24ee4d309e8"}
</worktree_metadata>

## Integrated verification

Linux locked build passed at d71920a with code from 7087e72 before the workflow-only change e061751. Summary [ 435.797s] 1160 tests run: 1160 passed (2 slow), 2 skipped
