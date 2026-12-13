---
phase: 05-taxonomy-and-component-identity
plan: "03"
subsystem: taxonomy
tags: [rust, serde, nextest, taxonomy, relationships]
requires: []
provides:
  - Batch-local dependency and capability validation
  - Deterministic synthetic Fedora and macOS reports
  - Explicit acceptance-check and provider gaps
affects: [profiles, target-resolution]
actuals:
  tokens: 10508
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 8e01fbfac01d75316e33a79b4922a180f0deb18b
plan_head_after: 3f8cae7c06d4a4ef1b6555d63c6eab74430fd1bb
tech-stack:
  added: []
  patterns: [batch-local validation, ordered relationships, buffered reports]
key-files:
  created: [src/taxonomy/relationships.rs]
  modified: [src/taxonomy/mod.rs, src/taxonomy/fixtures.rs, src/taxonomy/identity.rs, src/taxonomy/classification.rs, tests/e2e_lifecycle.rs]
key-decisions: []
requirements-completed: [TAX-03, TAX-01, TAX-02]
coverage:
  - id: D1
    description: Checked installation dependencies and capability declarations render with explicit provider gaps.
    requirement: TAX-03
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_taxonomy_relationships_show_gaps"
        status: pass
      - kind: unit
        ref: "src/taxonomy/relationships.rs#every_edge_requires_each_installation_in_the_same_batch"
        status: pass
      - kind: unit
        ref: "src/taxonomy/relationships.rs#requires_and_provides_each_need_a_unique_declared_capability"
        status: pass
    human_judgment: false
  - id: D2
    description: Both synthetic platforms agree across formats and leave the isolated filesystem unchanged.
    requirement: TAX-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_taxonomy_cross_platform_is_read_only"
        status: pass
      - kind: unit
        ref: "src/taxonomy/relationships.rs#whole_demo_is_stable_when_all_inputs_are_reordered"
        status: pass
    human_judgment: false
  - id: D3
    description: Fedora upgrades and parallel scopes retain stable identity alongside a distinct macOS installation.
    requirement: TAX-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_taxonomy_upgrade_keeps_key"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_taxonomy_parallel_installs"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_taxonomy_cross_platform_is_read_only"
        status: pass
    human_judgment: false
duration: 19min
completed: 2026-12-13
status: complete
---

# Phase 05 Plan 03 Summary

`ude taxonomy demo` renders 24 synthetic Fedora and macOS observations, 10 relationship edges, and explicit gaps in both text and JSON.

## Accomplishments

- Resolve installation references within each batch after indexing its observations. Require unique capability declarations and reject missing or unresolved endpoints with stable diagnostic codes and empty stdout.
- Show named and missing acceptance checks, capabilities with no providers, and unverified alternatives. The macOS fixture offers two alternatives for document previews. The report executes no acceptance checks.
- Compare every CLI observation and relationship line against JSON. A test invokes the real binary twice per format under separate isolated roots, checks bytes and filesystem inventories, and varies an inert environment marker. Unit controls reverse input order and isolate invalid and repaired references.

## Task Commits

1. **Task 1: Fedora relationship tracer** — `7732484` (test), `a8c8bb8` (feat)
2. **Task 2: Cross-platform fixture** — `2e6e215` (test), `3f8cae7` (feat)

## TDD Gate Compliance

| Task | RED | GREEN | Evidence |
|---|---|---|---|
| Fedora relationship tracer | `7732484` | `a8c8bb8` | The single planned test failed on the missing Fedora relationship report. Nextest exited 100 and GSD accepted fresh JUnit as `RED_EVIDENCE_OK`. The GREEN and post-commit tracer reruns each passed 4/4. |
| Cross-platform fixture | `2e6e215` | `3f8cae7` | The single planned test ran the existing CLI successfully, then failed on zero of four macOS rows. Nextest exited 100 and GSD accepted fresh JUnit as `RED_EVIDENCE_OK`. The taxonomy GREEN run passed 22/22. |

Both GREEN commits descend from their signed RED commits. The GSD phase TDD review passed all three plans. Evidence is retained under ignored `.gsd/tdd-evidence/05-03/`.

## Wave verification

- At `3f8cae7`, Linux host nextest exited 0 in 380.457 seconds with 811 passes and one pre-existing ignored generator. The command ran workspace and all targets with the lockfile, `--no-tests=fail`, `--no-fail-fast`, and one permitted retry. Every test passed on the first attempt. All 811 unique JUnit case IDs matched the nonignored nextest inventory.
- Both `cargo run --locked -- taxonomy demo` formats exited 0. The output contains 20 Fedora and four macOS observations, four capability rows, and four provider rows. The Fedora upgrade and parallel installation tests remained green.
- Formatting, strict Clippy, cargo-machete, pinned cargo-deny, and pinned Gitleaks exited 0. The dependency check repeated the existing duplicate `syn` and yanked `serde` family warnings. Manifest, lockfile, scanner pins, and CI workflow bytes match the Wave 3 baseline.
- Nightly `cargo llvm-cov nextest --workspace` with branch instrumentation and the 22-case taxonomy filter exited 0. LLVM file summaries, including inline unit tests, measured 241/246 lines and 28/32 branches in `relationships.rs`, and 370/375 lines and 14/16 branches in `identity.rs`.
- Mutation coverage was unverified at wave close. Automatic approval review denied the Mac source transfer before launch. The local follow-up resolved the open verification ledger entry.

## Mutation follow-up

The operator answered DevFlow question `18f0d499d997642a` and authorized the documented local-heavy override on Fedora, limited to `src/taxonomy/identity.rs` and `src/taxonomy/relationships.rs`. The Mac was under maintenance. No source was transferred.

- At `d5720590c93ef4ee56ef7c6236027d04d1fa00da`, the unmutated taxonomy selection passed. Cargo-mutants evaluated all 39 mutations across the two files against the focused taxonomy suite. It caught 24, found 14 unviable, and reported one survivor, with exit 2 and no timeouts.
- The survivor replaced the empty-report guard's `&&` with `||`. Test-only commit `fde15f784fe5c1673dd9586ce7e6d7bd0622ee7c` adds a declaration-only batch control. The unmutated baseline passed 25 of 25 taxonomy cases. The exact survivor then failed the new assertion and was caught, with exit 0 for the targeted mutation rerun.
- All 25 viable mutants were caught across the two runs. The 14 unviable mutants did not compile. The added test changed only test code. The ignored `.gsd/tdd-evidence/05-review/mutation/` directory contains both logs, selected mutation inventories and code SHAs. Native macOS execution remains unverified.

## Execution notes

- Used the repository planning root because the plan's `--ws=eidetic` example points to the retired workstream directory. Added only the graph's typed fixture key constructor and empty graph fields in the existing identity and classification fixtures.
- The shallow wave review verified summary claims against actual CLI and inventory evidence, scanned all four commits, and checked CI and build inputs. The local shared-branch hygiene check repeated its baseline refusal for already-tracked files, byte for byte. Hosted CI and native macOS execution remain unverified.
- GSD recorded 3/3 plan summaries and set the state to ready for verification. Its progress updater still reports 0% because the state body has no `Progress:` line. The roadmap and summary counts provide the current execution status.
- These synthetic fixtures provide Phase 05 evidence for PRD A1, A6, A8 and A9. Milestone acceptance remains unverified.

## Self-Check: PASSED
