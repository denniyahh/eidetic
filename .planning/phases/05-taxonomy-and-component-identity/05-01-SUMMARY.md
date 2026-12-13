---
phase: 05-taxonomy-and-component-identity
plan: "01"
subsystem: taxonomy
tags: [rust, clap, serde, nextest, taxonomy]
requires: []
provides:
  - Read-only taxonomy demo in the existing ude binary
  - Classification rules, independent evidence and sanitized diagnostics
affects: ["05-02", "05-03"]
actuals:
  tokens: 8378
  tasks: 2
  commits: 5
commits: 5
plan_head_before: 0dff2ad466fc549cfd86812e80b6f695504c3a6d
plan_head_after: b6b587699bbad637408eb0165ec57ba854850d87
tech-stack:
  added: []
  patterns: [typed evidence states, buffered report]
key-files:
  created: [src/taxonomy/mod.rs, src/taxonomy/fixtures.rs, src/taxonomy/classification.rs]
  modified: [src/main.rs, src/cli/mod.rs, tests/e2e_lifecycle.rs]
key-decisions: []
requirements-completed: [TAX-01]
coverage:
  - id: D1
    description: The UDE binary presents the same synthetic Fedora observation in text and compact JSON from an isolated directory.
    requirement: TAX-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_taxonomy_demo_reports_fedora"
        status: pass
    human_judgment: false
  - id: D2
    description: The classification matrix preserves all classes, absent and unknown evidence, and safe diagnostics.
    requirement: TAX-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_taxonomy_classes_preserve_unknowns"
        status: pass
      - kind: unit
        ref: "src/taxonomy/classification.rs#invalid_evidence_withholds_the_entire_report_and_marker"
        status: pass
    human_judgment: false
duration: 32min
completed: 2026-12-13
status: complete
---

# Phase 05 Plan 01 Summary

`ude taxonomy demo` renders embedded Fedora observations in text or compact JSON, preserving independent evidence across 15 classes and one unclassified example.

## Accomplishments

- Wired the nested command into the existing binary and kept its default output human-readable.
- Defined recognition, normalization, and comparable fields for each class. The fixture distinguishes unknown utilization, known absence, and observed zero.
- Embedded safe references for sensitive samples and validated the report before writing stdout. Invalid-record controls rejected an inert marker in both formats, and restoring the field produced a report.

## Task Commits

1. **Task 1: Fedora CLI tracer** — `bcb38b3` (test), `f3215cf` (feat)
2. **Task 2: Class matrix** — `22829ff` (test), `df0985b` (feat), `b6b5876` (refactor)

## TDD evidence

| Task | RED | GREEN | Evidence |
|---|---|---|---|
| Fedora CLI tracer | `bcb38b3` | `f3215cf` | `test_taxonomy_demo_reports_fedora` compiled and failed on “ude help must list taxonomy.” Nextest exited 100 with one matching JUnit failure. GSD returned `RED_EVIDENCE_OK`. The GREEN and tracer rerun both exited 0 with 1/1 passed. |
| Class matrix | `22829ff` | `df0985b` | `test_taxonomy_classes_preserve_unknowns` reached “demo must cover all taxonomy classes.” Nextest exited 100 with one matching JUnit failure. GSD returned `RED_EVIDENCE_OK`. The class matrix and unit controls passed 5/5, exit 0. |

`b6b5876` names a function-pointer type used by the dimension test. The post-refactor taxonomy selection passed 6/6, exit 0. Both GREEN commits descend from their task's RED commit. Fresh reports, console output, and GSD evidence records are retained in ignored `.gsd/tdd-evidence/05-01/`.

## Wave verification

- Both `cargo run --locked -- taxonomy demo` and its `--format json` variant exited 0. The command outputs agreed on all 16 ordered row identifiers. Integration tests verified field values, empty stderr on success, rejection of an unsupported format, and empty isolated directories after execution.
- All 795 nonignored tests at `b6b5876` passed across two host runs. The full `cargo nextest run --workspace --all-targets --locked --no-tests=fail` invocation exited 100 after 720 passes when `test_push_timeout_hanging_hook` exceeded its elapsed-time assertion. A serial run of the 75 failed or unrun cases exited 0 with 75 passes, including that test. The two JUnit reports were reconciled against the same commit's nextest inventory with no duplicate or missing passing cases. Nextest left the existing ignored parity-corpus generator out of both runs.
- The sandboxed full run failed when its loopback HTTP fixture could not bind. The same test passed during host execution. An earlier host attempt reached 623 passes before its 420-second parent timeout. The final runs had longer bounds and separate temporary roots.
- Formatting, strict workspace Clippy, cargo-machete, and pinned `mise run supply-chain` exited 0. Cargo-deny reported duplicate `syn` versions and yanked versions of `serde`, `serde_core`, and `serde_derive` already in the lockfile.

## Execution notes

The plan's `--ws=eidetic` command resolves a retired directory and reports `phase_found: false` after `0dff2ad` promoted Eidetic to the repository planning root. GSD commands used the verified root scope.

The GSD state writer advanced the plan counter to 2 and recorded one completion. The older display fields still show `percent: 0` and `Status: Ready to execute`. The progress command warned that it found no body `Progress:` line. The roadmap records 1/3 plans executed.

The shallow wave review compared documentation claims with CLI and test results, checked staged secret scans, and checked CI and build inputs. Source samples are synthetic and the staged scans passed. Cargo manifests, the lockfile, and CI workflow files match the plan baseline. The local shared-branch hygiene check rejected the already-tracked planning tree and `GEMINI.md` with byte-identical diagnostics on the pre-wave baseline and the Wave 1 code tip. Hosted CI and native macOS results remain unverified for this wave.

## Next plan

Plan 05-02 can use the classification fixtures and the shared report path to add installation identity. Resource use, live collection, and platform acceptance belong to later checks.

## Self-Check: PASSED
