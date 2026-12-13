---
phase: 05-taxonomy-and-component-identity
verified: 2026-12-13T18:45:33Z
status: passed
score: 12/12 must-haves verified
behavior_unverified: 0
overrides_applied: 0
decision_coverage: 4/4
covered_files:
  - .planning/phases/05-taxonomy-and-component-identity/05-01-PLAN.md
  - .planning/phases/05-taxonomy-and-component-identity/05-01-SUMMARY.md
  - .planning/phases/05-taxonomy-and-component-identity/05-02-PLAN.md
  - .planning/phases/05-taxonomy-and-component-identity/05-02-SUMMARY.md
  - .planning/phases/05-taxonomy-and-component-identity/05-03-PLAN.md
  - .planning/phases/05-taxonomy-and-component-identity/05-03-SUMMARY.md
  - .planning/phases/05-taxonomy-and-component-identity/05-CONTEXT.md
  - .planning/phases/05-taxonomy-and-component-identity/05-REVIEW-DISPOSITION.md
  - .planning/phases/05-taxonomy-and-component-identity/05-REVIEW-FIX.md
  - .planning/phases/05-taxonomy-and-component-identity/05-SECURITY.md
  - Cargo.lock
  - Cargo.toml
  - src/cli/mod.rs
  - src/main.rs
  - src/taxonomy/classification.rs
  - src/taxonomy/fixtures.rs
  - src/taxonomy/identity.rs
  - src/taxonomy/mod.rs
  - src/taxonomy/relationships.rs
  - tests/e2e_lifecycle.rs
covered_digest: "v4:sha256:d1cb2acfe80cce35dbca02d5d17705debc0bf3d3f09602333307bbc54d6ad059"
re_verification:
  previous_status: passed
  previous_score: 12/12
  gaps_closed:
    - "Quick 261213-ifp addressed external review findings under denniyahh/eidetic#3."
  gaps_remaining: []
  regressions: []
---

# Phase 05 Verification — Taxonomy and component identity

**Phase goal** Give developers a stable vocabulary for comparing installations across targets.

**Outcome** All three roadmap criteria and nine plan assertions pass on Fedora at signed implementation `2ee1169f87fdff02e67b3dae96efbf104bf6e554`. The verifier checked the current source, test records and executable after Quick 261213-ifp. The original Claude and agy review and Git note apply only to `46914ac8e646e3bcf12bd6f2c4bbe2f0335f8a9b`. DevFlow Validate remains the operator's decision.

## Goal achievement

| Source | Observable truth | Status | Evidence |
|---|---|---|---|
| Roadmap 1 | Classification keeps ownership, portability, sensitivity and utilization independent, with explicit unknowns. | Verified | `classify` carries separate evidence fields. `test_taxonomy_classes_preserve_unknowns` and `each_dimension_changes_only_its_own_evidence` passed. |
| Roadmap 2 | An upgrade retains identity and parallel installs remain distinct across scopes. | Verified | `test_taxonomy_upgrade_keeps_key` and `test_taxonomy_parallel_installs` exercised the real binary. |
| Roadmap 3 | Dependencies and alternative providers preserve uncertainty. Invalid references and ambiguous identities are rejected. | Verified | `test_taxonomy_relationships_show_gaps`, `every_edge_requires_each_installation_in_the_same_batch` and `duplicate_keys_fail_in_either_order_and_a_distinct_slot_repairs_the_batch` passed. |
| 05-01 | The same synthetic classification reaches text and compact JSON through `ude taxonomy demo`. | Verified | Direct invocation produced a stable 24-row report in both formats. Binary tests compare each text field to JSON and assert fixture values. |
| 05-01 | Every class has recognition, normalization and comparison rules. Unknown, known absence and observed zero stay distinct. | Verified | `class_rules_recognize_normalize_and_compare_each_kind`, `test_taxonomy_classes_preserve_unknowns` and `text_distinguishes_observed_labels_from_missing_evidence` cover classification and formatting. |
| 05-01 | Changing utilization keeps importance and removal authority unchanged. The demo exposes no host data. | Verified | The single-dimension test changes utilization alone. The demo dispatch uses embedded batches. The isolated CLI and invalid-evidence checks kept markers and control file contents out of output. |
| 05-02 | The reported upgraded version changes while logical and installation keys stay equal. | Verified | The Fedora before-and-after binary test compares structured keys and observed versions. Unit cases vary version, hash, capture time and utilization independently. |
| 05-02 | Parallel installations separate on target, scope, principal, provider and slot. | Verified | The parallel installation binary test and `changing_each_identity_part_distinguishes_the_installation` check each key field. |
| 05-02 | Missing identity stays unresolved. Ambiguous batches yield a stable diagnostic and withhold the report. | Verified | `missing_identity_evidence_never_enters_the_index` and the duplicate-key test remove or change only the relevant key evidence. The duplicate test reverses inputs and then restores a valid second slot. |
| 05-03 | Both targets show dependencies, capability requirements and provider candidates as unverified. | Verified | The relationship and cross-target binary tests assert expected edge values and provider statuses. The verifier observed four Fedora edges and six macOS edges in the Linux report. |
| 05-03 | A missing endpoint yields a stable error. A capability without a provider yields a visible gap. | Verified | The endpoint unit test removes and restores both endpoints of every edge. Capability declaration and ordering tests cover missing or duplicate declarations and stable diagnostics. The CLI reports `offline-index` as `missing-provider`. The declaration-only regression confirms that a batch with a capability and zero edges still reports the provider gap. |
| 05-03 | Both formats remain equivalent across repeated runs and leave isolated roots untouched. | Verified | `test_taxonomy_cross_platform_is_read_only` compares output bytes, field values and the before-and-after directory tree. The independent CLI check also left its empty root untouched. |

