---
phase: 08-system-discovery
plan: "10"
subsystem: discovery
tags: [ci, documentation, rust, testing, release-check]
requires:
  - phase: 08-system-discovery
    provides: the finished ude scan command and its tests from plans 08-01 to 08-09
provides:
  - Guarded CI steps for the scan tests of the binary and the command
  - Section 2.4 of the specification, tied to the code by a test
  - Corrected host probe notes
  - A release check on one Fedora Atomic host
affects: [09-snapshots-and-history, phase-08-close]
actuals:
  tokens: 6923
  tasks: 3
  commits: 6
commits: 6
plan_head_before: bebf071a8fd4aca2314c1a7d6e341a63bf99cead
plan_head_after: bdd19b3123fcc6fe668516322cc4d99aa4d2b8c5
tech-stack:
  added: []
  patterns: [a test compares documentation tables with compiled lists, each CI test selection has its own pass-count guard]
key-files:
  created:
    - src/scan/tests/docs.rs
  modified:
    - .github/workflows/property-tests.yml
    - docs/SPECIFICATION.md
    - README.md
    - docs/host-probes.md
    - src/scan/tests/mod.rs
    - src/scan/presence.rs
    - src/scan/projects.rs
key-decisions:
  - "[auto] Require a table row for each collector scope, reason and status, because the same names in the prose hid a missing row."
  - "[auto] Compare the documented time limit and evidence source of each collector with the registry too."
  - "[auto] Say in the specification that the digest covers items and not coverage, so it is only comparable between scans with equal coverage."
patterns-established:
  - "A new collector, reason, list entry or report key fails specification_lists_what_the_scan_reads until section 2.4 names it."
requirements-completed: [SCAN-01, SCAN-02]
coverage:
  - id: D1
    description: "Each CI step for scan and property tests fails when a selection runs no test."
    requirement: SCAN-02
    verification:
      - kind: other
        ref: "The ruby workflow contract check of plan 08-10, run on .github/workflows/property-tests.yml"
        status: pass
    human_judgment: false
  - id: D2
    description: "The property-tests job passes on GitHub with nonzero counts for all four filters."
    verification:
      - kind: other
        ref: "property-tests run for the pull request into develop"
        status: unknown
    human_judgment: true
    rationale: "No run exists, because this plan was told not to push or open a pull request. Check it at phase close."
  - id: D3
    description: "Section 2.4 names every collector, limit per collector, listed path, manifest, status, reason and report key."
    requirement: SCAN-01
    verification:
      - kind: unit
        ref: "src/scan/tests/docs.rs#specification_lists_what_the_scan_reads"
        status: pass
    human_judgment: false
  - id: D4
    description: "The host probe notes recommend no Homebrew command."
    verification:
      - kind: other
        ref: "grep -q 'INSTALL_RECEIPT.json' docs/host-probes.md && ! grep -qE 'brew (bundle|list)' docs/host-probes.md"
        status: pass
    human_judgment: false
  - id: D5
    description: "A release build scans the Fedora host twice with exit 0, empty stderr and equal digests."
    requirement: SCAN-01
    verification:
      - kind: manual_procedural
        ref: "The in-memory python check of plan 08-10 Task 3"
        status: pass
    human_judgment: false
  - id: D6
    description: "The text report is useful and shows nothing that should stay private."
    verification: []
    human_judgment: true
    rationale: "Only the operator can judge the names on the real host. Pending for the end-of-phase check."
duration: 25min
completed: 2026-12-24
status: complete
---

# Phase 08 Plan 10: CI, Documentation and Host Check Summary

**CI has guarded steps for the scan tests, a test ties the new specification section to the code, and a release build scanned one Fedora Atomic host twice in about a second with equal digests. The CI run itself is still open.**

## Performance

- **Duration:** 25min
- **Started:** 2026-12-25T02:25:20Z
- **Completed:** 2026-12-25T02:50:01Z
- **Tasks:** 3
- **Files:** 8

## Open for Phase Close

