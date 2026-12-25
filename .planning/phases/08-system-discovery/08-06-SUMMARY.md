---
phase: 08-system-discovery
plan: "06"
subsystem: discovery
tags: [rust, flatpak, rustup, mise, python, node, filesystem, nextest]
requires:
  - phase: 08-system-discovery
    provides: resolve_tool, run_tool, list_dir, presence and FakeHost from plan 08-05
provides:
  - The flatpak collector for system and user scope, checked against the installation directories
  - The rustup and mise collectors, which never run a version manager or a shim
  - The python and node collectors for the runtimes of the system itself
  - Shared directory helpers in host.rs for user data directories, entry names and failure reasons
affects: [08-07, 08-08, 08-09, 08-10]
actuals:
  tokens: 17525
  tasks: 2
  commits: 6
commits: 6
plan_head_before: 014a4c19776d62fa7f312807c1226a2014677482
plan_head_after: 206b46945ce34741e16a5fee26cb6c8c250aa55a
tech-stack:
  added: []
  patterns: [directory evidence before a tool runs, entry collection split from the directory read so that failures can be tested]
key-files:
  created: []
  modified:
    - src/scan/host.rs
    - src/scan/packages.rs
    - src/scan/parse.rs
    - src/scan/presence.rs
    - src/scan/tools.rs
    - src/scan/tests/packages.rs
    - src/scan/tests/tools.rs
key-decisions:
  - "[auto] Compare the Flatpak rows with the deployed applications by ID, architecture and branch and not only by number, because equal numbers can hide a missing application."
  - "[auto] Report applications on disk without a Flatpak repository as partial with count-mismatch, because the scope is not empty and the tool must not run there."
  - "[auto] Keep the rustup scope complete when a linked toolchain has an unknown version, because it was seen and is left unrun on purpose."
  - "[auto] Report a user scope below an unreadable or missing home as failed, as the presence collectors do."
patterns-established:
  - "Read the disk before a tool that can hide a failure, and compare the two."
  - "Take a program from an install directory only when it and its bin directory are real, not links."
requirements-completed: [SCAN-01, SCAN-02]
coverage:
  - id: D1
    description: "Flatpak applications appear in system and user scope as separate rows with version, origin and slot, and with the request unknown."
    requirement: SCAN-01
    verification:
      - kind: unit
        ref: "src/scan/tests/packages.rs#flatpak_reports_both_scopes"
        status: pass
      - kind: unit
        ref: "src/scan/tests/packages.rs#flatpak_empty_fields_are_unknown"
        status: pass
    human_judgment: false
  - id: D2
    description: "A denied, partly readable or incompletely listed Flatpak installation is failed or partial, never complete."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/packages.rs#flatpak_denied_installation_is_failed"
        status: pass
      - kind: unit
        ref: "src/scan/tests/packages.rs#flatpak_missing_row_is_partial"
        status: pass
      - kind: unit
        ref: "src/scan/tests/packages.rs#flatpak_unreadable_level_is_partial"
        status: pass
      - kind: unit
        ref: "src/scan/tests/packages.rs#flatpak_bad_output_is_failed"
        status: pass
    human_judgment: false
  - id: D3
    description: "A scan of a fresh home creates no Flatpak repository or cache in it."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/packages.rs#flatpak_fresh_user_scope_is_not_run"
        status: pass
      - kind: unit
        ref: "src/scan/tests/packages.rs#flatpak_cache_stays_out_of_home"
        status: pass
    human_judgment: false
  - id: D4
    description: "rustup toolchains, mise tools and system Python and Node are listed, with versions where they are known."
    requirement: SCAN-01
    verification:
      - kind: unit
        ref: "src/scan/tests/tools.rs#runtime_rustup_toolchains"
        status: pass
      - kind: unit
        ref: "src/scan/tests/tools.rs#runtime_mise_versions"
        status: pass
      - kind: unit
        ref: "src/scan/tests/tools.rs#runtime_python_and_node_versions"
        status: pass
    human_judgment: false
  - id: D5
    description: "No version manager, proxy, shim or linked compiler runs."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/tools.rs#runtime_managers_are_never_run"
        status: pass
      - kind: unit
        ref: "src/scan/tests/tools.rs#runtime_linked_toolchain_is_not_run"
        status: pass
    human_judgment: false
  - id: D6
    description: "A failed, hung or unparsed version call keeps the item, and absent or denied directories have a typed reason."
    requirement: SCAN-02
    verification:
      - kind: unit
        ref: "src/scan/tests/tools.rs#runtime_failed_toolchain_keeps_the_others"
        status: pass
      - kind: unit
        ref: "src/scan/tests/tools.rs#runtime_unparsed_version_keeps_the_item"
        status: pass
      - kind: unit
        ref: "src/scan/tests/tools.rs#runtime_missing_and_denied"
        status: pass
    human_judgment: false