## Implementation and wiring

GSD artifact checks passed all 14 declarations across eight distinct Rust files. The generic GSD key-link check reported 0 of 11 with “Target not referenced in source.” The Rust links below were traced directly through module calls and verified through the compiled CLI. Several plan entries describe a data-flow direction or an indirect call.

| Artifact | Contribution | Wiring |
|---|---|---|
| `src/cli/mod.rs` and `src/main.rs` | CLI registration, format selection and exit status | Clap parses `TaxonomyAction::Demo`. The command arm calls `taxonomy::run_demo` and exits 2 if it returns a diagnostic. |
| `src/taxonomy/mod.rs` and `src/taxonomy/fixtures.rs` | Embedded data and buffered rendering | `run_demo` calls `write_report(fixtures::batches(), ...)`. The three batches supply before, after and current observations. The renderer completes validation before writing to stdout. |
| `src/taxonomy/classification.rs` | Class rules, normalization and independent evidence | `mod.rs` calls `identity::index_batch`, which calls `checked_row` and `classify`. Classified fields and version evidence flow into `ReportRow`. |
| `src/taxonomy/identity.rs` | Stable component and installation keys | `index_batch` builds keys from class, normalized name, target, scope, provider and slot. Version and other mutable fields stay in the report. A repeated complete key fails the batch. |
| `src/taxonomy/relationships.rs` | References, missing checks and candidate status | The renderer calls `relationships::validate` after indexing each batch. The validator resolves endpoints against the batch's installation set and declared capabilities. `Named` checks remain labels. |
| `tests/e2e_lifecycle.rs` | Binary acceptance and compatibility | `taxonomy_command` uses `ude_command(env!("CARGO_BIN_EXE_ude"))` with isolated HOME and XDG paths. Tests invoke the two formats and assert values, filesystem isolation and existing command registration. |

## Post-fix behavioral evidence for #3

The entries below refer to the tested implementation above. The local evidence directory is `.gsd/tdd-evidence/05-issue3/`. Source, tests and Cargo inputs match the tested commit.

- The verifier invoked `target/debug/ude taxonomy demo --format json` and found 24 rows. Coverage is uncollected for fedora-after and observed for fedora-before and macos-current. The latter two retain four and six edges respectively. All four provider entries remain unverified. The saved CLI comparison shows the original rows and graph payloads preserved apart from coverage.
- Four independent single-test runs with `--exact` each passed one case. `test_taxonomy_upgrade_keeps_key` proves upgrade stability. `test_taxonomy_cross_platform_is_read_only` checks the isolated executable, scoped viewer selection, coverage, provider counts, status and reserved-label parity. `version_sources_must_agree` verifies unknown, explicit absence, matching and conflicting evidence, and rejection of reference labels. `declarations_edges_and_invalid_diagnostics_are_order_independent` verifies declaration precedence under reordering.
- The focused suite also checks observed empty graphs, dangling endpoints after valid declarations, contradictory principals, unresolved unknown principals and noncanonical sensitivity. The red JUnit file has seven failures in 29 cases. The repaired suite passed 29/29 and the locked workspace rerun passed 818/818 active cases, with one ignored parity generator. The first workspace attempt encountered quota and local socket restrictions and exited 124. The rerun used disk-backed fixtures with host socket access.
- Strict workspace Clippy, formatting, cargo-machete, Gitleaks and the pinned supply-chain check passed. Cargo-deny needed host cache access and warned about duplicate syn and yanked serde family versions. LLVM coverage including inline tests measured 1,510/1,538 lines and 71/80 branches in the five taxonomy modules.
- The first mutation baseline ran out of temporary space. The authorized local Fedora retry with `AGENTS_LOCAL_HEAVY=1` selected the taxonomy diff against 46914ac. The run caught all 15 viable mutants. Fourteen were unviable, none survived and none timed out. See `retry/mutants.out/outcomes.json` and `retry/full.xml`.
- The shared-branch artifact check failed at both 46914ac and the fix. It flags tracked agent and planning files including new Quick records. The worktree is local and unsuitable for direct publication. This check concerns publication and does not change the three taxonomy outcomes.

