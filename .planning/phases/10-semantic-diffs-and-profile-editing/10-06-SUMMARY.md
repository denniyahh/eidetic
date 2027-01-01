---
phase: 10-semantic-diffs-and-profile-editing
plan: "06"
subsystem: profiles
tags: [profiles, history, semantic-diff, rust, nextest]
requires:
  - phase: 10-semantic-diffs-and-profile-editing
    provides: Plan 10-05 preview-only declaration edits
provides:
  - Exact mapped observation copy and directed dependency review
  - Bounded linked impact previews for profile edits
affects: [10-07, 10-08, phase-10-verification]
tech-stack:
  added: []
  patterns: [shared observation eligibility, checked preview budget]
key-files:
  created: [src/profiles/edit/impact.rs]
  modified: [src/cli/mod.rs, src/profiles/mod.rs, src/profiles/edit.rs, src/profiles/evidence.rs, src/profiles/preview.rs, tests/e2e_lifecycle.rs, tests/phase10_properties.rs]
key-decisions:
  - "[auto] Use the resolved capture ID so an exact ID and its baseline report the same source."
  - "[auto] Share the existing checked preview budget across dependencies and hypothetical impact."
requirements-completed: [DIFF-02, DIFF-01]
coverage:
  - id: D1
    description: An edit copies a unique screened scalar from an exact mapped capture.
    requirement: DIFF-01
    verification:
      - kind: e2e
        ref: tests/e2e_lifecycle.rs#test_profiles_edit_cli_observation
        status: pass
      - kind: integration
        ref: tests/phase10_properties.rs#edit_evidence_uses_the_same_unique_scalar_as_diff
        status: pass
    human_judgment: false
  - id: D2
    description: Directed dependency review displays supplied origins and exposes missing evidence.
    requirement: DIFF-02
    verification:
      - kind: integration
        ref: tests/phase10_properties.rs#edit_evidence_dependency_paths_are_directed_and_require_a_witness
        status: pass
    human_judgment: false
  - id: D3
    description: The read-only edit preview shows direct pins, transitive conflicts, origins and bounded paths.
    requirement: DIFF-02
    verification:
      - kind: e2e
        ref: tests/e2e_lifecycle.rs#test_profiles_edit_cli_linked_impact
        status: pass
      - kind: integration
        ref: tests/phase10_properties.rs#edit_impact_branches_distinguish_omission_and_absence
        status: pass
      - kind: integration
        ref: tests/phase10_properties.rs#edit_impact_charges_deep_paths_before_copying_them
        status: pass
      - kind: integration
        ref: tests/phase10_properties.rs#edit_impact_charges_wide_children_before_allocating_reports
        status: pass
      - kind: integration
        ref: tests/phase10_properties.rs#edit_impact_origin_only_changes_follow_inheritance
        status: pass
    human_judgment: false
actuals:
  tokens: 22136
  tasks: 2
  commits: 4
plan_head_before: e0617518623bc4a001dcc689be30e85c356b5962
plan_head_after: 44cd57ef6e1f99198f4b111e4fc8d09368423625
duration: 27min
completed: 2027-01-01
status: complete
---

# Phase 10 Plan 06 — Mapped observations and linked edit impact

## Accomplishments

- `profiles edit --mapping FILE` copies a screened scalar from an exact capture by ID or baseline. The selection records the checked capture, declaration pin, evidence source and origin. The existing declaration copy and strict-ancestor promotion paths remain available.
- The edit preview walks directed requirements and dependents from the destination revision and key. It records each endpoint's effective state and origin. Each direction without a witness is explicitly unknown. Duplicate, reverse, self and dangling dependency edges are rejected.
- The preview lists actual assignments, direct hypothetical advances and linked paths through unassigned revisions. It distinguishes absence, omission, set values and origin-only changes. Linked conflicts block hypothetical advances along that path while independent branches remain reviewable. Text and JSON use the same checked proposal.

## Decisions and execution notes

