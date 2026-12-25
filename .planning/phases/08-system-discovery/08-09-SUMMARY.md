---
phase: 08-system-discovery
plan: "09"
subsystem: discovery
tags: [rust, testing, proptest, privacy, determinism, nextest]
requires:
  - phase: 08-system-discovery
    provides: the live projection, report, selection and parsers from plans 08-01 to 08-08
provides:
  - Five property tests over the live projection, report, selection and provider parsers
affects: [08-10]
actuals:
  tokens: 8262
  tasks: 2
  commits: 2
commits: 2
plan_head_before: b79bcb84c331c2c847af104f7f166db8ce1c3b61
plan_head_after: 1f9111e79976d6f8f330180c2d79b2d4cb0f7a38
tech-stack:
  added: []
  patterns: [expected results computed in the test from the written rule, two kinds of rejected text so that each privacy check is tested alone]
key-files:
  created:
    - tests/phase08_properties.rs
  modified: []
key-decisions:
  - "[auto] Reverse the records of the raw capture as well as the collector items, because the live capture sorts its items before the encoding does."
  - "[auto] Let the test screen reject one form of the marker and leave the other rejected texts to the identifier rules, so the loss of either check is found."
  - "[auto] Check Flatpak rows on generated tables of three to seven fields, because edits of single bytes almost never add a field."
patterns-established:
  - "A property compares every text row with its JSON row through check_text_against_json."
requirements-completed: [SCAN-02]
coverage:
  - id: D1
    description: "The same observations in any order give the same bytes, digest, JSON and text, and each JSON item has one text row."
    requirement: SCAN-02
    verification:
      - kind: other
        ref: "tests/phase08_properties.rs#phase08_prop_order"
        status: pass
    human_judgment: false
  - id: D2
    description: "Incomplete coverage never confirms a removal, and restored evidence restores the digest."
    requirement: SCAN-02
    verification:
      - kind: other
        ref: "tests/phase08_properties.rs#phase08_prop_coverage"
        status: pass
    human_judgment: false
  - id: D3
    description: "Rejected text appears in no output, and the withheld counts match in text and JSON."
    requirement: SCAN-02
    verification:
      - kind: other
        ref: "tests/phase08_properties.rs#phase08_prop_privacy"
        status: pass
    human_judgment: false
  - id: D4
    description: "Every known pair gets one decision, and exclusion wins."
    requirement: SCAN-02
    verification:
      - kind: other
        ref: "tests/phase08_properties.rs#phase08_prop_selection"
        status: pass
    human_judgment: false
  - id: D5
    description: "No generated input makes a provider parser panic."
    requirement: SCAN-02
    verification:
      - kind: other
        ref: "tests/phase08_properties.rs#phase08_prop_parsers"
        status: pass
    human_judgment: false
duration: 20min
completed: 2026-12-24
status: complete
---

# Phase 08 Plan 09: Scan Property Tests Summary

**Five property tests check order, coverage, privacy, selection and parser safety of a scan on generated input. All pass at 1,024 cases, and each one failed under its controls.**

## Performance

- **Duration:** 20min, of which 7min was the full suite and its checks
- **Started:** 2026-12-25T01:56:15Z
- **Completed:** 2026-12-25T02:16Z
- **Tasks:** 2
- **Files:** 1 test file

## Accomplishments

- `phase08_prop_order` shuffles items and coverage, and compares each text row with its JSON row. The expected list of items comes from the generated input.
- `phase08_prop_coverage` loses items under each status that is not complete, and in a scope that nothing declared. It also replaces a name with rejected text while the collector says complete. None of these is a removal.
- `phase08_prop_privacy` puts rejected text into names, slots, versions, origins, unit states, presets and manifests. It computes the expected withheld count from the rule: withheld names plus withheld values.
- `phase08_prop_selection` computes each decision in the test. `plan.rs` only parses the selectors and is then compared with the result.
- `phase08_prop_parsers` calls all seven functions of `parse.rs` that take bytes, `local_package_name`, `tap`, and both functions of `units.rs`.
- The properties found no defect, so there is no `fix` commit and no change under `src/`.

## Task Commits

| Task | Commit | Type |
|---|---|---|
| 1. Order, coverage and privacy | `0977b65` | test |
| 2. Selection and parsers | `1f9111e` | test |

## TDD Gate Compliance

There is no failing RED run and no `feat` commit. The plan expected this, because the properties check finished code. The controls are the evidence that each property can fail.

## Controls

Each control was a temporary source change, followed by a run at the default 256 cases and a restore of the source. The first six rows are the controls that the plan names. All six failed the named property with an assertion and not a build error. The first five were run again on commit `1f9111e`. The parser control ran on the content that became that commit.

