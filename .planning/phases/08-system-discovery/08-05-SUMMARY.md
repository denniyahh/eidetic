---
phase: 08-system-discovery
plan: "05"
subsystem: discovery
tags: [rust, rpm-ostree, homebrew, subprocess, filesystem, parsing, nextest]
requires:
  - phase: 08-system-discovery
    provides: run_capped, Budget and the scan engine from plan 08-03, checked live records from plan 08-04
provides:
  - The rpm-ostree collector with requested layers, local packages and base removals
  - The homebrew collector, which reads install receipts and never runs brew
  - host.rs, the bounded way to find and run a tool, read a file and list a directory
  - FakeHost, a synthetic host with fake executables for collector tests
affects: [08-06, 08-07, 08-08, 08-09, 08-10]
actuals:
  tokens: 18882
  tasks: 2
  commits: 5
commits: 5
plan_head_before: be9ffea494021c3b6db50cd75dec33277bf6d3f1
plan_head_after: 9798d7ed284869a4c32da6a80ffe8d4aebd306ad
tech-stack:
  added: []
  patterns: [one SPECS slice per collector file, pure parsers in parse.rs, fake hosts built from ScanEnv::for_tests]
key-files:
  created:
    - src/scan/host.rs
    - src/scan/parse.rs
    - src/scan/packages.rs
    - src/scan/tools.rs
    - src/scan/tests/support.rs
    - src/scan/tests/packages.rs
    - src/scan/tests/tools.rs
  modified:
    - src/scan/mod.rs
    - src/scan/presence.rs
    - src/scan/tests/mod.rs
    - src/scan/tests/presence.rs
    - src/records/live.rs
key-decisions:
  - "[auto] Accept output that a background process held open until the time limit only when the tool itself exited with an accepted status, the output is not truncated and it parses fully."
  - "[auto] Make the rpm-ostree scope partial with version-unavailable when rpm gives neither a version nor a not-installed line for a name, because rpm also exits 1 when its database is broken."
  - "[auto] Report a Homebrew request as unknown when any receipt is missing or silent and no other receipt states a request."
  - "[auto] Resolve the real home path inside each tool lookup and not when the scan starts, because a stalled home must cost only the collectors that use it."
patterns-established:
  - "Collectors run tools only through resolve_tool and run_tool, and read files only through read_regular and list_dir."
  - "A shorter version list looks like a removal, so part of a list is reported as unknown."
requirements-completed: [SCAN-01, SCAN-02]
coverage:
  - id: D1
    description: "Requested layers, local packages and base removals are listed with rpm versions where rpm knows them. An upgrade keeps the identity."
    requirement: SCAN-01
    verification:
      - kind: unit
        ref: "src/scan/tests/packages.rs#rpm_ostree_reports_requested_layers"
        status: pass
      - kind: unit
        ref: "src/scan/tests/packages.rs#rpm_ostree_local_package_upgrade_keeps_identity"
        status: pass
      - kind: unit
        ref: "src/scan/tests/packages.rs#rpm_ostree_unknown_name_keeps_item"
        status: pass
    human_judgment: false
  - id: D2
    description: "A missing, failing, malformed, oversized or hung rpm-ostree gives a typed reason and no items."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/packages.rs#rpm_ostree_failures_are_typed"
        status: pass
      - kind: unit
        ref: "src/scan/tests/packages.rs#rpm_ostree_held_output_needs_success"
        status: pass
      - kind: other
        ref: "ude scan --include rpm-ostree with an empty home and PATH: exit 0, unsupported"
        status: pass
    human_judgment: false
  - id: D3
    description: "Tools run from / with fixed arguments and a cleared environment, and shims are skipped."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/packages.rs#tool_boundary_child_sees_no_host_context"
        status: pass
      - kind: unit
        ref: "src/scan/tests/packages.rs#tool_boundary_skips_shims"
        status: pass
    human_judgment: false
  - id: D4
    description: "Homebrew formulae and casks are listed from receipts, with a request only where a receipt states one, and brew never runs."
    requirement: SCAN-01
    verification:
      - kind: unit
        ref: "src/scan/tests/tools.rs#homebrew_reports_formulae_and_casks"
        status: pass
      - kind: unit
        ref: "src/scan/tests/tools.rs#homebrew_silent_receipt_claims_no_request"
        status: pass
      - kind: unit
        ref: "src/scan/tests/tools.rs#homebrew_never_runs_brew"
        status: pass
    human_judgment: false
  - id: D5
    description: "A denied directory, a bad receipt or a reached limit is never complete, and the other items stay."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/tools.rs#homebrew_denied_directory_is_not_empty"
        status: pass
      - kind: unit
        ref: "src/scan/tests/tools.rs#homebrew_bad_receipt_keeps_the_item"
        status: pass
      - kind: unit
        ref: "src/scan/tests/tools.rs#homebrew_entry_limit_is_partial"
        status: pass
    human_judgment: false
