---
phase: 08-system-discovery
plan: "04"
subsystem: discovery
tags: [rust, canonical-records, identifiers, privacy, known-answer, nextest]
requires:
  - phase: 08-system-discovery
    provides: The live record facade, checked identifiers and contract version 2 from plan 08-01
provides:
  - Character and length rules for package, reference, unit, version and path text
  - Package, unit and manifest states with explicit unknown and withheld facts
  - Counted withholding and order-independent duplicate handling per scope
  - Contract version 2 bytes pinned by a six-record known answer
  - Fixed report text for every item state
affects: [08-05, 08-06, 08-07, 08-08, 08-09, snapshots]
actuals:
  tokens: 11263
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 04951d3d17954f7cfb02ac6517576d3ec7b1bc97
plan_head_after: d5dd8438d9c96b48fbc32692bc13054f28455bc3
tech-stack:
  added: []
  patterns: [state generic over raw and checked identifiers, duplicates resolved before projection]
key-files:
  created:
    - src/records/tests/live.rs
  modified:
    - src/records/live.rs
    - src/records/mod.rs
key-decisions:
  - "[auto] Leave out an item whose manifest name is unsafe and count it as a withheld identity, because that state has no other fact to keep."
  - "[auto] Store an empty version list as unknown, because it names no version and the encoding is costly to change later."
patterns-established:
  - "Collectors build LiveState<RawId>. Only live_capture turns it into LiveState<SafeId>, which is the default parameter."
  - "RawId::provider text is always screened. RawId::label is only for text compiled into the program."
requirements-completed: [SCAN-02]
coverage:
  - id: D1
    description: "Real identifiers are accepted. Unsafe or secret-shaped names and values are left out, counted and lower complete coverage to partial."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/records/tests/live.rs#live_accepts_provider_identifiers"
        status: pass
      - kind: unit
        ref: "src/records/tests/live.rs#live_rejects_unsafe_identifiers"
        status: pass
      - kind: unit
        ref: "src/records/tests/live.rs#live_withholds_secret_shaped_names"
        status: pass
      - kind: unit
        ref: "src/records/tests/live.rs#live_withholds_unsafe_values"
        status: pass
    human_judgment: false
  - id: D2
    description: "Equal duplicates merge. A conflicting duplicate costs one state in one scope, whatever the input order."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/records/tests/live.rs#live_merges_equal_duplicates"
        status: pass
      - kind: unit
        ref: "src/records/tests/live.rs#live_conflicting_duplicate_costs_one_scope"
        status: pass
    human_judgment: false
  - id: D3
    description: "Contract version 2 bytes and digest equal the known answer, and version 1 tests pass on unchanged source."
    verification:
      - kind: unit
        ref: "src/records/tests/live.rs#live_version_two_bytes_are_pinned"
        status: pass
      - kind: unit
        ref: "cargo nextest run --locked --bin ude --no-tests=fail -E 'test(records::fixtures::)'"
        status: pass
    human_judgment: false
  - id: D4
    description: "Upgrades keep identity, parallel installs stay distinct, and incomplete coverage never confirms a removal."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/records/tests/live.rs#live_upgrade_keeps_identity"
        status: pass
      - kind: unit
        ref: "src/records/tests/live.rs#live_parallel_installs_stay_distinct"
        status: pass
      - kind: unit
        ref: "src/records/tests/live.rs#live_incomplete_coverage_is_uncertain"
        status: pass
    human_judgment: false
  - id: D5
    description: "Every item state has fixed safe text that names unknown and withheld facts."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/records/tests/live.rs#live_state_descriptions_are_safe_text"
        status: pass
    human_judgment: false
duration: 23min
completed: 2026-12-24
status: complete
---

# Phase 08 Plan 04: Live Record Vocabulary Summary

**Live records now hold package, unit and manifest states behind per-kind identifier rules, with counted withholding, deterministic duplicates and pinned contract version 2 bytes.**

## Performance

- **Duration:** 23min
- **Started:** 2026-12-24T20:26:19Z
- **Completed:** 2026-12-24T20:49:00Z
- **Tasks:** 2
- **Files:** 3 code and test files

## Accomplishments

- Names such as `example-tool@1.2` and `dev-disk-by\x2dlabel.path` pass. Control characters, non-ASCII text and secret-shaped names do not.
- An unsafe version, origin, unit state or preset becomes `withheld` and is counted. The item stays. One unsafe version withholds the whole list.
- A repeated identity no longer fails the report. Equal states merge. For conflicting ones, the state whose encoding sorts first is kept and the rest are counted.
- The version 2 bytes equal the plan's known answer, with digest `361544289f7e323074f0a34a2592e68773d57c84b00745525fc09e4da5e58937`.
- `describe` covers every state, so the text report shows new states without a change in `src/scan/`.

## Task Commits

| Task | RED | GREEN |
|---|---|---|
| 1. Accept real identifiers and withhold unsafe ones | `62282f4` | `faf08d3` |
| 2. Pin the version 2 encoding | `1ca234b` | `d5dd843` |