| Task | Change | Named test | Failing assertion |
|---|---|---|---|
| 1, plan | Remove the sort in `canonicalize` | `phase08_prop_order` | `the encoding sorts its records`, two different digests |
| 1, plan | Leave unclassified items out of the text | `phase08_prop_order` | `one text row for each JSON item`, left `[]`, right one `projects project unclassified` row |
| 1, plan | Treat partial coverage as complete | `phase08_prop_coverage` | `Some(Partial) coverage cannot confirm a removal`, left `removed: 1`, right `uncertain: 1`. Shrunk to one absent path. |
| 1, plan | Skip the `SafeId` screen | `phase08_prop_privacy` | `no rejected text in the canonical bytes`. Shrunk to the name `secretprivatemarker`. |
| 2, plan | Let inclusion win | `phase08_prop_selection` | `exclusion wins over selection`, left `Run`, right `ExcludedByRequest`. Shrunk to one pair that both lists name. |
| 2, plan | Return the full instance name as the template | `phase08_prop_parsers` | `no instance text in the template` |
| 1 | Skip the identifier rules and keep the screen | `phase08_prop_privacy` | `no rejected text in the canonical bytes`. Shrunk to a name with a NUL byte. |
| 1 | Do not lower a scope for a withheld value | `phase08_prop_privacy` | `a scope with withheld text is not complete`, left `complete`, right `partial` |
| 2 | Accept a sixth Flatpak field | `phase08_prop_parsers` | `only rows of five fields are accepted`. Shrunk to six empty fields. |
| 2 | Unwrap the UTF-8 check of Flatpak output | `phase08_prop_parsers` | A panic with `Utf8Error` in `parse.rs` |

- **The sixth field control passed at first.** The property only edited single bytes, which almost never adds a field. A generated table was added to the property, and the control then failed.
- **The sort control depends on an extra step.** `live_capture` already returns its items in key order, so a scan cannot reach `canonicalize` with unsorted records today. The property reverses the records of the raw capture to test that sort.
- Two other properties also failed under the screen and identifier rule controls, and `phase08_prop_privacy` also failed under the unclassified control. They check the same rows.

## Verification

All results are for commit `1f9111e`, the final code commit.

| Check | Result |
|---|---|
| `cargo fmt --check` | Exit 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Exit 0 |
| `cargo nextest run --locked --no-tests=fail --no-fail-fast` | Exit 0. 982 passed, 0 failed, 1 skipped. No test was rerun. |
| `phase08_prop_` tests with `PROPTEST_CASES=1024` | 5 passed in 12 seconds, and the JUnit report lists all five |
| `git diff --exit-code origin/develop -- tests/phase07_properties.rs` | Exit 0 |
| `git diff --exit-code HEAD -- src` after the controls | Exit 0 |
| `cargo machete` and `cargo deny check` | No finding |

The CI command `cargo test --locked --test '*_properties'` ran at 128 cases before the commit, on the same content. It passed all five Phase 07 and all five Phase 08 properties.

`cargo mutants` was not run, because no source file changed.

## Decisions Made

- **Two kinds of rejected text.** The screen in the tests rejects one form of the marker. Control bytes, non-ASCII, empty and over-long text must fail the identifier rules instead. One screen for all of them would hide a broken rule.
- **All text goes through the provider path.** Labels such as `~/.config` are compiled into the program and are not screened. The generated names are provider text, so the screen applies to each.

## Deviations from Plan

None - plan executed as written. The generated Flatpak table, the presets and manifests in the privacy property and the four extra controls go beyond the listed behavior.

## Known Stubs

None.

## Issues Encountered

- The prohibition in the plan stays unverified in general. The coverage property checks generated captures, not a comparison of saved scans, which has no production caller yet.
- The tests use a stand-in for the sanitizer, because the package has no library. The tests in `src/records/tests/live.rs` cover the real one.
- The selection property covers the decision for each pair. The step that turns a decision into a coverage row is in `src/scan/mod.rs`, which these tests do not compile. The unit and command tests of plans 08-02 and 08-08 cover it.
- The tests were not compiled or run on Windows or macOS.

## User Setup Required

None.

## Next Phase Readiness

- Plan 08-10 can rely on the existing property step in CI, which selects this file by its name.
- SCAN-02 stays pending until plan 08-10 is done.
- No GSD output was corrected by hand.

## Self-Check: PASSED

The test file and both commits exist. Every acceptance criterion was checked, every named test and control was run, and the full suite passed.