duration: 81min
completed: 2026-12-24
status: complete
---

# Phase 08 Plan 05: Packages and Homebrew Summary

**A scan now lists the layers a user requested from rpm-ostree and their Homebrew tools from install receipts, through one bounded boundary for child processes and file reads.**

## Performance

- **Duration:** 81min, of which 33min was the mutation run
- **Started:** 2026-12-24T21:32:47Z
- **Completed:** 2026-12-24T22:53:15Z
- **Tasks:** 2
- **Files:** 12 code and test files

## Accomplishments

- `rpm-ostree status` gives the requested packages, local packages and base removals. One `rpm -q` call adds versions. Only names that pass the package rule reach rpm, after `--`.
- Homebrew items come from `INSTALL_RECEIPT.json` files. A fake `brew` on PATH and in the prefix was never called.
- `resolve_tool` skips programs in the home, in the Homebrew prefix, behind relative PATH entries and behind links to a program with another name.
- `run_tool` checks truncation before the exit status, so an oversized answer with exit 0 is `output-limit`.
- A receipt that does not mention a request gives `unknown`. Eleven receipt combinations check this.

## Task Commits

| Task | RED | GREEN | Added tests |
|---|---|---|---|
| 1. rpm-ostree layers | `c505879` | `5cb011d` | `9798d7e` |
| 2. Homebrew receipts | `8a40767` | `e778e7e` | `9798d7e` |

No GREEN commit changes a test. `9798d7e` changes only tests. Its cases passed at once, because the behavior was already there. They cover gaps found while reading the list of mutants.

## TDD Evidence

The classifier returned `RED_EVIDENCE_OK` for both records. They are in the ignored `.gsd/tdd-evidence/08-05/` directory, so this table is the durable record.

| Task | Target and failing assertion | Semantic assessment |
|---|---|---|
| 1 | `rpm_ostree_reports_requested_layers`: `the requested layer is listed` | The stub collector returned a complete, empty scope. All 11 tests failed. |
| 2 | `homebrew_reports_formulae_and_casks`: `the requested formula is listed` | The stub collector returned a complete, empty scope. All 12 tests failed. |

## Controls

Each control was one temporary source change. The source was restored before the next one. The first five are the plan's.

| Change | Named test | Failing assertion |
|---|---|---|
| Drop the truncation check | `rpm_ostree_failures_are_typed` | Coverage status: left `complete`, right `failed` |
| Accept a program in the home | `tool_boundary_skips_shims` | `the shim in home/shims never runs` |
| Keep the version in the local name | `rpm_ostree_local_package_upgrade_keeps_identity` | `the name has no version`, left `example-local-1.2.3-1.x86_64` |
| Open a named pipe before the type check | `homebrew_bad_receipt_keeps_the_item` | `example-tool is listed`. The read blocked until the engine gave up. |
| Follow links in a listing | `homebrew_skips_linked_formulae` | `a link is not a formula`, left also held `example-old` |
| Accept every exit status | `rpm_ostree_held_output_needs_success` | `exit 3`: left `Complete`, right `Failed` |
| Ignore a missing rpm answer when rpm ran | `rpm_ostree_unexplained_missing_version_is_partial` | Coverage status: left `complete`, right `partial` |
| Read a silent receipt as a request | `homebrew_silent_receipt_claims_no_request` | Left `by-user`, right `unknown` |
| Treat a denied directory as missing | `homebrew_denied_directory_is_not_empty` | Coverage status: left `complete`, right `partial` |

The named-pipe control ran twice. The first `timeout 60` also covered the build and ended the run without an assertion. The second covered only the test and gave the result above.

## Verification

All results are for commit `9798d7e`, the final code commit.

| Check | Result |
|---|---|
| `cargo fmt --check` | Exit 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Exit 0 |
| `cargo nextest run --locked --no-tests=fail --no-fail-fast` | 915 passed, 1 skipped. No loopback test failed. The skipped test is the existing ignored gitleaks corpus writer. |
| `scan::packages::tests::` and `scan::tools::tests::homebrew_` | 13 and 13 passed |
| `phase07_properties` | 5 passed |
| `cargo machete` and `cargo deny check` | No finding |
| `ude scan` with an empty home, PATH and prefix | rpm-ostree and homebrew `unsupported` with `provider-missing`. With `--include rpm-ostree` at `5cb011d` the exit code was 0. |
| `cargo mutants` on the changed source, `scan::` and `records::` tests | 132 mutants: 98 caught, 32 unviable, 2 missed |

