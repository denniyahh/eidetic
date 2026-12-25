---
phase: "08"
slug: "system-discovery"
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-24"
---

# Phase 08 — Validation Strategy

Per-phase validation contract. The full requirement map and test design notes are in [08-RESEARCH.md](08-RESEARCH.md), under Validation Architecture.

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust tests with cargo-nextest and proptest |
| **Config file** | `.config/nextest.toml` |
| **Quick run command** | `cargo nextest run --locked --bin ude --no-tests=fail -E 'test(scan::)'` |
| **Full suite command** | `cargo nextest run --locked` |
| **Estimated runtime** | 4 to 6 minutes on the loaded development host, without building. |

## Sampling Rate

- **After every task commit:** run the quick command for the changed module.
- **After every plan wave:** run the full suite.
- **Before `/gsd-verify-work`:** the full suite must be green.

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Plan threat refs | Task | Automated commands | Status |
|---------|------|------|-------------|------------------|------|--------------------|--------|
| 08-01-01 | 01 | 1 | SCAN-01, SCAN-02 | T-08-01, T-08-02 | Task 1 — Report directory presence through ude scan and the shared projection | 3 in plan | ✅ covered |
| 08-01-02 | 01 | 1 | SCAN-01, SCAN-02 | T-08-01, T-08-02 | Task 2 — List every item with its state in the text report | 1 in plan | ✅ covered |
| 08-02-01 | 02 | 2 | SCAN-01, SCAN-02 | T-08-03, T-08-07 | Task 1 — Tell absent, denied and unknown paths apart, and report configuration presence | 1 in plan | ✅ covered |
| 08-02-02 | 02 | 2 | SCAN-01, SCAN-02 | T-08-03, T-08-07 | Task 2 — Select and exclude scopes by name | 2 in plan | ✅ covered |
| 08-03-01 | 03 | 3 | SCAN-02 | T-08-04, T-08-05, T-08-06, T-08-08, T-08-09 | Task 1 — Stop and flag a child process that exceeds its output or time limit | 1 in plan | ✅ covered |
| 08-03-02 | 03 | 3 | SCAN-02 | T-08-04, T-08-05, T-08-06, T-08-08, T-08-09 | Task 2 — Isolate collectors with deadlines and abandonable threads | 2 in plan | ✅ covered |
| 08-04-01 | 04 | 2 | SCAN-02 | T-08-10, T-08-11, T-08-12 | Task 1 — Accept real identifiers and withhold unsafe ones visibly | 1 in plan | ✅ covered |
| 08-04-02 | 04 | 2 | SCAN-02 | T-08-10, T-08-11, T-08-12 | Task 2 — Pin the version 2 encoding and its comparison rules | 1 in plan | ✅ covered |
| 08-05-01 | 05 | 4 | SCAN-01, SCAN-02 | T-08-13, T-08-14, T-08-15, T-08-16, T-08-17 | Task 1 — Report requested rpm-ostree layers through a safe tool boundary | 1 in plan | ✅ covered |
| 08-05-02 | 05 | 4 | SCAN-01, SCAN-02 | T-08-13, T-08-14, T-08-15, T-08-16, T-08-17 | Task 2 — Report Homebrew tools from install receipts | 1 in plan | ✅ covered |
| 08-06-01 | 06 | 5 | SCAN-01, SCAN-02 | T-08-18, T-08-19, T-08-20, T-08-21 | Task 1 — Report Flatpak applications with a directory cross-check | 1 in plan | ✅ covered |
| 08-06-02 | 06 | 5 | SCAN-01, SCAN-02 | T-08-18, T-08-19, T-08-20, T-08-21 | Task 2 — Report language runtimes without running version managers | 1 in plan | ✅ covered |
| 08-07-01 | 07 | 5 | SCAN-01, SCAN-02 | T-08-22, T-08-23, T-08-24 | Task 1 — Report systemd user units and withhold instance names | 1 in plan | ✅ covered |
| 08-07-02 | 07 | 5 | SCAN-01, SCAN-02 | T-08-22, T-08-23, T-08-24 | Task 2 — Find project manifests under chosen roots | 2 in plan | ✅ covered |
| 08-08-01 | 08 | 6 | SCAN-01, SCAN-02 | T-08-25, T-08-26 | Task 1 — Test a whole scan through the built command | 1 in plan | ✅ covered |
| 08-08-02 | 08 | 6 | SCAN-01, SCAN-02 | T-08-25, T-08-26 | Task 2 — Break each collector in turn through the real registry | 2 in plan | ✅ covered |
| 08-09-01 | 09 | 7 | SCAN-02 | T-08-27, T-08-28 | Task 1 — Check order, coverage and privacy on generated scans | 1 in plan | ✅ covered |
| 08-09-02 | 09 | 7 | SCAN-02 | T-08-27, T-08-28 | Task 2 — Check selection and parser safety on generated input | 1 in plan | ✅ covered |
| 08-10-01 | 10 | 8 | SCAN-01, SCAN-02 | T-08-29, T-08-30, T-08-31 | Task 1 — Run the scan tests in CI and fail on empty selections | 2 in plan | ✅ covered locally, hosted run open |
| 08-10-02 | 10 | 8 | SCAN-01, SCAN-02 | T-08-29, T-08-30, T-08-31 | Task 2 — Document the scan and correct the host probe notes | 2 in plan | ✅ covered |
| 08-10-03 | 10 | 8 | SCAN-01, SCAN-02 | T-08-29, T-08-30, T-08-31 | Task 3 — Check a release build on the Fedora host | 2 in plan | ✅ covered, operator reading open |

The commands and their failure signals are in each plan's `<verify>` blocks.

## Wave 0 Requirements

- [x] `tests/phase08_properties.rs` for ordering, coverage and privacy
- [x] `src/scan/` test modules and a fake-host helper
- [x] A CI step for `scan::` with a nonzero-pass guard

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Useful inventory on the Fedora host | SCAN-01, SCAN-02 | CI has no Fedora tools and private inventory must not be committed | Run a release build twice. Record time, coverage statuses, exit code and whether digests match. Do not save the output. |

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies
- [x] Wave 0 covers all missing references
- [x] No watch-mode flags
- [x] `nyquist_compliant: true` set in frontmatter

**Approval:** validated 2026-12-25 at `9b29b41`. The full suite passed with 997 tests, which include every test the plans name.

## Known Limits of the Tests

- The rule that a project search stays on one file system has no test, because a test cannot mount one without privileges.
- The CI steps ran locally only. The hosted run is entry 4 in `.planning/WINDOWS.md`.
- The real host check covers one machine and one user session. The operator has not read the text report yet.

## Executor Notes

The plan checker passed the plans and left four advisories. The executor of each plan should apply them.

1. **08-01 Task 1:** `project_live` returns `RecordError`, which is `pub(super)`. Make `project_live` `pub(super)`, because `project_scan` is the facade. Otherwise the `private_interfaces` lint fails.
2. **08-01 and 08-09:** define `withheld` as withheld names plus withheld values. Show it in the text coverage row when it is not zero.
3. **08-07 Task 2:** put root validation in a helper that `projects_invalid_root_is_an_error` can call before `run_with`.
4. **08-05:** create the `src/scan/tools.rs` `SPECS` slice in Task 2, not Task 1.

## Validation Audit 2026-12-25

| Metric | Count |
|---|---|
| Gaps found | 0 |
| Resolved | 0 |
| Escalated | 0 |