| Item | Why it is open |
|---|---|
| The `property-tests` run for the branch head shows a nonzero pass count for all four filters | Not met. Nothing was pushed and there is no pull request, as instructed. |
| The job finishes within its 10 minute limit | Not measured. See the times under Task 1. |
| `docs/host-probes.md` is not on the code branch | The code branch does not exist yet. Leave out commit `1d4e5a5`, which touches only that file. |
| The operator reads the text report on the host | Belongs to the operator. It was not answered here. |

## Task Commits

| Task | Commit | Type |
|---|---|---|
| 1. CI steps | `c5623fe` | ci |
| 2. Failing documentation test | `1fe4fda` | test |
| 2. Table rows for reasons and statuses | `e008685` | test |
| 2. Specification and README | `2f72051` | feat |
| 2. Host probe notes, on its own | `1d4e5a5` | docs |
| 2. Wording about unit instances | `bdd19b3` | docs |

Task 3 changed no code. Its result is below.

## Task 1: CI

The workflow check exited 1 before the edit, at the property guard, and 0 after it. The filters ran locally with `cargo nextest run`, because a local hook blocks filtered `cargo test`:

| Filter | Passed | Time with one test at a time |
|---|---|---|
| `scan::` | 107 | 93 s |
| `records::live_tests::` | 13 | 22 s |
| `process::tests::test_capped_` | 7 | 0.5 s |
| `test_scan_cli_` | 9 | 37 s |

nextest starts one process per test, while CI runs all tests of a step in one process. The unfiltered `cargo test --locked --bin ude -- --test-threads=1` therefore ran as well, on `c5623fe`: 756 passed, 0 failed, 1 ignored, in 338 seconds. The end-to-end filter did not run in a single process.

These times come from a busy host and do not include building. They suggest that the new steps add a few minutes to the job, so check its duration in the first run.

## Task 3: Host Check

Output of the check, on a release build of `1d4e5a5`. The only later commit changes the specification. CPU time includes the tools that the scan starts, and was added to the plan's script.

```text
run 1 exit 0 seconds 1.12 cpu_seconds 0.59 stderr_empty True
run 2 exit 0 seconds 0.57 cpu_seconds 0.37 stderr_empty True
rpm-ostree system complete
flatpak system complete
flatpak user complete
homebrew system complete
rustup user complete
mise user complete
python system complete
node system unsupported provider-missing
user-services user complete
config user complete
directories user complete
projects project complete
digest_equal True
```

- **Coverage:** 11 rows are complete. `node` is unsupported with `provider-missing`, which is documented: no `node` is on `PATH` outside the home directory and the Homebrew prefix.
- **`user-services` is complete, although the plan expected `partial`.** This is right for the host today. `systemctl` lists no unit file for an instance, and the number of its rows that are not transient equals the number of reported items. Only counts were printed.
- **Time:** 1.12 and 0.57 seconds, against at most 23 seconds that the limits allow.
- **CPU:** 0.59 and 0.37 seconds.
- **Scope:** this is one host and one user session. No scan output was saved, and `git status` showed no new file.

**Cause of the processor time that plan 08-08 saw.** In an isolated home without tools, a scan without provider text used about 0.01 seconds in a debug build. One project manifest, which is provider text, raised that to about 0.5 seconds, and to 0.06 seconds in a release build. This fits the sanitizer compiling its rules on first use, once per process. It was not profiled.

## TDD Gate Compliance

- **RED:** `specification_lists_what_the_scan_reads` failed at `the specification names every collector` with all 12 rows missing. `gsd-tools check tdd-red-evidence` returned `RED_EVIDENCE_OK`.
- **GREEN:** commit `2f72051`. The test after `e008685` was also seen to fail with the section removed.

## Controls

Each control was a temporary change that was then reverted.

