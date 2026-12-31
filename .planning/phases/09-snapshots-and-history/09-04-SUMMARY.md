---
phase: 09-snapshots-and-history
plan: "04"
subsystem: scan-history
tags: [rust, scope-evidence, coverage, snapshots]
requires:
  - phase: 09-snapshots-and-history
    provides: Checked snapshot reads and atomic catalog publication from plans 09-02 and 09-03
provides:
  - Private home and project population evidence with a bounded instability retry
  - Atomic last-complete references for proven compatible scopes
affects: [09-05, 09-06, 09-07, 09-08]
actuals:
  tokens: 65868
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 06c69bb92b2fdfeff20980956636b24a27e1fad9
plan_head_after: e026cbd287e1c42723c884b3fa5cf36a6ae4f8f0
key-files:
  created:
    - src/scan/history/scope.rs
    - src/scan/history/tests/last_complete_cases.rs
  modified:
    - src/scan/coverage.rs
    - src/scan/mod.rs
    - src/scan/projects.rs
    - src/scan/presence.rs
    - src/scan/history/codec.rs
    - src/scan/history/store.rs
    - src/scan/history/report.rs
    - docs/SPECIFICATION.md
key-decisions:
  - "[auto] Stream the capped project walk and sort the retained results. This allows each entry to count before further traversal and fits the documented unspecified subset at the entry limit."
  - "[auto] Use unproven comparison evidence above 128 effective project roots. This bounds persisted topology while retaining bounded scan observations."
  - "[auto] Derive reference membership from complete-scope catalog metadata. A reader can validate membership without opening all retained bodies."
requirements-completed: [HIST-01, HIST-02]
coverage:
  - id: population-proof
    description: "Home and project observations give private evidence for the effective population, including empty nested roots."
    requirement: HIST-02
    verification:
      - kind: unit
        ref: "src/scan/tests/projects.rs#scope_evidence_tracks_empty_nested_roots_and_hides_paths"
        status: pass
      - kind: unit
        ref: "src/scan/tests/presence.rs#scope_evidence_verified_home_can_report_absence"
        status: pass
    human_judgment: false
  - id: instability
    description: "Witnessed project root changes leave partial coverage and use at most one retry within the original limits."
    requirement: HIST-02
    verification:
      - kind: unit
        ref: "src/scan/tests/projects.rs#scope_evidence_root_change_retries_once_and_shares_the_visit_limit"
        status: pass
      - kind: unit
        ref: "src/scan/tests/projects.rs#scope_evidence_retry_uses_the_remaining_work"
        status: pass
      - kind: unit
        ref: "src/scan/tests/projects.rs#scope_evidence_walk_detects_a_substituted_root"
        status: pass
    human_judgment: false
  - id: last-complete
    description: "A proven complete scope advances its own reference, including an empty scope, and each reference matches the committed catalog generation."
    requirement: HIST-01
    verification:
      - kind: integration
        ref: "src/scan/history/tests.rs#last_complete_tracks_empty_proven_scope"
        status: pass
      - kind: integration
        ref: "src/scan/history/tests/last_complete_cases.rs#lineage_uses_final_coverage_source_and_stable_target"
        status: pass
      - kind: integration
        ref: "src/scan/history/tests/last_complete_cases.rs#reader_rejects_bad_membership_and_checks_selected_body_evidence"
        status: pass
      - kind: integration
        ref: "src/scan/history/tests.rs#publication_interrupted_writer_preserves_the_prior_view"
        status: pass
    human_judgment: false
duration: 110min
completed: 2026-12-30
status: complete
---

# Phase 09 Plan 04 Summary

Eidetic now retains each proven complete scope independently. A later incomplete observation, different project population, or profile-pin edit can be distinguished without exposing private directory evidence in history output.

## Task commits

| Task | RED | GREEN |
| --- | --- | --- |
| Private home and project evidence | `f86dc43` | `887b277` |
| Atomic last-complete history references | `1c946b6` | `e026cbd` |

All four commits have verified local SSH signatures. The measured commit count starts at `06c69bb`. The token count is approximate and includes changed files, selected read files and captured verification output. The duration includes host queue waits.

## Verification

All required selectors passed on the final restored source using `cargo nextest run --locked --bin eidetic --no-tests=fail -E <filter>`.

| Filter | Passed |
| --- | ---: |
| `test(scope_evidence_)` | 6 |
| `test(scan::projects::tests::)` | 20 |
| `test(scan::tests::presence::)` | 10 |
| `test(history::tests::last_complete_)` | 4 |
| `test(history::tests::publication_)` | 10 |

`cargo nextest run --locked --test phase08_properties --no-tests=fail` passed seven tests on the final source. The initial Task 2 implementation also passed six stored-codec tests and eight selected history and ordinary-scan CLI tests before the final directory-walk guard and strengthened fixtures.

- GSD accepted both RED reports as `RED_EVIDENCE_OK`. The first reproduced a false complete observation on an expired registry budget. The second reproduced a missing reference after a verified complete empty capture.
- Seven isolated controls failed at their intended assertions. They removed the source-change check, shared entry budget, final completeness rule, source lineage key, target lineage key, catalog membership check, or root substitution witness. The restored selectors passed.
- Formatting, workspace Clippy, all-target checks, Machete and offline deny passed. Deny reported the existing duplicate Syn and yanked Serde warnings.
- Offline all-target compile checks for `x86_64-apple-darwin` and `x86_64-pc-windows-msvc` passed with warnings in untouched process and sync code. Hosted checks and non-Linux runtime behavior remain unverified.

## Deviations and advisory review

- Documentation now describes the safe last-complete listing. The walk uses the locked iterator directly and retains deterministic sorting of emitted results. [WalkDir 2.5.0 iterator documentation](https://docs.rs/walkdir/2.5.0/walkdir/struct.IntoIter.html)
- The final path set includes the existing scan fixture modules, the shared history module, and a new nested test module for the selector and property coverage. The path-loaded Phase 08 property target compiles the same scope types.
- Gitleaks reported zero findings for the staged Task 2 diff and the commit hooks passed for all commits. The tests use disposable stores. The staged diff leaves Cargo and CI configuration untouched, and the new generated cases run under the existing required `scan::` binary filter.
- The GSD progress caption had previously drifted from the roadmap count. Phase progress remains owned by the orchestrator.

## Self-Check: PASSED

The planned source and test files exist, all four signed commits are on `feature/phase-09`, and the coverage block records the observed runtime results.
