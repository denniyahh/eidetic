---
phase: 10-semantic-diffs-and-profile-editing
plan: "03"
status: complete
requirements-addressed: [DIFF-01]
plan_head_before: a2528284ab36f30fa9a4b6aca19970d23ba52564
plan_head_after: 9c3ee4c73ec43e339b7f092063d650dc1ef87621
commits: 7
---

# Eidetic plan 10-03 summary

Saved diffs resolve the exact captured profile and revision against the supplied declaration. The CLI preserves observed facts and coverage when historical intent is unknown, and labels an explicitly selected alternate revision hypothetical. The versioned mapping reader binds each field, provider relationship, or management assertion to the exact capture, target, revision, and observed identity. The report separates intent explanations from factual deltas. Dependency endpoints and the shared scalar selection API are available to the profiles editor.

## Signed commits

| Task | RED | GREEN |
| --- | --- | --- |
| Historical and hypothetical intent | `f1a9189` | `0e25cfd` |
| Exact compiler field evidence | `978d0c6` | `8f754c4` |
| Provider, management, and dependency evidence | `d422402` | `47d9894` |

The follow-up test commit `9c3ee4c` asserts the ambiguity reason for competing fields. All seven commits have verified SSH signatures and the exact `GPT-6.2 Sol <noreply@openai.com>` coauthor trailer. The original signing attempt could not unlock the key through the inherited socket. Using the existing host SSH agent resolved it with hooks and signing enabled.

## RED evidence

Each RED command ran one named nextest case, exited 100 with one failure, and produced fresh JUnit. The GSD checker returned `RED_EVIDENCE_OK` for each. The named behavior assertion drove each failure.

| Evidence under `.gsd/tdd-evidence/10-03/` | Semantic review | Nextest time |
| --- | --- | --- |
| `01.json`, `01.xml`, `01.verdict` | Help succeeded, then failed the assertion that it advertises `desired`. | 0.015 s |
| `02.json`, `02.xml`, `02.verdict` | Help succeeded, then failed the assertion that it advertises optional `--mapping <FILE>`. | 0.027 s |
| `03.json`, `03.xml`, `03.verdict` | A saved fixture and a valid mapping reached the provider assertion. The existing verdict was `unknown` where explicit correspondence should yield `provisional-substitution`. | 1.779 s |

## Verification

- Locked, offline nextest on the implementation at `47d9894` passed all ten selected tests in 46.506 s. `final-targeted.xml` records the three plan CLI cases, two existing diff regression cases, one `diff_pin_` property, and four `diff_mapping_` cases. The only subsequent change is one test assertion. Its isolated unmutated run passed in 5.922 s at the final tree. See `mutation-control-green.xml`.
- A5 compared saved data before and after reassignment and a later capture. Controls covered missing declarations, malformed and unreadable explicit input, missing revisions, equal revision IDs in different profiles, changed declaration contents, an alternate revision, and local-unassigned history. The CLI confirmed the captured pin and compared the saved store byte inventory.
- A6 resolved the same Rustup compiler version against the VM's local pin and the laptop's inherited requirement. The VM was intentional and the laptop drifted, with zero factual changes. Removing one edge or changing its slot, collector, field, revision, or capture ID withdrew the affected verdict. A linked toolchain and a multi-version package remained unselectable. Both renderers were exercised.
- Relationship controls covered unreferenced and withdrawn alternatives, duplicate and mixed assertions, affirmative and false unmanaged status, known requested flags, dependency direction, missing and dangling endpoints, and order independence. Parser controls covered named-object grammar, duplicate members, required slots, unsafe references, unsupported schema, byte and edge limits, and complete versus partial absence evidence.
- Nightly LLVM line and branch instrumentation on the unchanged production tree passed eight targeted tests in 35.778 s. `coverage.json` records file-level line and branch hits of 325/491 and 42/78 in `diff.rs`, 349/385 and 103/156 in `evidence.rs`, and 99/118 and 13/20 in `input.rs`.
- The first scoped mutation run caught eight of nine mutations against the production commit in about three minutes. The surviving mutation bypassed the unique-field guard and changed the reason from mapping-ambiguous to observation-unavailable while keeping the verdict unknown. The strengthened assertion passed on the unmutated final tree and caught the remaining mutation in 73 s. See `mutations-outcomes.json`, `mutation-recheck-outcomes.json`, and `mutation-recheck-assertion.txt`.
- Formatting, targeted Clippy with warnings denied, Cargo Machete, and offline Cargo Deny passed. Cargo Deny reported duplicate Syn versions and yanked versions of Serde, Serde Core, and Serde Derive from the unchanged lockfile. The dependency manifests match the plan base.

## Decisions and remaining checks

- [auto] Put the saved-selector help change in the first GREEN commit so the historical mode and its help assertion ship together. Grouped declaration and mapping arguments in the CLI adapter to keep the existing dispatch file outside the change.
- [auto] Check supplied capture ID syntax and compare it to the ID from the checked store. The sanitizer rejected legitimate random capture IDs during A6. Supplied capture ID strings are used for equality only, and the report renders the ID from the store.
- [auto] Return an explicit unknown verdict for competing mappings and expose a shared scalar selection API for later editing work. Dependency evidence retains direction and reports unknown when applicable endpoints are broken or contradictory.
- T-10-05 is covered by the fixed-capture replay and explicit hypothetical labeling. T-10-06 is covered by parser rejection and independent witness removal. T-10-SC is covered by locked runs and the unchanged dependency manifests.
- The orchestrator owns the full post-wave suite and pre-push gates. Non-Linux execution is unverified. The implementation checkout is clean, and changes are limited to the six declared source and test files. No pushes or planning workspace changes were made.

<worktree_metadata>
path: /var/home/denniyahh/Github/eidetic/.claude/worktrees/agent-p10-03-646c9a3
branch: worktree-agent-p10-03-646c9a3
expected_base: a2528284ab36f30fa9a4b6aca19970d23ba52564
head: 9c3ee4c73ec43e339b7f092063d650dc1ef87621
</worktree_metadata>

## Integrated verification

Linux locked build passed at cbd631a with code from 9c3ee4c. Summary [ 360.309s] 1143 tests run: 1143 passed (1 slow), 2 skipped