| Task | Change | Result |
|---|---|---|
| 1 | Remove the zero-pass guard of the property step | `Run property tests guard for [... 3 passed ..., ... 0 passed ...]` |
| 1 | Remove the guard of the binary step | `Run Phase 8 binary tests guard for [... 0 passed ...]` |
| 1 | Remove the guard of the command step | `Run Phase 8 scan command tests guard for [... 0 passed ...]` |
| 1 | Remove one filter | `Run Phase 8 binary tests lacks records::live_tests::` |
| 1 | A stand-in cargo that reports passes but exits 101 | All four steps fail |
| 2, plan | Remove the `user-services` row | `the specification names every collector` |
| 2 | Remove the row of the Flatpak user scope | The same assertion |
| 2 | Document a wrong time limit | The same assertion |
| 2 | Remove a configuration path, a directory or a manifest | `the specification names every configuration path`, `... directory`, `... manifest` |
| 2 | Remove the `count-mismatch` row | **Passed at first**, because the prose also names it. After `e008685`: `the specification names every coverage reason` |
| 2 | Remove the `failed` row | `the specification names every coverage status` |
| 2 | Remove the `captured_at` key | `the specification names every report key` |

## Verification

All results are for commit `bdd19b3`, the final code commit.

| Check | Result |
|---|---|
| `cargo fmt --check` | Exit 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Exit 0 |
| `cargo nextest run --locked --no-tests=fail --no-fail-fast` | Exit 0. 983 passed, 0 failed, 1 skipped. No test was rerun. |
| Workflow contract check | Exit 0 |
| `cargo build --release --locked` | Exit 0, on `1d4e5a5` |
| Section 2.4 in the specification | Present once |
| `cargo machete` and `cargo deny check` | No finding |

`cargo mutants` was not run, because the only change outside tests is the visibility of four lists.

## Decisions Made

- **Rows and not only names.** The test looks for the start of a table row for collectors, reasons and statuses. The row of a collector includes its scope, evidence source and time limit.
- **Digest wording.** The digest covers the items and not the coverage. The specification says so, because equal digests alone do not show that two scans read the same sources.
- **README introduction.** It no longer calls the system inventory proposed work. Saved snapshots, history and cloning still are.

## Deviations from Plan

**1. [Orchestrator note] No push and no pull request**
- **Issue:** The plan starts the CI run through a draft pull request.
- **Handling:** The edit was only tested locally. The CI criterion is open.

**2. [Orchestrator note] The host probe notes were edited in this worktree**
- **Handling:** They have their own commit, `1d4e5a5`. The root checkout was not touched.

**3. [Rule 3 - Blocking] Four lists are visible inside `src/scan`**
- **Issue:** The test cannot read the private lists in `presence.rs` and `projects.rs`, which the plan does not name as changed files.
- **Fix:** `CONFIG`, `DIRECTORIES`, `MANIFESTS` and `SKIPPED` are now `pub(super)`. No behavior changed.
- **Committed in:** `1fe4fda`

**4. [Orchestrator note] More limits in section 2.4**
- **Handling:** Each requested limit was checked against the code and added. The Flatpak limit applies to the user installation only. For the system installation the tool runs when the directory exists.

**5. [Rule 1 - Accuracy] Unit instances**
- **Issue:** The plan says that a host with instantiated units reports `partial`. That is only so if `systemctl` lists a unit file for an instance.
- **Fix:** The specification now says this.
- **Committed in:** `bdd19b3`

**Total deviations:** 5, of which 3 were instructed. **Impact:** The CI criterion stays open.

## Known Stubs

None.

## Issues Encountered

- The prohibition on private inventory stays unverified in general. No check enforces it. This plan printed only status metadata and counts.
- Section 1 of `docs/host-probes.md` still has example package names from an earlier version. They were left as they were, because the plan does not cover them.
- The help text of `ude scan` does not list the collectors or the runtime managers that are not covered. An unknown name prints all valid pairs. The specification has both lists.
- The workflow was not checked with `actionlint`, which is not installed.

## User Setup Required

None.

## Next Phase Readiness

- All ten plans of Phase 08 have a summary. The open items above are left for phase close.
- Phase 09 can build on the JSON report, which is marked provisional.
- No GSD output was corrected by hand.

## Self-Check: PASSED

The created and modified files and the six commits exist. Every named test and control was run. The acceptance criteria for the CI run, the code branch and the operator's reading are open, as listed above.