- [auto] Reuse the immediate-child calculation and checked arithmetic from `profiles preview`. Use full-state comparisons for the edit path because an explicit omission carries intent.
- [auto] Resolve the hypothetical impact from exact parent pairs and track only the selected key below the immediate children. The proposal edits one key and leaves other local operations and all real pins intact.
- [auto] Identify observations with the checked store-generated ID. This keeps baseline and ID reports equivalent and avoids screening store-generated identifiers as though they were caller-supplied values.
- [auto] Use one GREEN implementation commit for both RED witnesses because evidence traversal and descendant analysis draw from the same proposal budget.
- Mapping evidence uses the existing Linux reader. Declaration-only edits without mapping take the portable path. Linux behavior was verified locally. The CLI also passed compile checks for macOS and Windows. Runtime behavior on those platforms remains unverified.

## TDD evidence

- `observation-verdict.json` and `observation.xml` record exit 100 and `RED_EVIDENCE_OK` for the missing help capability.
- `impact-verdict.json` and `impact.xml` record exit 100 and `RED_EVIDENCE_OK` for missing linked-impact output after a successful JSON promotion.
- The observation fixture was corrected after the first GREEN attempt reached capture setup. It now uses the isolated Rustup helper and an absolute declaration path. The multi-version control adds one Homebrew version, and the stale-map, missing-map, field-slot, duplicate-edge and ambiguity controls reject with empty stdout.
- The impact fixture removes one conflicting operation to prove inherited advancement. Generated cases check direct, transitive and independent assignments, invalid ancestry, origin-only differences, and exact wide and deep budget boundaries. The CLI also refuses an oversized path expansion before rendering.

## Verification and remaining checks

- Linux nextest, format, targeted Clippy, scoped mutants and coverage results are recorded below. The orchestrator owns the full post-wave suite and pre-push gates. This is the completion record for plan 10-06; phase-wide sign-off remains with the orchestrator.
- T-10-11 is covered by selector, scope, scalar and dependency controls. T-10-12 is covered by budget, ancestry and blocked-path controls. T-10-SC used locked dependencies with no manifest or lockfile changes.

## Self-Check: PASSED

The linked branch is `worktree-agent-p10-06-4096d2b`. The four commits descend from the requested base, all four signatures verify, and the tracked tree is clean. The evidence directory is ignored. The summary's token actual counts the commit range diff and selected verification logs at four characters per token. It excludes reading time and input, so it has no calibration basis.

GSD classified all three deliverables as covered by passing automated checks.

### Commits

- 0315e76 test(10-06): require mapped observation selection
- aad9354 test(10-06): require linked edit impact
- 2e65bd8 test(10-06): isolate the observed edit fixture
- 44cd57e feat(10-06): review observed edits and linked impact

### Tests and evidence

- `verify-observation.xml` — 1 passed in 8.205 seconds.
- `verify-evidence-properties.xml` — 2 passed in 34.045 seconds.
- `verify-diff.xml` — 1 passed in 8.921 seconds.
- `verify-impact.xml` — 1 passed in 2.107 seconds.
- `verify-impact-properties.xml` — 4 passed in 2.914 seconds.
- `verify-preview-target.xml` — 1 passed in 1.064 seconds.
- `verify-preview-three-way.xml` — 1 passed in 1.012 seconds.

- The seven independently selected nextest runs reported 11 passing tests. A grouped rerun also recorded 11 passing tests in `green-witnesses.log`, including the tracer controls.
- Targeted Clippy with warnings denied and the workspace format check passed. Both non-Linux bin compile checks passed. The cross-target build emitted an unused-variable warning in the untouched `src/sync/state.rs`.
- Four scoped mutants were caught after their four-test baseline passed. The mutants disabled observed review and dependency validation, flattened full-state comparison and broke descendant path length charging. The outcomes contain zero survivors, timeouts and unviable mutants.
- The instrumented run passed eight selected tests. File totals below are from that run.

| File | Lines hit | Branches hit |
|---|---:|---:|
| `src/profiles/edit.rs` | 241/264 | 35/58 |
| `src/profiles/edit/impact.rs` | 182/184 | 19/20 |
| `src/profiles/evidence.rs` | 380/529 | 86/188 |
| `src/profiles/preview.rs` | 125/225 | 4/20 |

The orchestrator's full post-wave gate, pre-push checks and platform runtime checks remain pending.

## Integrated verification

Linux locked build passed at dbd0fb4 with code from 44cd57e. Summary [ 496.891s] 1168 tests run: 1168 passed (2 slow), 2 skipped
