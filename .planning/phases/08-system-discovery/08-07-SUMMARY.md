---
phase: 08-system-discovery
plan: "07"
subsystem: discovery
tags: [rust, systemd, projects, walkdir, privacy, clap, nextest]
requires:
  - phase: 08-system-discovery
    provides: resolve_tool, run_tool, presence, FakeHost and the shared directory helpers from plans 08-05 and 08-06
provides:
  - The user-services collector, which shows templates and withholds instance names
  - The projects collector, which finds manifests by name below chosen roots
  - The repeatable --root flag and the scan.invalid-root error
  - units.rs, the parser for unit listings and the unit name classifier
affects: [08-08, 08-09, 08-10]
actuals:
  tokens: 12539
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 61a656d01b38ac21010829ef7cac37e156195c28
plan_head_after: f7add3170a96b4b85fe8af09e0dea2f47055c0f2
tech-stack:
  added: []
  patterns: [an empty raw name counts a withheld item without its text, path labels from a home token or a numbered root]
key-files:
  created:
    - src/scan/units.rs
    - src/scan/services.rs
    - src/scan/projects.rs
    - src/scan/tests/services.rs
    - src/scan/tests/projects.rs
  modified:
    - src/cli/mod.rs
    - src/scan/mod.rs
    - src/scan/tests/mod.rs
key-decisions:
  - "[auto] Count each withheld unit instance in the coverage row, so the row has identifier-withheld next to instance-withheld."
  - "[auto] Report the projects scope as failed when no root could be read or the home is unknown, because an empty partial scope would hide that nothing was read."
  - "[auto] Walk a root inside another root too, because it reaches deeper. Its files take the label of the outer root."
  - "[auto] Leave refused roots out of the root numbers. Roots inside the home do take a number."
  - "[auto] Check --root even when the projects collector is excluded, so a wrong path is always an error."
patterns-established:
  - "A collector that drops a private name still counts it."
  - "Roots are resolved again inside the collector before they are compared with the home."
requirements-completed: [SCAN-01, SCAN-02]
coverage:
  - id: D1
    description: "User services, timers, paths and sockets are listed with state and preset. No unit file is opened and no command line is requested."
    requirement: SCAN-01
    verification:
      - kind: unit
        ref: "src/scan/tests/services.rs#services_arguments_are_fixed"
        status: pass
      - kind: unit
        ref: "src/scan/tests/services.rs#services_local_file_is_evidence"
        status: pass
      - kind: unit
        ref: "src/scan/tests/services.rs#services_transient_units_are_dropped"
        status: pass
    human_judgment: false
  - id: D2
    description: "An instance name is replaced by its template and counted. Autostart instances stay whole."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/services.rs#services_withhold_instance_names"
        status: pass
      - kind: unit
        ref: "src/scan/tests/services.rs#services_instance_without_template"
        status: pass
      - kind: unit
        ref: "src/scan/tests/services.rs#services_autostart_instances_are_kept"
        status: pass
      - kind: unit
        ref: "src/scan/tests/services.rs#services_unknown_names_are_withheld"
        status: pass
    human_judgment: false
  - id: D3
    description: "An unreachable user manager, bad output or a hung tool is failed with a typed reason."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/services.rs#services_unreachable_manager_is_failed"
        status: pass
      - kind: unit
        ref: "src/scan/tests/services.rs#services_bad_output_is_failed"
        status: pass
    human_judgment: false
  - id: D4
    description: "Project manifests are listed below the working directory or the chosen roots, without following links or opening files."
    requirement: SCAN-01
    verification:
      - kind: unit
        ref: "src/scan/tests/projects.rs#projects_lists_manifests_under_the_working_directory"
        status: pass
      - kind: unit
        ref: "src/scan/tests/projects.rs#projects_links_are_not_followed"
        status: pass
      - kind: unit
        ref: "src/scan/tests/projects.rs#projects_match_exact_names_without_opening_files"
        status: pass
      - kind: unit
        ref: "src/scan/tests/projects.rs#projects_outside_home_use_root_labels"
        status: pass
    human_judgment: false
  - id: D5
    description: "The home directory and its parents are not walked, also when they are reached through a link. The report suggests --root."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/projects.rs#projects_home_is_not_walked"
        status: pass
      - kind: unit
        ref: "src/scan/tests/projects.rs#projects_home_behind_a_link_is_the_same_home"
        status: pass
    human_judgment: false
  - id: D6
    description: "A root that is missing or not a directory exits 2 before any collector starts, without repeating the path."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/projects.rs#projects_invalid_root_is_an_error"
        status: pass
      - kind: other
        ref: "ude scan --root with a missing path and with a file, in an isolated home: exit 2, scan.invalid-root on stderr, empty stdout"
        status: pass
    human_judgment: false
  - id: D7
    description: "Depth, entry, time and permission limits are visible in coverage and keep the other manifests. The depth limit is fixed and gives no reason."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/projects.rs#projects_depth_and_entry_limits"
        status: pass
      - kind: unit
        ref: "src/scan/tests/projects.rs#projects_used_up_time_is_partial"
        status: pass
      - kind: unit
        ref: "src/scan/tests/projects.rs#projects_unreadable_directory_is_partial"
        status: pass
    human_judgment: false
