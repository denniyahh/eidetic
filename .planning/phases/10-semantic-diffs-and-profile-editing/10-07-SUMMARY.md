---
phase: 10-semantic-diffs-and-profile-editing
plan: "07"
subsystem: profiles
tags: [rust, cli, tdd, profile-editing]
requires:
  - phase: "10-06"
    provides: "Observed scalar selection, mapped dependencies, and linked impact"
provides:
  - "Read-only preview tokens that bind the screened review"
  - "Explicit exclusive successor publication with pre-installation revalidation"
affects: ["10-08", "DIFF-02"]
actuals:
  tokens: 22378
  tasks: 3
  commits: 6
commits: 6
plan_head_before: 44cd57ef6e1f99198f4b111e4fc8d09368423625
plan_head_after: 7846322f624e47839b2a2f60df6e67240d027560
tech-stack:
  added: []
  patterns: [versioned review binding, same-directory private staging, exclusive publication]
key-files:
  created: [src/profiles/save.rs]
  modified: [src/cli/mod.rs, src/profiles/mod.rs, src/profiles/edit.rs, src/profiles/evidence.rs, tests/e2e_lifecycle.rs, tests/phase10_properties.rs]
key-decisions:
  - "[auto] Bind resolved capture identity so an exact capture and its baseline alias retain the same token. A change in resolution requires a new review."
  - "[auto] Screen caller-supplied capture IDs unless they equal the ID returned by the checked history reader. A validated store ID is opaque and may resemble a secret."
  - "[auto] Report the recheck boundary as after staging and before installation so the report describes the equality check without implying a lock on external inputs."
requirements-completed: [DIFF-02]
coverage:
  - id: D1
    description: "Read-only preview binds the complete screened proposal and mapping from one read per evaluation."
    requirement: DIFF-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_profiles_edit_cli_review_token"
        status: pass
      - kind: unit
        ref: "src/profiles/mod.rs#edit_confirm_binds_complete_mapping"
        status: pass
      - kind: integration
        ref: "tests/phase10_properties.rs#edit_preserve_review_binding_and_repeated_edits"
        status: pass
    human_judgment: false
  - id: D2
    description: "The staged candidate is rechecked, synced, and exclusively installed. A collision preserves the winner."
    requirement: DIFF-02
    verification:
      - kind: unit
        ref: "src/profiles/save.rs#edit_publication_boundaries"
        status: pass
      - kind: unit
        ref: "src/profiles/save.rs#edit_publication_boundaries_discard_only_the_private_stage"
        status: pass
      - kind: integration
        ref: "tests/phase10_properties.rs#edit_publish_fresh_or_occupied"
        status: pass
    human_judgment: false
  - id: D3
    description: "Paired CLI confirmation saves reopenable copy, promote, revert, and omit successors with preserved revisions and capture pins."
    requirement: DIFF-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_profiles_edit_cli_save_reopen"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_profiles_edit_cli_stale"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_profiles_edit_cli_publication"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_diff_cli_historical_intent"
        status: pass
    human_judgment: false
duration: 33min
completed: 2027-01-01
status: complete
---

# Phase 10 Plan 07 Summary

`profiles edit` issues a token in read-only previews. A matching `--confirm TOKEN` with `--save NEW_FILE` installs one fresh declaration that the existing resolver and diff commands can read.

## Accomplishments

- Bound the checked candidate, preserved declaration, reviewed origins and conflicts, resolved capture, dependency evidence, and complete mapping. Rendering format and output filename do not enter the token.
- Staged owner-only bytes beside the output on Unix, synced them, and reloaded the inputs before exclusive installation. Directory-sync, stdout-write, and stdout-flush failures after installation have distinct diagnostics.
- Reopened all four edit operations and retained earlier revisions, ordered target histories, assignments, independent copies, and captures. The CLI test replayed a historical pin after a real edit save and a later capture.

## Task Commits

| Task | RED | GREEN | Expected RED observed |
|---|---|---|---|
| 1 | `c424d66` | `7166ebf` | A successful safe copy preview omitted its review token. |
| 2 | `87c6b20` | `15eb3db` | Confirmation succeeded and the destination read failed with `NotFound`. |
| 3 | `5cfda72` | `7846322` | Successful CLI help omitted the paired publication flags. |

## Self-Check

- Worktree branch `worktree-agent-p10-07-2eb9ecf`. Measured 6 commits from `44cd57ef6e1f99198f4b111e4fc8d09368423625` through `7846322f624e47839b2a2f60df6e67240d027560`. SSH signatures and the exact `Co-Authored-By: Codex GPT-6.2 Sol <noreply@openai.com>` trailer were verified. The clean tracked diff is restricted to the seven declared files.
- All three `task-*.verdict` files report `RED_EVIDENCE_OK`. Each fresh JUnit run selected exactly one test, exited 100, and reached the intended assertion. The RED records, JUnit, and console logs are retained in this directory.
- Task 1 green evidence records five passing selections covering the token, property, copy, observation, and complete mapping. The separate exact-size case accepted a 1 MiB candidate and refused one byte more.
- Task 2 green evidence records five passing binary selections and one publication property. It exercises a stale reload after staging, short writes, interruption before installation, an occupied path, preservation of a competing file, and failure after installation. The overwrite control changed an isolated winner and the real publisher preserved its contender. The complete-mapping control changed only an unrelated field and restored the original token by restoring that field.
- The final stable nextest selection passed 26 tests across three binaries in 50.311 seconds. That includes all nine profile-edit CLI tests, the historical replay, and the publication and preservation selections. Six shared-source cases also ran under the property-test target. See `final-targeted.console`.
- The same 26 selections passed with nightly branch instrumentation in 47.893 seconds. The coverage report measured 314/327 lines and 28/40 branch outcomes in `src/profiles/save.rs`, 316/382 and 49/60 in `edit.rs`, 375/611 and 78/192 in `evidence.rs`, and 213/295 and 7/16 in `profiles/mod.rs`. These are per-file figures from the targeted run and include instrumented test code. CLI wiring was exercised by subprocess tests. See `coverage.json`.
- Strict targeted Clippy, changed-file rustfmt, and `git diff --check` passed. The memory-capped mutation run caught all 11 selected changes to token validation, staged-byte revalidation, collision handling, and candidate writes. See `mutations.console`.
- T-10-13 is covered by full mapping, selected and unrelated input mutations, recheck, and marker controls. T-10-14 is covered by the installation barriers, two-process race, link refusal, and post-installation error checks. T-10-SC is covered by unchanged locked dependencies and locked runs.
- Remaining checks are the orchestrator's full post-wave and pre-push gates. Publication and durability were exercised on Linux. macOS and Windows behavior and physical power-loss recovery remain unverified.
- The token estimate uses the measured diff and retained verification output divided by four. It excludes source read volume and has no `basis: touched` label.

## Integrated verification

Linux locked build passed at f79275d with code from 7846322. Summary [ 697.710s] 1188 tests run: 1188 passed (3 slow), 2 skipped
