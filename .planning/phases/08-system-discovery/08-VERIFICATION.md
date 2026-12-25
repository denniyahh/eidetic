---
phase: 08-system-discovery
verified: 2026-12-25T13:07:17Z
status: passed
score: 57/57 must-haves verified
covered_files:
  - .github/workflows/property-tests.yml
  - .planning/phases/08-system-discovery/08-01-PLAN.md
  - .planning/phases/08-system-discovery/08-01-SUMMARY.md
  - .planning/phases/08-system-discovery/08-02-PLAN.md
  - .planning/phases/08-system-discovery/08-02-SUMMARY.md
  - .planning/phases/08-system-discovery/08-03-PLAN.md
  - .planning/phases/08-system-discovery/08-03-SUMMARY.md
  - .planning/phases/08-system-discovery/08-04-PLAN.md
  - .planning/phases/08-system-discovery/08-04-SUMMARY.md
  - .planning/phases/08-system-discovery/08-05-PLAN.md
  - .planning/phases/08-system-discovery/08-05-SUMMARY.md
  - .planning/phases/08-system-discovery/08-06-PLAN.md
  - .planning/phases/08-system-discovery/08-06-SUMMARY.md
  - .planning/phases/08-system-discovery/08-07-PLAN.md
  - .planning/phases/08-system-discovery/08-07-SUMMARY.md
  - .planning/phases/08-system-discovery/08-08-PLAN.md
  - .planning/phases/08-system-discovery/08-08-SUMMARY.md
  - .planning/phases/08-system-discovery/08-09-PLAN.md
  - .planning/phases/08-system-discovery/08-09-SUMMARY.md
  - .planning/phases/08-system-discovery/08-10-PLAN.md
  - .planning/phases/08-system-discovery/08-10-SUMMARY.md
  - .planning/phases/08-system-discovery/08-SECURITY.md
  - .planning/phases/08-system-discovery/08-UAT.md
  - README.md
  - docs/SPECIFICATION.md
  - docs/host-probes.md
  - src/cli/mod.rs
  - src/main.rs
  - src/process.rs
  - src/records/live.rs
  - src/records/mod.rs
  - src/records/model.rs
  - src/records/tests/live.rs
  - src/scan/coverage.rs
  - src/scan/engine.rs
  - src/scan/host.rs
  - src/scan/mod.rs
  - src/scan/packages.rs
  - src/scan/parse.rs
  - src/scan/plan.rs
  - src/scan/presence.rs
  - src/scan/projects.rs
  - src/scan/report.rs
  - src/scan/services.rs
  - src/scan/tests/docs.rs
  - src/scan/tests/engine.rs
  - src/scan/tests/isolation.rs
  - src/scan/tests/mod.rs
  - src/scan/tests/packages.rs
  - src/scan/tests/presence.rs
  - src/scan/tests/projects.rs
  - src/scan/tests/selection.rs
  - src/scan/tests/services.rs
  - src/scan/tests/support.rs
  - src/scan/tests/tools.rs
  - src/scan/tools.rs
  - src/scan/units.rs
  - tests/e2e_lifecycle.rs
  - tests/phase08_properties.rs
covered_digest: "v4:sha256:a1283b1cea1e38d4302ba4441f043db50fefc99e467c95ecc6ad4869f34972e7"
behavior_unverified: 0
overrides_applied: 0
re_verification:
  previous_status: human_needed
  previous_score: 56/57
  gaps_closed:
    - "CI runs the scan unit, runner, command and property tests, and fails when any selection runs zero tests (D-11)."
    - "A release build scans the Fedora host twice with exit 0 and equal digests, and no inventory is saved (D-11)."
  gaps_remaining: []
  regressions: []
decision_coverage:
  honored: 11
  total: 11
  not_honored: []
---

# Phase 8: System discovery Verification Report