duration: 48min
completed: 2026-12-24
status: complete
---

# Phase 08 Plan 06: Flatpak and Runtimes Summary

**A scan now lists Flatpak applications in both scopes, checked against the installation directories, and rustup, mise, Python and Node versions without starting a version manager.**

## Performance

- **Duration:** 48min, of which 22min was the mutation run and 10min the full suite on a busy host
- **Started:** 2026-12-24T23:13:33Z
- **Completed:** 2026-12-25T00:01:17Z
- **Tasks:** 2
- **Files:** 7 code and test files

## Accomplishments

- `flatpak list` runs only after its directories were read. A denied installation is `failed`, and a listing that differs from the disk is `partial`.
- The user scope is not run without a repository, so a fresh home stays unchanged. The tool gets a private cache directory that is gone when the collector returns.
- Each real rustup toolchain is asked through its own `bin/rustc`. Links are listed with an unknown version and never run.
- mise tools come from its install directories, one item for each tool with all its versions.
- Recording fakes of `mise`, `rustup`, `cargo`, `rustc` and two shims were on PATH. None was called.

## Task Commits

| Task | RED | GREEN | Added later |
|---|---|---|---|
| 1. Flatpak | `0c9e94f` | `4cee37a` | `621963f` (refactor), `206b469` (tests) |
| 2. Runtimes | `aa2fe7d` | `ec3b00f` | None |

No GREEN commit changes a test. The two tests in `206b469` passed at once, because the behavior was already there. Their controls are below.

## TDD Evidence

The classifier returned `RED_EVIDENCE_OK` for both records. They are in the ignored `.gsd/tdd-evidence/08-06/` directory, so this table is the durable record.

| Task | Target and failing assertion | Semantic assessment |
|---|---|---|
| 1 | `flatpak_denied_installation_is_failed`: `a denied installation is not complete` | The stub collector returned a complete, empty scope. All 14 tests failed. |
| 2 | `runtime_rustup_toolchains`: `the stable toolchain has its real version` | The stub collector returned a complete, empty scope. All 11 tests failed. |

## Controls

Each control was one temporary source change. The source was restored before the next one, and `git diff` was empty after each. The first four are the plan's.

| Change | Named test | Failing assertion |
|---|---|---|
| Treat a denied `app` directory as empty | `flatpak_denied_installation_is_failed` | `a denied installation is not complete`, left `complete` |
| Run the user scope without `repo` | `flatpak_fresh_user_scope_is_not_run` | The call log holds `list --app --user` |
| Resolve `rustc` from PATH | `runtime_managers_are_never_run` | `rustc never runs`, left two `--version` calls |
| Follow links in a listing | `runtime_mise_versions` | `a link is not a version`, left also held `latest` |
| Compare only the number of rows | `flatpak_missing_row_is_partial` | Coverage status: left `complete`, right `partial` |
| Leave the cache in its default place | `flatpak_cache_stays_out_of_home` | `the cache is writable` |
| Run a linked toolchain | `runtime_linked_toolchain_is_not_run` | Versions: left `1.90.0`, right `unknown` |
| Follow links inside a toolchain | `runtime_linked_toolchain_is_not_run` | `example-bin`: left `1.90.0`, right `unknown` |
| Give one version call 30 seconds | `runtime_failed_toolchain_keeps_the_others` | `the healthy toolchain keeps its version`, left `unknown` |
| Count a failed entry twice | `tool_boundary_counts_entries_it_cannot_examine` | Unreadable entries: left 4, right 2 |
| Look for the user directory and not `repo` | `flatpak_user_directory_without_a_repository_is_not_run` | The call log holds `list --app --user` |

## Verification

All results are for commit `206b469`, the final code commit.

