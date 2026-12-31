---
phase: 09-snapshots-and-history
plan: "05"
subsystem: scan-history
tags: [rust, providers, scope-evidence, coverage]
requires:
  - phase: 09-snapshots-and-history
    provides: Checked private scope proofs and last-complete references from plan 09-04
provides:
  - Private location proofs for Homebrew, Flatpak, mise and rustup
  - Fixed-provider proofs for rpm-ostree, Python, Node and the user service manager
  - Bounded retries and isolation of unproven, ambiguous or changed provider populations
affects: [09-06, 09-07, 09-08]
actuals:
  tokens: 39000
  tasks: 2
  commits: 4
commits: 4
plan_head_before: e026cbd287e1c42723c884b3fa5cf36a6ae4f8f0
plan_head_after: 729fa49d5ed6fb60ba269caacd41ab3392f29970
key-files:
  modified:
    - src/scan/history/scope.rs
    - src/scan/history/mod.rs
    - src/scan/history/codec.rs
    - src/scan/history/tests.rs
    - src/scan/coverage.rs
    - src/scan/host.rs
    - src/scan/packages.rs
    - src/scan/services.rs
    - src/scan/tools.rs
    - src/scan/tests/packages.rs
    - src/scan/tests/tools.rs
key-decisions:
  - "[auto] Preserve the existing per-directory entry limits across both attempts. Charge repeat visits to the same allowance so a replacement cannot increase work."
  - "[auto] Allow a provider command a repeat only when its original invocation allowance remains. A used Flatpak, runtime or manager command leaves no second invocation."
  - "[auto] Prove executable selection from the checked parent and an unambiguous candidate set. A PATH over 128 entries still collects the first eligible provider, with no comparable proof."
requirements-completed: [HIST-02]
coverage:
  - id: configurable-population
    description: "Provider relocation changes private evidence even if the new installation yields equal public items. Ambiguous Flatpak installs and missing arbitrary overrides carry no proof."
    requirement: HIST-02
    verification:
      - kind: unit
        ref: "src/scan/tests/tools.rs#scope_equal_empty_manager_roots_have_distinct_proofs"
        status: pass
      - kind: unit
        ref: "src/scan/tests/packages.rs#scope_flatpak_binds_the_effective_installation_and_configuration"
        status: pass
      - kind: unit
        ref: "src/scan/tests/packages.rs#scope_flatpak_proves_default_absence_but_does_not_guess_an_override"
        status: pass
    human_judgment: false
  - id: provider-retry
    description: "A witnessed replacement yields partial coverage. An optional retry shares the original deadline and work allowance."
    requirement: HIST-02
    verification:
      - kind: unit
        ref: "src/scan/tests/tools.rs#scope_homebrew_retries_once_with_only_the_remaining_entry_allowance"
        status: pass
      - kind: unit
        ref: "src/scan/tests/packages.rs#scope_flatpak_reports_a_replacement_without_repeating_its_command"
        status: pass
      - kind: integration
        ref: "src/scan/history/tests.rs#provider_scope_runtime_replaced_during_collection_preserves_last_complete"
        status: pass
    human_judgment: false
  - id: fixed-provider-scope
    description: "Stable fixed provider observations round-trip privately, retain their lineages across unrelated selections, and reject proofs for a different role."
    requirement: HIST-02
    verification:
      - kind: integration
        ref: "src/scan/history/tests.rs#provider_scope_fixed_sources_keep_their_proof_across_selections"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests.rs#provider_scope_runtime_relocation_and_ambiguous_choices"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests.rs#provider_scope_user_units_require_the_runtime_and_local_population"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests.rs#provider_scope_checked_proofs_accept_only_their_fixed_role"
        status: pass
    human_judgment: false
duration: 105min
completed: 2026-12-30
status: complete
---

# Phase 09 Plan 05 Summary

Eidetic now records checked provider populations privately. Relocated, unmatched, or ambiguous sources leave each earlier complete observation available. Stable empty installations and user service populations can retain their own complete references.

## Task commits

| Task | RED | GREEN |
| --- | --- | --- |
| Configurable installations | `2599ecc` | `dd91746` |
| Fixed system and user providers | `42372dd` | `729fa49` |

All four commits have verified local SSH signatures. Duration includes the host queue waits. The approximate token count uses the plan's file/diff/output character scale.

## Verification

Both required RED runs had one failing test, a genuine JUnit result, and a GSD `RED_EVIDENCE_OK` verdict.

- Run `05eef68a-2d1e-4d19-b8f9-e2c9ca94a2c4` failed because an empty Homebrew prefix lacked private population evidence. The preserved pre-implementation executable also reproduced all six selected Homebrew and Flatpak control failures.
- Run `12c5e0fe-3886-463c-aa60-b9a285ac7335` failed because the four fixed providers returned zero proofs in a successful synthetic scan.
- Three isolated controls separately removed the shared entry ledger, allowed a second Flatpak command, and admitted Node proof into Python scope. Each test failed on the targeted assertion. All sources were restored before the final runs.

All planned selectors passed on the final restored source with `cargo nextest run --locked --bin eidetic --no-tests=fail -E <filter>`.

| Filter | Passed |
| --- | ---: |
| `test(scan::tools::tests::scope_)` | 5 |
| `test(scan::packages::tests::scope_)` | 3 |
| `test(scope_evidence_)` | 6 |
| `test(history::tests::provider_scope_)` | 5 |
| `test(history::tests::last_complete_)` | 4 |

- The combined tools, packages, services and specification binary filters passed 94 cases with one test thread. The Phase 08 property target passed 7 cases. The history and ordinary scan CLI integration filters passed 17 cases.
- Formatting, all-target Linux compilation, workspace Clippy with warnings denied, Machete, and offline Cargo deny passed. Deny reported existing duplicate Syn and yanked Serde warnings.
- The installed macOS and Windows cross targets passed offline all-target compile checks. Their warnings point to untouched process and sync code. Runtime checks were Linux-only, and hosted CI remains unverified.

## Deviations and advisory review

- Shared coverage, retained-body validation and host work tracking were extended alongside the declared provider source files. The validation paths reject source evidence for unobserved, unstable or ambiguous scopes.
- The original scratch nextest profile was rejected before execution. Rerunning with the repository's default JUnit reporter produced the intentional Task 1 RED result.
- The current specification still matches the unchanged public scan shape and last-complete listing. Staged Gitleaks scans found zero leaks. Provider identities stay in private proof data, and test captures use disposable synthetic sources.
- Cargo and CI configuration are unchanged. The generated role and alias invariants run under the existing required `scan::` binary filter.
- The summaries and phase tracking remain in the workspace planning lane. The code branch contains the four signed task commits.

## Self-Check: PASSED

The modified code and fixture files exist, all four commits are ancestors of `feature/phase-09`, and the coverage block records observed checks.
