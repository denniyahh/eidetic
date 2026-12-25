---
phase: "08"
slug: system-discovery
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-25"
source_commit: 9b29b41d55602d04e83f69347496480b01915977
---

# Phase 08 Security

`threats_open` counts open threats of high severity or above, which is the blocking level. No threat is open. The operator accepted the one medium risk on 2026-12-25.

## Trust Boundaries

| Boundary | Checked input or output |
|---|---|
| Host tools and directories to collectors | Time, output and entry limits, a cleared environment and refused shims |
| Raw provider text to the report | Identifier rules, the sanitizer and typed reasons |
| Report to terminal | Names and versions only, without file contents, private paths or tool errors |
| Pull request to CI | Read-only access and a check for passed tests in every step |

## Threat Register

| Threat | Severity | Disposition | Control and evidence | Status |
|---|---|---|---|---|
| T-08-01 | high | mitigate | `Report::new` accepts only the checked projection. `test_scan_cli_directories_round_trip`. | closed |
| T-08-02 | medium | mitigate | Version 1 bytes stay pinned. The Phase 07 tests are unchanged against `origin/develop`. | closed |
| T-08-03 | medium | mitigate | Only a missing path reads as absent. `src/scan/tests/presence.rs`. | closed |
| T-08-04 | medium | mitigate | Output caps in `run_capped`. `test_capped_endless_writer_ends_early`. | closed |
| T-08-05 | medium | mitigate | Process group kill. `test_capped_timeout_kills_group`. | closed |
| T-08-06 | high | mitigate | `CappedOutput` and `CappedError` hold no stderr text. | closed |
| T-08-07 | high | mitigate | Exclusion is decided last and excluded collectors never start. `test_scan_cli_selection`. | closed |
| T-08-08 | medium | mitigate | Deadline for each collector. `engine_hung_collector_keeps_other_results`. The review added a limit for `--root` (WR-03). | closed |
| T-08-09 | high | mitigate | `incomplete` in JSON and on line 2 of the text. `engine_failed_scan_is_success`. | closed |
| T-08-10 | high | mitigate | `SafeId` has one constructor, which applies the rule and the sanitizer. | closed |
| T-08-11 | medium | mitigate | Identifiers are printable ASCII only. `src/records/tests/live.rs`. | closed |
| T-08-12 | medium | mitigate | `live_conflicting_duplicate_costs_one_scope`. | closed |
| T-08-13 | high | mitigate | `resolve_tool` refuses homes, the Homebrew prefix and renamed links. The review found a bypass with an unusual `HOME`, fixed in `d89df24`. `tool_boundary_refuses_every_home`. | closed |
| T-08-14 | medium | mitigate | Checked names after `--`. `src/scan/tests/packages.rs`. | closed |
| T-08-15 | high | mitigate | Homebrew is read from receipts and never run. `test_scan_cli_never_runs_managers`. | closed |
| T-08-16 | medium | mitigate | Three approved receipt fields. Marker test in `src/scan/tests/tools.rs`. | closed |
| T-08-17 | medium | mitigate | Regular files only, with byte and entry limits. | closed |
| T-08-18 | high | mitigate | `flatpak list` is compared with the directories. The review found the same kind of gap for rpm-ostree, Homebrew and mise, fixed in `a0c3ee5` and `92942e3`. | closed |
| T-08-19 | high | mitigate | Version managers are never run. Recording fakes in `src/scan/tests/tools.rs`. | closed |
| T-08-20 | medium | accept | The scan runs the `bin/rustc --version` of each real toolchain in the home, from `/` with a cleared environment. Linked toolchains are not run: `runtime_linked_toolchain_is_not_run`. The operator accepted this on 2026-12-25. | closed |
| T-08-21 | medium | mitigate | Private Flatpak cache, and no call that would create a repository. | closed |
| T-08-22 | high | mitigate | Unit instances are reduced to templates before any item is built. | closed |
| T-08-23 | high | mitigate | Links are not followed, files are not opened and paths are shown as labels. | closed |
| T-08-24 | medium | mitigate | Depth 4, 20,000 entries, 10 s and one file system. One huge directory is limited by time only. The file system rule has no test. | closed |
| T-08-25 | high | mitigate | Nine private inputs in `test_scan_cli_private_marker_is_absent`. | closed |
| T-08-26 | medium | mitigate | Fault matrix over the real registry, with a completeness test. | closed |
| T-08-27 | medium | mitigate | Six properties with recorded controls. | closed |
| T-08-28 | medium | mitigate | `phase08_prop_parsers` and `phase08_prop_rpm_ostree_requests`. | closed |
| T-08-29 | high | mitigate | The host check keeps output in memory and prints status metadata only. | closed |
| T-08-30 | medium | mitigate | Each CI step fails on zero passed tests. Checked locally, and in the hosted run of PR 14 at `4d17ad5`, where every step had a nonzero count. | closed |
| T-08-31 | low | mitigate | The probe notes no longer recommend Homebrew commands (`1d4e5a5`, workspace only). | closed |
| T-08-SC | low | mitigate | `Cargo.toml` and `Cargo.lock` are unchanged. | closed |

## Accepted Risks

| Risk | Threat | Rationale | Accepted by | Date |
|---|---|---|---|---|
| Running the user's own compiler | T-08-20 | Proposed in 08-06-PLAN.md: the user already runs the same file with the same rights | Dennis Kim (operator), in the session chat | 2026-12-25 |

## Security Audit Trail

| Date | Threats | Closed | Open | Scope |
|---|---:|---:|---:|---|
| 2026-12-25 | 32 | 31 | 1 | Planned register at ASVS level 1. An independent agent read the source and named tests at `a76c79c`. The orchestrator updated T-08-08, T-08-13 and T-08-18 after the code review fixes |
| 2026-12-25 | 32 | 32 | 0 | The operator accepted T-08-20 |

The auditor read the tests and did not run them. The full suite passed at `9b29b41` with 997 tests.