duration: 54min
completed: 2026-12-24
status: complete
---

# Phase 08 Plan 07: User Services and Projects Summary

**A scan now lists systemd user units with instance names withheld and counted, and project manifests below the working directory or each `--root`, labeled without a private path.**

## Performance

- **Duration:** 54min, of which 19min was the mutation run and 9min the full suite on a busy host
- **Started:** 2026-12-25T00:23:52Z
- **Completed:** 2026-12-25T01:17:19Z
- **Tasks:** 2
- **Files:** 8 code and test files

## Accomplishments

- All eight SCAN-01 classes now have a collector.
- An instance name is dropped before a raw item exists. The report shows its template and counts it as withheld.
- Project files are found by exact name. The test gives them mode 000, and they are still listed with complete coverage.
- A scan from the home directory walks nothing and prints `choose a project folder with --root`.
- The real home is resolved inside the collector, so a link such as the one Fedora uses for `/home` does not hide it.

## Task Commits

| Task | RED | GREEN |
|---|---|---|
| 1. User services | `137239f` | `e4d57e2` |
| 2. Projects | `3919aef` | `f7add31` |

No GREEN commit changes a test.

## TDD Evidence

The classifier returned `RED_EVIDENCE_OK` for both records. They are in the ignored `.gsd/tdd-evidence/08-07/` directory, so this table is the durable record.

| Task | Target and failing assertion | Semantic assessment |
|---|---|---|
| 1 | `services_withhold_instance_names`: `the instance name is not reported` | The stub listed whole unit names, so the marker reached the report. 9 of 10 tests failed. `services_autostart_instances_are_kept` passed, because the stub kept every name. |
| 2 | `projects_lists_manifests_under_the_working_directory`: `the manifest is listed under the home token` | The stub collector returned a complete, empty scope. All 15 tests failed. |

The first run for Task 2 used a tree that clippy rejected because of the visibility of one field. The field was made private and the recorded RED run was repeated on the committed tree.

## Controls

Each control was one temporary source change. The source was restored before the next one, and `git status` was clean after each. The first four are the plan's.

| Change | Named test | Failing assertion |
|---|---|---|
| Copy the instance state to the template | `services_instance_without_template` | `the state of an instance is not the state of its template`, left `enabled`, right `unknown` |
| Keep transient units | `services_transient_units_are_dropped` | Names: left also held `run-1a2b.service` and `example-run@.service` |
| Follow links | `projects_links_are_not_followed` | `a link adds no item`, left also held `<root-1>/linked/Cargo.toml` and `<root-1>/package.json` |
| Compare a root without resolving it | `projects_home_is_not_walked` | `"linked-home" is not walked`, left held two manifests of the home |
| Do not count withheld instances | `services_withhold_instance_names` | Reasons: left had no `identifier-withheld` |
| Treat a linked unit file as local | `services_local_file_is_evidence` | Left also held `example-linked.service` |
| Do not resolve the home | `projects_home_behind_a_link_is_the_same_home` | Left `<root-1>/Cargo.toml`, right `~/example-project/Cargo.toml` |
| Put the absolute path in the label | `projects_outside_home_use_root_labels` | Left held the temporary directory |
| Accept a file as root | `projects_invalid_root_is_an_error` | Left `Ok(())`, right `Err("scan.invalid-root")` |
| Make `scan::run` do nothing | `test_scan_cli_directories_round_trip` | `JSON must be compact`, left 0 lines, right 1 |

## Verification

All results are for commit `f7add31`, the final code commit.