No GREEN commit changes a test.

## TDD Evidence

The classifier returned `RED_EVIDENCE_OK` for both records. They are in the ignored `.gsd/tdd-evidence/08-04/` directory, so this table is the durable record.

| Task | Target and failing assertion | Semantic assessment |
|---|---|---|
| 1 | `live_accepts_provider_identifiers`: `a versioned formula name is accepted` | Every provider rule still allowed only the taxonomy characters. All 6 tests failed on their own assertions. |
| 2 | `live_version_two_bytes_are_pinned`: `version 2 canonical bytes` | Records and order were right. Known fields encoded as `Known`, and versions kept input order with a repeat. `live_state_descriptions_are_safe_text` also failed. |

The other five Task 2 tests passed at RED, because the shared projection and Task 1 already had that behavior. They are regression tests. The version control below fails two of them. The other three have no control named by the plan.

## Controls

Each control was one temporary source change. The named test failed with exit 100, and the source was restored before the next one.

| Change | Named test | Failing assertion |
|---|---|---|
| Skip the screen | `live_withholds_secret_shaped_names` | `a secret-shaped name is withheld`, left held the marker |
| Keep the first duplicate in input order | `live_conflicting_duplicate_costs_one_scope` | `input order does not choose the kept state`, left kept 2.0.0 |
| Reverse the `rpm-ostree` and `flatpak` discriminants | `live_version_two_bytes_are_pinned` | `version 2 canonical bytes`, left started with the flatpak record |
| Put the version in the key | `live_upgrade_keeps_identity` | `a changed version modifies the same item`, left 1 added and 1 removed |

## Verification

All results are for commit `d5dd843`, the final code commit.

| Check | Result |
|---|---|
| `cargo fmt --check` | Exit 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Exit 0 |
| `cargo nextest run --locked --no-tests=fail --no-fail-fast` | 873 passed, 1 skipped. No loopback test failed. The skipped test is the existing ignored gitleaks corpus writer. |
| `records::live_tests::` and `records::fixtures::` | 13 and 11 passed |
| `phase07_prop_` properties | 5 passed |
| Phase 07 test, report and property sources against `origin/develop` | No difference |
| `cargo machete` and `cargo deny check` | No finding |
| `cargo mutants` on `src/records/live.rs`, `records::` and `scan::` unit tests only | 90 mutants: 64 caught, 26 unviable, 0 missed |

The mutation run belongs on the Mac, but `mac-run` could not resolve its host name. It ran here with the guard's documented `AGENTS_LOCAL_HEAVY=1` fallback.

## Decisions Made

- An item with an unsafe manifest name is left out and counted as a withheld identity. The plan names only versions, origins, unit states and presets as fields that can be withheld.
- An empty version list is stored as `unknown`.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] A second lint allowance on `Requested`**
- **Found during:** Task 1
- **Issue:** Clippy's `enum_variant_names` rejects the variant `NotRequested`, which the interface block names.
- **Fix:** `Requested` has `#[allow(clippy::enum_variant_names)]` with a reason. The `dead_code` allowances are exactly the ones the plan lists.
- **Files modified:** src/records/live.rs
- **Committed in:** `faf08d3`

**2. [Rule 3 - Blocking] `LiveState` has a default type parameter**
- **Found during:** Task 1
- **Issue:** `src/scan/report.rs` names `LiveState` without a parameter, and this plan must not edit it.
- **Fix:** The declaration is `LiveState<T = SafeId>`. Collectors still build `LiveState<RawId>`.
- **Files modified:** src/records/live.rs
- **Committed in:** `62282f4`

**Total deviations:** 2 auto-fixed. **Impact:** Plan 08-08 should keep the clippy allowance when it removes the `dead_code` ones.

`project_scan` keeps its signature. Its sanitizer closure moved to `screened_capture`, so the tests compare captures through the same screen.

The executor notes in 08-VALIDATION.md have no entry for this plan.

## Known Stubs

None. The open ledger entry about `withheld_values` and `duplicate_identities` is closed by `faf08d3`. `live_withholds_unsafe_values` and `live_conflicting_duplicate_costs_one_scope` are the evidence.

No collector builds a package, unit or manifest state yet. Plans 08-05 to 08-07 add them.

## Issues Encountered

- The rule that a scan never claims a user request the provider did not state is still unverified. This plan only stores what a collector passes in. The collector tests must check each provider's evidence.
- Real unsafe values were tested through `project_scan`. No test yet takes them through the printed report, because plan 08-02 owns `src/scan/`.
- Line coverage was not measured. The identifier, privacy and order properties are assigned to plan 08-09.

## User Setup Required

None.

## Next Phase Readiness

- Plan 08-03 is next. It completes the dependencies of plan 08-05.
- Collectors must use `RawId::provider` for all text from the host. `RawId::label` skips the screen.
- SCAN-02 stays pending until every plan that shares it is done.
- No GSD output was corrected by hand.

## Self-Check: PASSED

The created file and the four task commits exist, and every acceptance criterion was run.