**Phase Goal:** Produce a useful inventory under current user permissions without setup.
**Verified:** 2026-12-25T13:07:17Z
**Status:** passed
**Re-verification:** Yes, after the fixes for the external review

The code delivers the inventory, and every must-have is verified for the current code.

I checked the source at `67fe2ef` (checkout `f5e0f2f`, which adds only review notes). The previous report covered `8450644`.

### Changes since the previous report

| Item | Status | Evidence |
|---|---|---|
| Truth 54: no run on GitHub | Resolved | `gh pr checks 14` passed. I read the log of the `property-tests` run at the pull request head `4d17ad5`: 7 property tests, then 131, 13 and 7 binary tests, then 10 command tests, all passed. WINDOWS.md entry 4 is marked fixed. |
| Truth 57: the host scans were older than the code | Resolved | The driving agent repeated the check on 2026-12-25 at 13:06Z and recorded it in 08-UAT.md. The record names `67fe2ef`. |
| 15 external review findings (#16) | Resolved in `c2601c9` and `67fe2ef` | I read both diffs and the tests in `a7606d1` and `ecd83e0`, and the tests pass. See the updated rows below. |
| Four human items | Settled | The operator decided three, and the hosted run settled the fourth. See Human Decisions. |

The source, tests, workflow, specification and Cargo files are the same on `feature/phase-08-code` (`4d17ad5`) and `feature/phase-08`, so the hosted run covers this code.

The other truths keep their earlier evidence. The focused tests passed again, and I found no regression in the code.

## Goal Achievement

### Observable Truths

SC rows are the roadmap success criteria. The other rows are the must-haves of the plan in the second column, some of them shortened.

| # | Source | Truth | Status | Evidence |
|---|---|---|---|---|
| 1 | SC1 | Read-only Fedora collectors cover requested layers, applications, tools, runtimes, selected configuration, project manifests, directory presence and user services. | ✓ VERIFIED | Twelve collector and scope pairs in `registry()`. `test_scan_cli_full_inventory` names one row for each. My own synthetic host gave 12 complete rows and 32 items, and its file tree was unchanged. |
| 2 | SC2 | Expose selectable scopes, exclusions, provenance, unclassified observations and per-collector coverage. A failed collector leaves other results usable. | ✓ VERIFIED | `test_scan_cli_selection`, `isolation_fault_changes_one_collector`. On my synthetic host, denying one Flatpak scope changed only its row, and restoring access gave the first digest again. |
| 3 | 01 | `ude scan` needs no setup and gives a directory inventory as text or JSON from one result. | ✓ VERIFIED | `main.rs` calls `scan::run`. One `Report` renders both. `test_scan_cli_directories_round_trip`. |
| 4 | 01 | The text report has one row for each item with collector, scope, class, name and state, and says how to exclude an unclassified one. | ✓ VERIFIED | `Report::write_text`, `test_scan_cli_text_lists_each_item`. |
| 5 | 01 | Every item comes from the shared safe projection. | ✓ VERIFIED | `Report::new` accepts only `ScanProjection`, which holds `SafeId` values. `run_with` passes raw items to `project_scan` only. |
| 6 | 01 | Phase 07 fixtures, properties and version 1 bytes pass with unchanged files. | ✓ VERIFIED | No diff against `develop` in those test files. All Phase 07 properties and record tests passed. |
| 7 | 01 | The nine directory labels always appear, with a kind only. | ✓ VERIFIED | Seen in the synthetic scan, including absent ones. `presence_absent_is_an_observation`. A path that cannot be examined is left out and makes the row partial. |
| 8 | 01 | A scan leaves the home and working directories unchanged. | ✓ VERIFIED | Tree comparison in `test_scan_cli_full_inventory` and in my own run. |
| 9 | 02 | Denied, absent and unknown paths give different coverage, and a denied one never reads as absent. | ✓ VERIFIED | `presence_denied_entry_is_partial`, `presence_unreadable_home_fails`, `presence_missing_home_fails`. Since the review, nothing behind a link to a missing disk reads as absent: `presence_behind_a_broken_link_is_unknown`. |
| 10 | 02 | Configuration files are reported by presence and kind only. | ✓ VERIFIED | `presence_config_reports_kind_only`. No file is opened in `presence.rs`. |
| 11 | 02 | A collector or scope can be included or excluded repeatedly, and exclusion wins. | ✓ VERIFIED | `plan::select` decides exclusion last. `phase08_prop_selection`, `selection_exclusion_wins`. |
| 12 | 02 | An excluded or unselected scope never runs and stays in the report with its reason. | ✓ VERIFIED | `selection_excluded_collector_never_runs`, `test_scan_cli_selection`. |
| 13 | 02 | An unknown name exits 2 before any collector starts. | ✓ VERIFIED | `test_scan_cli_invalid_input` checks that nothing ran. Repeated by hand: exit 2, empty stdout. |
| 14 | 03 | A child that writes too much is stopped and flagged, even when it exits 0. | ✓ VERIFIED | `test_capped_over_limit_is_flagged`, `test_capped_endless_writer_ends_early`. |
| 15 | 03 | A hung child and its descendants are killed at the limit, with a typed reason. | ✓ VERIFIED | `test_capped_timeout_kills_group`. A fake `systemctl` that hangs gave `timed-out` and left 11 rows complete. |
| 16 | 03 | Captured stderr cannot reach a caller of the capped runner. | ✓ VERIFIED | `CappedOutput` has no field for it and `spawn_counter` drops the bytes. |
| 17 | 03 | The three existing runners keep their signatures and error wording. | ✓ VERIFIED | Read in the diff of `src/process.rs`: same signatures, and the messages moved unchanged into `RunFailure::message`. |
| 18 | 03 | A hung or panicking collector is failed and the other results are kept. | ✓ VERIFIED | `engine_hung_collector_keeps_other_results`, `engine_panic_is_contained`. |
| 19 | 03 | A scan with failed coverage exits 0 and shows it near the top. | ✓ VERIFIED | `engine_failed_scan_is_success`, `test_scan_cli_failures_keep_other_results`. Line 2 reads `Incomplete`. |
| 20 | 04 | Real names pass, and unsafe or secret-shaped ones never reach a record. | ✓ VERIFIED | `SafeId::checked` is the only constructor. Tests in `src/records/tests/live.rs`, `phase08_prop_privacy`. An absolute path or a path with `..` is no longer accepted as an origin, tap or branch: `phase08_prop_references_are_no_paths`. |
| 21 | 04 | A withheld name or value lowers coverage and is counted. | ✓ VERIFIED | `live_capture`, `project_live`, `selection_report_explains_withheld_values_and_duplicates`. |
| 22 | 04 | A duplicate identity costs one item and a reason, not the report. | ✓ VERIFIED | `live_conflicting_duplicate_costs_one_scope`. |
| 23 | 04 | Requested status is stored only as the provider stated it. | ✓ VERIFIED | `Requested::ByUser` is set only from the rpm-ostree request lists and from receipts with `installed_on_request`. |
| 24 | 04 | Contract version 2 bytes are pinned by a known answer. | ✓ VERIFIED | `src/records/tests/live.rs` passed. |
| 25 | 04 | An upgrade keeps identity, and incomplete coverage never confirms a removal. | ✓ VERIFIED | `rpm_ostree_local_package_upgrade_keeps_identity`, `phase08_prop_coverage`. |
| 26 | 04 | Every item state has fixed, safe text. | ✓ VERIFIED | `LiveState::describe`. The property suite compares it with the JSON state. |
| 27 | 05 | Requested layers, local packages and base removals are listed with versions where rpm knows them. | ✓ VERIFIED | `rpm_ostree_reports_requested_layers`, `rpm_ostree_reports_overrides`. Several unknown names and names with an architecture keep their versions: `rpm_ostree_many_unknown_names_keep_the_versions`, `rpm_ostree_name_with_an_architecture_has_a_version`. |
| 28 | 05 | Homebrew formulae and casks are listed and `brew` is never run. | ✓ VERIFIED | `homebrew_reports_formulae_and_casks`, `homebrew_never_runs_brew`. |
| 29 | 05 | Requested status stays unknown when the record is silent. | ✓ VERIFIED | `homebrew_silent_receipt_claims_no_request`. |
| 30 | 05 | Tools run from `/` with fixed arguments, a cleared environment and no shell. Shims are skipped. | ✓ VERIFIED | `run_tool_with_exit`, `tool_boundary_child_sees_no_host_context`, `tool_boundary_skips_shims`, `tool_boundary_refuses_every_home`. Programs in the data directories of mise and rustup are refused too: `runtime_managers_outside_the_home_are_never_run`. |
| 31 | 05 | A denied, missing, malformed, oversized or hung source gives a typed reason and never complete coverage. | ✓ VERIFIED | The fault matrix runs over the real registry, and `isolation_matrix_is_complete` checks that no pair is missing. A failed `rpm` now gives its own reason, and an exit code that does not match the unknown names counts as a failure: `rpm_ostree_failed_rpm_names_its_reason`, `rpm_ostree_unexplained_missing_version_is_partial`. |
| 32 | 06 | Flatpak applications appear in system and user scope as separate rows. | ✓ VERIFIED | `flatpak_reports_both_scopes`. |
| 33 | 06 | An unreadable Flatpak installation is failed or partial, never complete and empty. | ✓ VERIFIED | `flatpak_denied_installation_is_failed`, `flatpak_missing_row_is_partial`. Also behind a broken link: `flatpak_behind_a_broken_link_is_not_empty`. |
| 34 | 06 | rustup toolchains, mise tools, Python and Node are listed with known versions. | ✓ VERIFIED | `runtime_rustup_toolchains`, `runtime_mise_versions`, `runtime_python_and_node_versions`. |
| 35 | 06 | rustup, mise and their shims are never run. | ✓ VERIFIED | `runtime_managers_are_never_run`, `test_scan_cli_never_runs_managers`. `runtime_managers_outside_the_home_are_never_run`. |
| 36 | 06 | A scan of a fresh home creates no Flatpak repository or cache in it. | ✓ VERIFIED | `flatpak_fresh_user_scope_is_not_run`, `flatpak_cache_stays_out_of_home`. The system scope has the same rule now: `flatpak_system_directory_without_a_repository_is_not_run`. |
| 37 | 07 | User services, timers, paths and sockets are listed with state and preset, without command lines. | ✓ VERIFIED | `UnitRow` has only three fields. `services_arguments_are_fixed`. |
| 38 | 07 | An instance name is withheld, its template is shown, and the coverage row says so. | ✓ VERIFIED | `services_withhold_instance_names`, `services_instance_without_template`. |
| 39 | 07 | Manifests are found below the working directory or the chosen roots and nowhere else. | ✓ VERIFIED | `projects_lists_manifests_under_the_working_directory`, `projects_links_are_not_followed`. An ordinary path can be withheld as a possible secret (#17). The row then says `partial`. |
| 40 | 07 | The home directory is not walked, and the report suggests `--root`. | ✓ VERIFIED | `projects_home_is_not_walked`. My run from a synthetic home gave `root-too-broad` with the hint. When the home cannot be resolved, the collector fails with `home-unknown` and does not search a root above it: `projects_unreadable_roots_are_failed`. |
| 41 | 07 | A root that does not exist exits 2 before any collector starts. | ✓ VERIFIED | `projects_invalid_root_is_an_error`, `test_scan_cli_invalid_input`. If the check gets no answer within 5 s, the scan goes on and only `projects` is affected. The specification says so. |
| 42 | 08 | One scan of a synthetic host reports every SCAN-01 class with collector, scope and source. | ✓ VERIFIED | `test_scan_cli_full_inventory` compares the full set of classes and pairs. |
| 43 | 08 | Breaking any one collector changes only its own rows. | ✓ VERIFIED | `isolation_fault_changes_one_collector`. Both Flatpak scopes share one tool and change together when it is missing. |
| 44 | 08 | A sensitive marker in the private inputs appears in neither format nor in stderr. | ✓ VERIFIED | `test_scan_cli_private_marker_is_absent`, which also proves that each input was read. |
| 45 | 08 | The text report lists every JSON item with its state, with one literal row per collector. | ✓ VERIFIED | `test_scan_cli_full_inventory`. |
| 46 | 08 | Text and JSON agree on digest, statuses and counts. | ✓ VERIFIED | `assert_scan_formats_agree` in three command tests, and `phase08_prop_order`. |
| 47 | 08 | A scan never starts brew, mise, rustup or their proxies and leaves the directories unchanged. | ✓ VERIFIED | `test_scan_cli_never_runs_managers`. |
| 48 | 09 | The same observations in any order give the same bytes, digest, JSON and text. | ✓ VERIFIED | `phase08_prop_order`. |
| 49 | 09 | Every JSON item has exactly one text row. | ✓ VERIFIED | `check_text_against_json` in the property suite. |
| 50 | 09 | Incomplete coverage never confirms a removal, and restored evidence restores the digest. | ✓ VERIFIED | `phase08_prop_coverage`, `isolation_recovery_restores_the_digest`. |
| 51 | 09 | A marker in any raw text field never reaches bytes, formats or debug output, and the counts match. | ✓ VERIFIED | `phase08_prop_privacy`. |
| 52 | 09 | Every known pair is reported exactly once and exclusion wins. | ✓ VERIFIED | `phase08_prop_selection`. |
| 53 | 09 | No input makes a parser panic. | ✓ VERIFIED | `phase08_prop_parsers`, `phase08_prop_rpm_ostree_requests`. |
| 54 | 10 | CI runs the scan tests and fails when a selection runs zero tests. | ✓ VERIFIED | The hosted run at `4d17ad5` passed with counts above zero in every Phase 8 step. The guards are unchanged. In the previous verification they rejected sample results with zero passed tests. |
| 55 | 10 | The specification states what a scan reads, its limits, exit codes and gaps. | ✓ VERIFIED | Section 2.4. `specification_lists_what_the_scan_reads` ties its lists to the code. |
| 56 | 10 | The host probe notes no longer recommend commands that write to disk. | ✓ VERIFIED | `docs/host-probes.md` says not to run `brew`, and how to avoid the Flatpak writes. |
| 57 | 10 | A release build scans the Fedora host twice with exit 0 and equal digests, and no inventory is saved. | ✓ VERIFIED | Reported by the driving agent in 08-UAT.md: two runs at `67fe2ef` with exit 0, empty stderr and equal digests, and no inventory saved. Ten rows complete, mise partial, node unsupported. I was told not to scan the host, so I did not repeat this. I confirmed that no file outside `.planning/` differs between `67fe2ef`, `HEAD` and the working tree, that the release binary is newer than that commit, and that Cargo reports it as current. The record gives no run times, which this truth does not need. |

**Score:** 57/57 truths verified (0 present, behavior-unverified)

### Can a row read "complete" when something was skipped?

The previous report said that I knew of no such case beyond the documented gaps. That was too optimistic. The external review found four kinds: data behind a broken link, a replaced base package that no request explains, a cask without a version, and links that are no alias. All four now lower the coverage, and each has a test.

I read the changed collectors for further cases and found none beyond the gaps that section 2.4 of the specification lists.

### Required Artifacts

`verify.artifacts` passed for all ten plans, 29 of 29 entries. The production files hold real code, and the scan command uses all of them.

### Key Link Verification

`verify.key-links` confirmed 3 of 27 links. It searches for file paths, and Rust code refers to modules by name, so I checked the other 24 in the source.

| Links | Status | Details |
|---|---|---|
| `main.rs` to `scan/mod.rs`, `cli/mod.rs` to `plan.rs` and `projects.rs` | ✓ WIRED | `Commands::Scan` calls `scan::run`. `parse_selector` is the value parser. `run` checks the roots first. |
| `scan/mod.rs` to the engine, the plan, the collectors and `records/mod.rs` | ✓ WIRED | `registry()` joins every `SPECS` list. `run_with` runs the selected pairs and calls `project_scan`. |
| `records` to the sanitizer and the shared model | ✓ WIRED | `screened_capture` calls `Sanitizer::scan_bytes`. `project_live` calls `observe_capture`. |
| Collectors to `host.rs`, `parse.rs`, `units.rs` and `process.rs` | ✓ WIRED | Every child process goes through `run_tool_with_exit` and `run_capped`. Output is parsed after the exit and size checks. |
| `report.rs` to `live.rs` | ✓ WIRED | Each item row prints `LiveState::describe`. |
| Tests and workflow to the real entry points | ✓ WIRED | The command tests run the built binary. The fault matrix uses `registry()` and `run_with`. The workflow filters match existing tests. |

### Data-Flow Trace (Level 4)

| Artifact | Data | Source | Real data | Status |
|---|---|---|---|---|
| `src/scan/report.rs` | Items, coverage and digest | Collectors through `project_scan` | Yes, changed files and tool output changed the report | ✓ FLOWING |

### Behavioral Spot-Checks

| Behavior | Check | Result | Status |
|---|---|---|---|
| Scan, record, runner, command and property tests | One `cargo nextest run --locked` with a filter for them | 198 passed, 0 failed on the current source | ✓ PASS |
| Healthy synthetic home, scanned twice | Current release build, five collectors | Exit 0, identical bytes, same file list before and after | ✓ PASS |
| Homebrew link to its own directory, into another entry, to a file, and to a removed hidden entry | Same | `partial` with `items-unreadable` each time. An ordinary alias stays `complete`. | ✓ PASS |
| `.config`, `.local` or `.rustup` as a link to nothing | Same | The rows that depend on it are `partial` or `failed` | ✓ PASS |
| Home behind a link to nothing, which has no test | Same | The four rows that need the home are `failed` with `home-unknown`, exit 0 | ✓ PASS |
| Missing home with a root above it | Same | `projects` is `failed` and lists nothing | ✓ PASS |
| Project path from #17 | Same | Withheld, and the row is `partial` with `identifier-withheld` | ✓ PASS, known limit |

Cargo confirmed that the release build matches the source. These checks used the collectors `homebrew`, `rustup`, `mise`, `directories` and `projects` with a synthetic home and prefix.

I did not repeat the full suite. The pull request reports 1,010 passed and 1 skipped on the phase branch, and seven properties passed with 1,024 cases.

### Probe Execution

Not applicable. The phase declares no `probe-*.sh` scripts, and none exist.

### Requirements Coverage

| Requirement | Source plans | Description | Status | Evidence |
|---|---|---|---|---|
| SCAN-01 | 01, 02, 05, 06, 07, 08, 10 | Read-only collectors for all named classes | ✓ SATISFIED | Truth 1 |
| SCAN-02 | 01 to 10 | Scopes, exclusions, provenance, unclassified items, coverage and isolation | ✓ SATISFIED | Truth 2 |

REQUIREMENTS.md maps only these two to Phase 8. None is orphaned.

### Prohibitions

The operator confirmed all nine on 2026-12-25, recorded in 08-UAT.md, test 3. The plans still say `unresolved` and name no enforcement. The verdicts below are mine and are not authoritative. The confirmation came before the last fixes, which made these rules stricter.

| Plan | Must not happen | Verdict | Basis |
|---|---|---|---|
| 01 | A scan saves, sends or schedules something | Not seen | Tree comparisons. The scan code has no network call, and its only write is a temporary Flatpak cache. |
| 01 | An incomplete scan is presented as a full inventory | Not seen | Line 2 of the text and `incomplete` in JSON. Unsupported rows alone still read `Complete`, with their count beside it. |
| 02 | An exclusion looks like a removal | Not seen | `excluded` rows with a reason, and the coverage property |
| 04 | A request is claimed that the provider did not state | Not seen | Truths 23 and 29 |
| 06 | A runtime is installed, updated or selected | Not seen | Managers and shims never run, also outside the home. `rustc --version` does run, which the operator accepted (T-08-20). |
| 07 | A project file is read, or a link leads out of a root | Not seen | `projects.rs` opens no file and follows no link below a root. A root above an unknown home is refused since the review. |
| 08 | A private name shows in an error, count or reason | Not seen | Fixed codes and labels, and the marker test |
| 09 | Missing evidence is reported as a removal | Not seen | `phase08_prop_coverage`. The link cases from the first report and the external review are fixed. |
| 10 | Private host inventory is committed or uploaded | Not seen | No home path or user name in the source, test and documentation changes. Scan output was not saved here. `docs/host-probes.md` has package examples that were committed before this phase (`539a0bf`). |

### Anti-Patterns Found

No debt markers and no stubs were found in the scan, record, runner and property test files or in the workflow.

| Finding | Severity | Impact |
|---|---|---|
| An ordinary project path can be withheld as a possible secret (#17) | ℹ️ Info | The project is missing from the report, and the row says `partial`. |
| No test covers a home behind a broken link (#17) | ℹ️ Info | My synthetic check gave the correct result. |
| The security audit in `08-SECURITY.md` names a source commit older than the fixes | ℹ️ Info | It was not repeated for the changed code. The line about the hosted run (T-08-30) is corrected. |

### Test Quality Audit

| Test files | Requirement | Active | Skipped | Circular | Assertion level | Verdict |
|---|---|---|---|---|---|---|
| `src/scan/tests/` | SCAN-01, SCAN-02 | All | 0 | No | Value and behavior | Good |
| `tests/e2e_lifecycle.rs`, `test_scan_cli_` | SCAN-01, SCAN-02 | 10 | 0 | No, the expected rows are written out | Behavior | Good |
| `tests/phase08_properties.rs` | SCAN-02 | 7 | 0 | No | Behavior | Good |

Tests that need a denied directory skip that part when the user can read everything, for example as root. They did not run as root here.

### Advisory (New Scope, Unevidenced)

None.

### Decision Coverage

All trackable CONTEXT.md decisions are honored by shipped artifacts (11 of 11).

### Human Decisions

The four human items of the previous report are settled. The operator decided three of them, and the hosted run settled the fourth.

| Item | Decision | Recorded in |
|---|---|---|
| Read the text report on the Fedora host | The operator had the report scanned instead of reading it. gitleaks found no secret, and searches found no user name, home path, email or IP address. Nobody checked whether every listed item is correct. | 08-UAT.md, test 1 |
| Run property-tests on GitHub | Passed at `8a2f110`. I confirmed the run at `4d17ad5`. | 08-UAT.md, test 2, and the log of pull request 14 |
| Resolve the nine prohibitions | The operator confirmed all nine | 08-UAT.md, test 3 |
| Decide on T-08-20 | The operator accepted the risk | 08-SECURITY.md, Accepted Risks, and 08-UAT.md, test 4 |

### Human Verification Required

None. The items of the previous report are settled in Human Decisions, and the repeated host check needed no judgment.

### Gaps Summary

No gaps. The limits in Anti-Patterns Found remain. They do not block the goal.

---

_Verified: 2026-12-25T13:07:17Z_
_Verifier: Claude (gsd-verifier)_