| Check | Result |
|---|---|
| `cargo fmt --check` | Exit 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Exit 0 |
| `cargo nextest run --locked --no-tests=fail --no-fail-fast` | Exit 0. 967 passed, 0 failed, 1 skipped. No test was rerun. |
| `services_` and `projects_` tests | 10 and 15 passed, as a user that is not root |
| `scan_cli_` tests | 2 passed |
| `cargo machete` and `cargo deny check` | No finding |
| `ude scan` in an isolated home with a fake `systemctl` | Missing root and file as root: exit 2, `scan.invalid-root`, empty stdout. Working directory, home and two relative roots: exit 0 with the expected rows and no private marker. |
| `cargo mutants` on the lines this plan changed, with the unit tests of this plan and `scan::tests` | 44 mutants: 33 caught, 10 unviable, 1 missed |

The missed mutant replaces `scan::run` with `Ok(())`. The unit tests in that run do not call `run`. The command tests do, and the last control above shows that they catch it.

The mutation run used the guard's documented `AGENTS_LOCAL_HEAVY=1` fallback because the host name of the mac runner did not resolve.

No collector ran against the real user manager, home or a real project directory. Every fixture is synthetic.

## Decisions Made

- **Withheld instances are counted.** The plan asks only for the reason `instance-withheld`. With that alone the row would say that nothing was withheld. Each instance now also adds one item with an empty name, which the shared projection rejects and counts. The digest does not depend on the number of instances.
- **Names of an unexpected type.** A name that does not end in one of the four requested types is counted as withheld, because any part of it could be an instance.
- **Unknown locality.** If the user unit directory cannot be examined, the units stay listed and the scope is `partial` with `items-unreadable`, `access-denied` or `home-unknown`.
- **Unreadable roots.** One unreadable root makes the scope `partial`. If no root can be read, it is `failed`. A denied root gives `access-denied`, and a denied directory below a root gives `items-unreadable`.
- **Overlapping roots.** An inner root is walked too, because it reaches deeper than the root around it. Each file is listed once under the outermost root.
- **Root numbers.** They follow the plan: the position among the outermost roots in sorted order. A root inside the home takes a number although its paths start with `~/`, so the first visible label can be `<root-2>`.
- **Root named like a skipped directory.** A chosen root is searched whatever its name is.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Three test helpers are visible to the collector tests**
- **Found during:** Task 2
- **Issue:** The project tests need other roots and the real argument parser, but `Scan::of`, `registered` and `scan_args` were private to `src/scan/tests/mod.rs`, which the plan does not list.
- **Fix:** They are now visible inside `src/scan`. Their behavior is unchanged.
- **Files modified:** src/scan/tests/mod.rs
- **Committed in:** `3919aef`

**2. [Orchestrator note] The count of withheld instances**
- **Found during:** Task 1
- **Issue:** The scope has two reasons where the plan names one.
- **Fix:** See the first decision above. Plan 08-08 should expect both reasons.
- **Committed in:** `e4d57e2`

**Total deviations:** 2. **Impact:** `src/scan/report.rs`, `src/scan/coverage.rs` and `src/scan/tests/support.rs` are unchanged.

Executor note 3 was applied: `ScanEnv::with_roots` validates the roots, and both `run` and the test call it before `run_with`.

## Known Stubs

None. The plan adds no `dead_code` allowance.

## Issues Encountered

- A directory on another file system below a root is skipped without a reason, and so is everything below depth 4. Both limits are the plan's. Plan 08-10 should document them.
- `walkdir` reads and sorts a whole directory before its first entry is counted, so one very large directory is bounded by the time limit of the engine and not by the entry limit.
- The time limit test starts with no time left. That a walk keeps what it found when time runs out is covered only through the entry limit, which ends the same loop.
- The behavior of the real `systemctl` comes from the phase research. It was not run here.
- The collectors were not compiled or run on Windows or macOS. Their tests are limited to Unix.
- Line coverage was not measured. The parser properties are assigned to plan 08-09.

## User Setup Required

None.

## Next Phase Readiness

- Plan 08-08 can start. Its fake `systemctl` row with an instance gives `identifier-withheld` and `instance-withheld`, with one withheld name for each instance.
- Plan 08-09 can compile `src/scan/units.rs` by path. `unit_name` returns `None` for a name without a requested type.
- SCAN-01 and SCAN-02 stay pending until every plan that shares them is done.
- No GSD output was corrected by hand.

## Self-Check: PASSED

The five created and three modified files and the four commits exist. Every named test and control was run, and the full suite passed.