| Check | Result |
|---|---|
| `cargo fmt --check` | Exit 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Exit 0 |
| `cargo nextest run --locked --no-tests=fail --no-fail-fast` | **Exit 100.** 941 passed, 1 failed, 1 skipped. See below. |
| `flatpak_` and `runtime_` tests | 15 and 11 passed |
| `phase07_properties` | 5 passed |
| `cargo machete` and `cargo deny check` | No finding |
| `ude scan` with fake tools, an empty system installation path and an isolated home | Exit 0. The four expected items were listed and the home was unchanged. |
| `cargo mutants` on the lines this plan changed, with the `packages` and `tools` tests | 84 mutants: 60 caught, 24 unviable, 0 missed |

The full run was not green. `test_typesafe_skips_project_only_agent_rules` failed with `Marked: TypeSafe was contacted`, left 2 connections, right 0. This is the known loopback flake: the output of `ude` in the same failure says that no TypeSafe check was needed. Alone, the test passed twice and then failed once at the same assertion. All 17 `typesafe` tests then passed together. No complete run without this failure exists for this commit.

The two mutants that plan 08-05 missed in the count of unexaminable entries are now caught. The mutation run used the guard's documented `AGENTS_LOCAL_HEAVY=1` fallback because the host name of the mac runner did not resolve.

No collector ran against this host's real home, Flatpak, rustup or mise. Every fixture is synthetic.

## Decisions Made

- **Identity, not only number.** The plan compares counts. Two rows for one application and none for another would pass that check, so the identities are compared too. The reason is still `count-mismatch`.
- **Applications without a repository.** The plan calls a user installation without `repo` complete and empty. That holds only when no application is deployed there. Otherwise the scope is `partial` with `count-mismatch`, and the tool still does not run.
- **Linked toolchains.** They do not lower coverage. A toolchain without its own regular `bin/rustc` does, with `version-unavailable`.
- **Unreadable home.** The Flatpak user scope, rustup and mise are `failed` with `home-unknown` or `access-denied` when their path depends on a home that cannot be examined.
- **Denied `installations.d`.** The system scope is `partial` with `access-denied`, because other installations may exist.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical] Links inside a real toolchain are not followed**
- **Found during:** Task 2
- **Issue:** The plan requires a regular `bin/rustc`. A linked `bin` directory could still lead to the rustup proxies.
- **Fix:** Both `bin` and `bin/rustc` must be real.
- **Files modified:** src/scan/tools.rs
- **Committed in:** `ec3b00f`

**2. [Rule 3 - Blocking] Shared helpers moved to files outside the plan's list**
- **Found during:** Task 1
- **Issue:** Both collector files need the same directory rules, and `src/scan/tools.rs` held them for Homebrew only.
- **Fix:** Entry names, failure reasons and the entry limit are now in `src/scan/host.rs`. `check_home` in `src/scan/presence.rs` is visible to it. Homebrew behavior is unchanged and its tests were not edited.
- **Files modified:** src/scan/host.rs, src/scan/presence.rs, src/scan/tools.rs
- **Committed in:** `4cee37a`

**3. [Orchestrator note] A test for the count of unexaminable entries**
- **Found during:** After Task 2
- **Fix:** `collect_entries` holds the part of `list_dir` that does not reach the disk, so a test can pass in a failed entry.
- **Files modified:** src/scan/host.rs, src/scan/packages.rs, src/scan/tests/packages.rs
- **Committed in:** `621963f`, `206b469`

**Total deviations:** 3. **Impact:** No file owned by plan 08-07 changed.

## Known Stubs

None. The plan adds no `dead_code` allowance.

## Issues Encountered

- mise can link a version to a directory outside its installs. Such a link looks like an alias, so it is skipped as the plan says, and the scope stays complete.
- Two hung toolchains use the whole 10 seconds. The ones after them keep their item but lose their version, with `timed-out`.
- `runtime_failed_toolchain_keeps_the_others` uses the real limits and takes about 10 seconds.
- The behavior of the real Flatpak comes from the phase research. It was not run here.
- The collectors were not compiled or run on Windows or macOS. Their tests are limited to Unix.
- Line coverage was not measured. The parser and order properties are assigned to plan 08-09.

## User Setup Required

None.

## Next Phase Readiness

- Plan 08-07 can start. `src/scan/mod.rs` and `src/cli/mod.rs` are untouched.
- Runtimes from nvm, fnm, Volta, asdf, pyenv and uv are not covered. Nothing tells the user yet. Plan 08-10 documents it.
- SCAN-01 and SCAN-02 stay pending until every plan that shares them is done.
- No GSD output was corrected by hand.

## Self-Check: PASSED

The seven modified files and the six commits exist. Every named test and control was run. The full suite has the one loopback failure described above.
