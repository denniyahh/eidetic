---
phase: 05-taxonomy-and-component-identity
plan: "02"
subsystem: taxonomy
tags: [rust, serde, nextest, identity, taxonomy]
requires: []
provides:
  - Stable component IDs and checked installation keys
  - Independent Fedora upgrade batches, parallel installs, and unresolved observations
  - Deterministic batch and installation collision diagnostics
affects: ["05-03"]
actuals:
  tokens: 8577
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 82b83630e18e90d70da35abaddde36dc3b6336e4
plan_head_after: 1a2deeb83924063cb0b2c371c801314a631d47
tech-stack:
  added: []
  patterns: [typed component and installation keys, batch-local uniqueness]
key-files:
  created: [src/taxonomy/identity.rs]
  modified: [src/taxonomy/mod.rs, src/taxonomy/fixtures.rs, src/taxonomy/classification.rs, tests/e2e_lifecycle.rs]
key-decisions: []
requirements-completed: [TAX-02, TAX-03]
coverage:
  - id: D1
    description: The Fedora upgrade changes version while retaining its structured installation key in both formats.
    requirement: TAX-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_taxonomy_upgrade_keeps_key"
        status: pass
      - kind: unit
        ref: "src/taxonomy/identity.rs#changing_and_restoring_each_mutable_field_preserves_identity"
        status: pass
      - kind: unit
        ref: "src/taxonomy/identity.rs#logical_component_is_independent_of_target"
        status: pass
    human_judgment: false
  - id: D2
    description: Parallel slots and scopes coexist, and incomplete key evidence remains visible on unresolved rows.
    requirement: TAX-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_taxonomy_parallel_installs"
        status: pass
      - kind: unit
        ref: "src/taxonomy/identity.rs#changing_each_identity_part_distinguishes_the_installation"
        status: pass
      - kind: unit
        ref: "src/taxonomy/identity.rs#missing_identity_evidence_never_enters_the_index"
        status: pass
    human_judgment: false
  - id: D3
    description: Duplicate complete keys stop rendering in either input order. Repairing the slot preserves both installations.
    requirement: TAX-03
    verification:
      - kind: unit
        ref: "src/taxonomy/identity.rs#duplicate_keys_fail_in_either_order_and_a_distinct_slot_repairs_the_batch"
        status: pass
      - kind: unit
        ref: "src/taxonomy/identity.rs#invalid_key_parts_are_redacted_and_issue_order_is_stable"
        status: pass
    human_judgment: false
duration: 20min
completed: 2026-12-13
status: complete
---

# Phase 05 Plan 02 Summary

The demo shows one Fedora application upgrade with a stable installation key, three coexisting installations in the before batch, and an observation whose slot is unknown.

## Accomplishments

- Split the target-independent component ID from the ordered installation key. The key binds a checked target, scoped principal, provider, and persistent slot. Version, content hash, capture time, and utilization remain observation evidence.
- Added a shared structured scope for classification and identity. Text and JSON retain known scope evidence on unresolved rows, including the distinction between a missing slot and a slot known to be absent.
- Validate each batch independently. A key can recur in another batch, while an identical or conflicting repeat inside one batch produces a safe diagnostic and withholds the report. Ordering the diagnostic codes makes the result stable when inputs are reversed.

## Task Commits

1. **Task 1: Fedora upgrade tracer** — `b2fe71f` (test), `c6e1ff3` (feat)
2. **Task 2: Parallel installs and collisions** — `5350d7d` (test), `1a2deeb` (feat)

## TDD Gate Compliance

| Task | RED | GREEN | Evidence |
|---|---|---|---|
| Fedora upgrade tracer | `b2fe71f` | `c6e1ff3` | Nextest exited 100 on the sole planned CLI test, which reached the missing Fedora before-batch assertion. GSD accepted its JUnit report as `RED_EVIDENCE_OK`. The GREEN run and post-commit tracer rerun each passed 3/3. |
| Parallel installs and collisions | `5350d7d` | `1a2deeb` | Nextest exited 100 on the sole planned CLI test, which found one of four required before-batch observations. GSD accepted its JUnit report as `RED_EVIDENCE_OK`. The GREEN selection passed 7/7, including permuted duplicates, restoration, and diagnostic redaction. |

Both GREEN commits descend from their task's signed RED commit. The behavior tests cover each stable and mutable field with single-field changes and restorations. GSD's review checkpoint passed for 05-02. Evidence is retained under ignored `.gsd/tdd-evidence/05-02/`.

## Wave verification

- Linux host nextest passed all 803 nonignored workspace and target cases at `1a2deeb`, exit 0 in 477.545 seconds. The command used `--no-fail-fast` and one permitted retry. Every case passed on its first attempt. The JUnit cases matched the structured test inventory and the pre-existing ignored parity-corpus generator was skipped.
- The full taxonomy filter passed 14/14, including the upgrade and parallel-install CLI tests. The `ude` binary taxonomy filter passed 10/10, including the identity and classification matrices.
- Both real demo formats exited 0 with empty stderr and made zero entries in the isolated working directory. JSON contained 20 observations across the before and after batches. Tests checked both formats for the expected key parts and version evidence.
- Formatting, strict Clippy, cargo-machete, pinned cargo-deny, and pinned Gitleaks passed. The lockfile, manifest, scanner pins, and CI definitions match the pre-wave baseline. Cargo-deny repeated existing duplicate `syn` and yanked `serde` family warnings.

## Execution notes

- The plans' `--ws=eidetic` examples refer to the retired workstream directory. Used the repository planning root, where GSD resolved Phase 05 and its evidence.
- [Rule 2] Updated the classification scope type and its redaction test to keep one authoritative scope value as the shared renderer gained batches. The classification matrix retained its CLI field values.
- The shallow review compared summary claims to the CLI and recorded tests, scanned the four Wave 2 commits for leaked data, and checked build and CI inputs. The local shared-branch hygiene script produced byte-identical refusals for tracked planning artifacts at the pre-wave and current code tips. GSD advanced to plan 3 with the roadmap and state counting 2/3 summaries. The older `percent: 0` and `Status: Ready to execute` displays persisted. GSD reported that its updater found no body `Progress:` line. Hosted CI and native macOS execution remain unverified for this wave.

## Next plan

Plan 05-03 can use the checked installation keys from `identity::index_batch` to validate relationship endpoints. This plan covers the ambiguity portion of TAX-03. Dependencies and provider alternatives are part of the next plan.

## Self-Check: PASSED
