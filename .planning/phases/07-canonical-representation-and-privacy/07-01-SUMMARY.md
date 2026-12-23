---
phase: 07-canonical-representation-and-privacy
plan: "01"
subsystem: records
tags: [rust, canonical-records, privacy, synthetic-fixtures, nextest]
requires:
  - phase: 05-taxonomy-and-component-identity
    provides: Checked stable installation identity and evidence conventions
provides:
  - Private fixture adapter that compares checked captures, screens local retention, and renders one selected export preview
  - Versioned canonical bytes and digest, with stable keys and coverage-aware change counts
affects: [07-02, 07-03, discovery, snapshots]
actuals:
  tokens: 8701
  tasks: 2
  commits: 4
commits: 4
plan_head_before: aac6bbbcfd65fa40e839245cefa39f1945d06d70
plan_head_after: adb35177b1db0b4fd22ac90083f0c7c70751dc7f
tech-stack:
  added: []
  patterns: [checked projection, versioned digest preimage, typed coverage, fixture sink]
key-files:
  created:
    - src/records/mod.rs
    - src/records/model.rs
    - src/records/report.rs
    - src/records/fixtures.rs
    - src/records/tests/tracer.rs
    - src/records/tests/comparison.rs
  modified: [src/main.rs]
key-decisions:
  - "[auto] Include substantive fixture assertions from src/records/tests/ to satisfy the GSD RED commit path gate and preserve the checked binary test names."
patterns-established:
  - "Check both version axes before projecting input. Encode only approved typed rows and preserve declared step order."
  - "Pass safe selected preview data to text and JSON renderers and keep screened artifact payloads in a local sink."
requirements-completed: [DATA-01, DATA-02]
coverage:
  - id: 07-01-canonical
    description: Equivalent fixture captures produce the same bytes and digest, with shape, revision, order, and scope changes reported under the version contract.
    requirement: DATA-01
    verification:
      - kind: unit
        ref: "records::fixtures::phase07_canonical_permutation, phase07_significant_change, phase07_incompatible_contract"
        status: pass
    human_judgment: false
  - id: 07-01-tracer
    description: The binary harness passes accepted synthetic content through the sanitizer and sink and generates both report formats from one selected preview.
    requirement: DATA-02
    verification:
      - kind: unit
        ref: "records::fixtures::phase07_fixture_round_trip"
        status: pass
    human_judgment: false
duration: 16min
completed: 2026-12-23
status: complete
---

# Phase 07 Plan 01 Summary

The private Eidetic fixture adapter runs a pair of synthetic captures through version checks, canonical comparison, the existing sanitizer, an in-memory retention sink, and independently selected text and JSON export.

## Performance

- Started at 2026-12-23T19:22:46Z.
- Completed at 2026-12-23T19:38:40Z.
- Completed both tasks in four signed commits across seven files.

## Accomplishments

- A retained synthetic artifact held its exact fixture bytes and independently checked digest. Removing selection alone left the sink empty and preserved the comparison. Restoring selection restored the artifact. Parsed JSON, text, and the preview agreed on coverage and verified change counts.
- Version 1 bytes and digest were pinned to a compact JSON record with stable typed keys. Enumeration and capture evidence were excluded from the comparison. A revision or ordered step change modified the same key. Known absent revisions encoded as JSON null.
- Both version pairs and their incompatible axes are returned before projection or sink writes. Per-scope coverage and unknown revisions prevent unsupported removal or addition claims. Parallel provider, scope, and slot keys remain distinct, and duplicate approved keys are rejected even when one carries an unknown revision.

## Task Commits

| Task | RED | GREEN |
|---|---|---|
| 1. Connect the fixture adapter, retention, and export | `3e5385b` | `c4b2cdc` |
| 2. Enforce canonical ordering, compatibility, and coverage | `19764a5` | `adb3517` |

## TDD Gate Compliance