Both missed mutants change how `list_dir` counts entries it cannot examine. No test makes the system fail for a single entry, so that count is unverified. The mutation run used the guard's documented `AGENTS_LOCAL_HEAVY=1` fallback because `mac-run` could not resolve its host name.

No collector ran against this host's real home, rpm-ostree or Homebrew. Every fixture is synthetic.

## Decisions Made

- **Held output.** `src/process.rs` tells the cases apart. A tool that is still running at the limit is `TimedOut`, a pipe held from outside the group is `OutputHeld`, and truncation and the exit status are separate fields. So the output of a tool that exited with success is accepted if it parses fully. A held answer with exit 3 is `provider-error`, and half an answer is `malformed-output`.
- **rpm exit 1.** The plan accepts it, because one unknown name causes it. The scope stays complete only when rpm says that each name without a version is not installed.
- **Several receipts for one formula.** A stated request wins. Otherwise a missing or silent receipt makes the answer unknown, even when another version says it is a dependency. The plan does not order these two cases.
- **Tap.** The origin is unknown when the versions of one formula name different taps.
- **Empty formula directories.** They are skipped, because no version is installed there.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical] An unexplained missing version lowers coverage**
- **Found during:** Task 1
- **Issue:** rpm exits 1 for an unknown name and for a broken database. Accepting both as complete would hide the second.
- **Fix:** The parser also reads `package NAME is not installed`. A name without a row or this line gives `version-unavailable`.
- **Files modified:** src/scan/parse.rs, src/scan/packages.rs
- **Committed in:** `5cb011d`

**2. [Rule 3 - Blocking] The package rule needed a caller outside `records`**
- **Found during:** Task 1
- **Issue:** Names must pass the package rule before rpm sees them, but the rule was private to `src/records/live.rs`, which the plan does not list.
- **Fix:** `IdRule::accepts` holds the existing checks, and `SafeId::checked` calls it. Behavior is unchanged.
- **Files modified:** src/records/live.rs
- **Committed in:** `5cb011d`

**3. [Rule 1 - Bug] The home is resolved in the collector**
- **Found during:** Task 1
- **Issue:** The plan resolves the real home path once in `ScanEnv`. That runs before the engine starts, so a stalled home would block the whole scan.
- **Fix:** `resolve_tool` resolves the home and the Homebrew prefix on the collector's thread, once for each lookup.
- **Files modified:** src/scan/host.rs
- **Committed in:** `5cb011d`

**Total deviations:** 3 auto-fixed. **Impact:** Plan 08-07 must resolve the real home itself when it compares project roots.

Two test files changed beyond the plan's list or purpose. The guard for denied directories moved from `src/scan/tests/presence.rs` to `support.rs`, so both collectors share it. `presence::presence` is now visible to the other collectors, which use it for the ostree marker and cask metadata.

Executor note 4 was applied: `src/scan/tools.rs` and its `SPECS` slice came with Task 2.

## Known Stubs

None. The plan adds no `dead_code` allowance. The ones from earlier plans stay until plan 08-08, although several of those items now have a caller.

## Issues Encountered

- A receipt written as a JSON array with exactly three fitting values would be read by position. Homebrew writes objects, so this was left as it is.
- Versions keep rpm's epoch, so a package without one shows as `0:2.0.1-3`. The plan fixes the format.
- The collectors were not compiled or run on Windows or macOS. Their tests are limited to Unix.
- Line coverage was not measured. The parser and order properties are assigned to plan 08-09.
- Two tests depend on short time limits, 0.5 and 2 seconds. They passed in three full or partial runs on a busy host.

## User Setup Required

None.

## Next Phase Readiness

- Plan 08-06 can start. It should add its collectors to the `SPECS` slices of `packages.rs` and `tools.rs`, and use `ToolCall::extra_env` for the private Flatpak cache.
- `resolve_tool` accepts `python3.15` for `python3` and returns the path without links.
- SCAN-01 and SCAN-02 stay pending until every plan that shares them is done.
- No GSD output was corrected by hand.

## Self-Check: PASSED

The seven created files and the five commits exist, and every acceptance criterion was run.