## Historical behavioral evidence before #3

- The verifier independently ran ten named nextest cases at `d572059`. Each selected one test, exited 0 and passed its assertion. Cases included class evidence, dimension isolation, upgrades, parallel installs, duplicate rejection, dangling endpoints, provider gaps, cross-target isolation, inadmissible data and literal missing-state labels. On refresh at `fde15f7`, the verifier selected only `declared_capability_without_edges_reports_missing_provider` and it passed.
- A separate invocation of `target/debug/ude taxonomy demo` rendered 20 Fedora rows and four macOS rows under isolated roots. Default and explicit text outputs matched. Repeated JSON output was byte-identical. Exit status was 0, stderr was empty, and all five version-comparison rows had matching installation-version evidence.
- The final locked Fedora workspace nextest run at `fde15f7` exited 0. All 814 passing JUnit case IDs matched the nonignored nextest inventory. The pre-existing ignored parity generator is outside the taxonomy requirements.
- The branch-instrumented run at `d572059` exited 0 and passed 24 taxonomy cases. Its LLVM summaries include inline unit tests and measured 1,403/1,432 lines and 64/76 branches across the five taxonomy modules. `identity.rs` measured 371/376 lines and 14/16 branches. `relationships.rs` measured 270/275 lines and 28/32 branches. Production code matches `d572059` and these counts predate the new test.
- Strict Clippy and formatting passed at `fde15f7`. Cargo-machete and the pinned dependency check passed at `3f8cae7`. Both commits use the same Cargo manifest, lockfile and scanner pins. The dependency check reported the existing duplicate and yanked-version warnings.
- GSD's TDD check passed all three plans with zero violations. Both review regressions failed their intended assertions at `1d55f56` and passed at `d572059`. The independently re-reviewed fixes close CR-01 and WR-01.

The retained local run evidence is under `.gsd/tdd-evidence/05-review/`. No separate shell probe is declared.

### Historical mutation control before #3

DevFlow question `18f0d499d997642a` asked where to run the two planned mutation checks. The operator, `denniyahh`, authorized the documented `AGENTS_LOCAL_HEAVY=1` override on Fedora, limited to `src/taxonomy/identity.rs` and `src/taxonomy/relationships.rs`. The Mac was under maintenance. The tests ran locally.

At `d572059`, cargo-mutants evaluated 39 mutations across the two files and exited 2. It caught 24, found 14 unviable, and reported one survivor with zero timeouts. The survivor replaced the empty-report guard's `&&` with `||`. At `fde15f7`, the focused unmutated suite passed 25/25 and the targeted rerun caught the same mutant when the declaration-only case failed its expected-report assertion. The targeted command exited 0. Across the two runs, all 25 viable mutants were caught. The evidence is under `.gsd/tdd-evidence/05-review/mutation/`. Verification ledger entry 1 is resolved.

## Requirements and decisions

| Requirement | Plan sources | Status | Evidence |
|---|---|---|---|
| TAX-01 | 05-01, 05-03 | Satisfied | Class rules, isolated dimension changes and text/JSON evidence-state assertions. |
| TAX-02 | 05-02, 05-03 | Satisfied | Stable keys on upgrade and distinct keys on one-at-a-time changes to identity fields. |
| TAX-03 | 05-02, 05-03 | Satisfied | Batch-local endpoint validation and explicit provider gaps and uncertainty. |

All three Phase 05 requirements appear in the plans and traceability table. GSD's decision-coverage check reported 4 of 4. All trackable CONTEXT.md decisions are honored by shipped artifacts. D-01 maps to independent evidence, D-02 to key structure, D-03 to relationship validation, and D-04 to the isolated synthetic demo.

## Security and test quality

The reviewed path accepts a format choice, loads fixed synthetic inputs and writes a buffered report to stdout. It contains no host probe, file write, provider execution or external connection. Invalid identifiers and references return fixed diagnostic codes. Restoring the changed test input removes the corresponding failure. The four Phase 05 threats are closed within the synthetic-demo boundary.

The requirement tests are active. They use fixed expected values for key fields, state distinctions and relationships. The full text-to-JSON comparison checks presentation parity, alongside independent expected values and failing-direction controls. The Phase 05 Rust paths contain no unresolved debt markers or stub implementations.

## Verification scope

No manual step is necessary for the automated Phase 05 truths. Current mutation evidence covers the generated diff inventory only. The earlier two-file run is historical. Native macOS execution, hosted CI and full milestone acceptance remain unverified. The Linux run provides fixture evidence for PRD A1, A6, A8 and A9.

`05-VALIDATION.md` is omitted from the covered-input fingerprint so DevFlow can rewrite its validation artifact after this report.