| Task | Classifier result and semantic assessment | Focused GREEN |
|---|---|---|
| 1 | `RED_EVIDENCE_OK`. Nextest exit 100 with one test run and one failure. `phase07_fixture_round_trip` found zero retained artifacts at the assertion requiring one screened artifact. | Exit 0, 1 passed. A second run after the task commit passed the tracer gate. |
| 2 | `RED_EVIDENCE_OK`. Nextest exit 100 with three tests run, one passed, and two failed. `phase07_canonical_permutation` failed the exact-byte equality assertion when the two fixed rows were swapped. `phase07_significant_change` independently failed on duplicate rejection. | Exit 0, 3 passed. |

Evidence files `01-red.json` and `02-red.json` contain the original report content and actual exit codes under the ignored `.gsd/tdd-evidence/07-01/` directory.

## Isolated Controls

Each control ran its exact named nextest case with one environment selector set in disposable test-only source. The case failed at the named assertion with exit 100. Unsetting the selector made that same case pass with exit 0. The disposable code was removed and the source matched the GREEN commit before the wave runs.

| Changed input or condition | Assertion that rejected it |
|---|---|
| Ignore artifact selection | Unselected artifact leaves sink empty |
| Preserve input enumeration | Fixture order leaves canonical bytes unchanged |
| Admit capture timestamp | Capture time leaves canonical bytes unchanged |
| Admit usage count | Usage leaves canonical bytes unchanged |
| Admit typed collector diagnostics | Diagnostics leave canonical bytes unchanged |
| Sort the declared step sequence | Declared step order is significant |
| Normalize away provider | Parallel providers retain distinct keys |
| Normalize away scope | Parallel scopes retain distinct keys |
| Normalize away slot | Parallel slots retain distinct keys |
| Accept duplicate approved keys | Duplicate approved key is rejected |
| Assume coverage is complete | Incomplete scope prevents verified removal |
| Ignore keyed unknown revisions | Keyed unknown prevents verified removal |
| Elide the representation version check | Representation axis is checked |
| Elide the normalization version check | Normalization axis is checked |

## Wave Verification

The source for all wave checks was `adb35177b1db0b4fd22ac90083f0c7c70751dc7f`.

- `cargo fmt --check` and explicit rustfmt checks for the included fixture cases passed.
- The locked Nextest phase selection passed 4 tests, and the Profile and taxonomy regression selection passed 37 tests.
- Host Linux `cargo nextest run --locked --no-tests=fail` exited 0 with 830 passed and one existing skip in 242.281 seconds.
- `cargo machete` passed. Host `cargo deny --locked --offline check` passed using the cached advisory data and reported warnings for the existing locked Serde packages. `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.

## Deviations and Advisory Self-Check

- GSD's RED commit path gate accepts nested test directories. The fixture module includes its test cases from `src/records/tests/`, preserving the plan's exact test selectors. The plan's file list names the module that includes them.
- The initial commit attempt hit the sandbox's read-only UV cache and denied SSH agent access. A worktree-local UV cache and the existing host signing agent let the standard commit hooks run. All four signatures and staged Gitleaks checks passed.
- The local test artifacts and summary report cover synthetic fixture behavior only. Cargo dependencies, build configuration, and hosted CI definitions matched the phase baseline. Hosted and live collector claims remain unverified.
- Phase 7 proceeds to the planned retention admission and export privacy work in 07-02. DATA-01 and DATA-02 are shared plan requirements and await the phase-level gate.

## Self-Check: PASSED

## Advisory wave self-check

The summary names the committed files and matches the recorded local suite at `adb3517`. The fixture and assertions use synthetic inputs. Gitleaks scanned the four wave commits with no findings. The wave changes no build inputs or CI definitions. No hosted check or live host behavior is claimed. DATA-02 evidence here covers the tracer only. Wave 2 owns the remaining privacy acceptance cases. GSD reported existing structural-map drift at 32 elements, the same count seen before Wave 1. The drift gate is advisory.
