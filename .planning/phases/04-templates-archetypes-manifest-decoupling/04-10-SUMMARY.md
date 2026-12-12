---
phase: 04-templates-archetypes-manifest-decoupling
plan: 10
subsystem: cli-init
tags: [rust, init, sync, central_repo, remote-cache, tdd]

requires:
  - phase: 04-templates-archetypes-manifest-decoupling
    provides: "effective_config loaded before any init write (04-01); InitInputs.template_root and two-phase init (04-07); kept-override records (04-09)"
provides:
  - "try_open_sync_templates(engine, remote_url, branch, cache_dir) -> Result<(PathBuf, Option<PathBuf>, Option<sync::RemoteCache>), String>; open_sync_templates is its exiting wrapper"
  - "ude_cache_dir(): the remote-checkout cache dir shared by init and sync"
  - "Init reads its template root from the central_repo remote cache, under the cache lock held for the whole run; local root without central_repo"
  - "An unfetchable central_repo stops init in the pre-flight with exit 2 and the URL redacted"
affects: [sync, init, phase-04-verification]

actuals:
  tokens: 2918
  tasks: 2
  commits: 4

plan_head_before: 8c10358fb32d218d9d84a9f05b7518dd76e848c6
plan_head_after: 056e3f6cb335fe638127b983c1f748962738c9e4

tech-stack:
  added: []
  patterns:
    - "Result-returning core with a thin print-and-exit wrapper, so a new caller (init) can choose its own error prefix without changing sync's messages"

key-files:
  created: []
  modified:
    - src/main.rs
    - tests/e2e_lifecycle.rs

key-decisions:
  - "Only the Some(central_repo) case goes through try_open_sync_templates, so the sync-side 'pass --remote' text can never reach init's output; init keeps its own 'no ude templates directory found' refusal"
  - "Init constructs a plain SyncEngine for the fetch: sync.exclude filters scans, not the remote checkout"
  - "Extracted ude_cache_dir() so init and sync compute the same cache path, and therefore contend on the same lock"

patterns-established:
  - "Init and sync resolve the template root through one function when a remote is configured"

requirements-completed: [TMPL-02, TMPL-04]

coverage:
  - id: D1
    description: "With central_repo set, init decides template presence and renders from the remote cache sync uses; the F7 repro reads In Sync after init"
    requirement: TMPL-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_uses_central_repo_template_root (row A)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Without central_repo, init keeps using the local template root (control)"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_uses_central_repo_template_root (row B)"
        status: pass
    human_judgment: false
  - id: D3
    description: "An unfetchable central_repo exits 2 with 'Initialization failed', names the remote with userinfo redacted, and leaves the project byte-identical"
    requirement: TMPL-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_init_central_repo_fetch_failure_writes_nothing"
        status: pass
    human_judgment: false
  - id: D4
    description: "Sync status/pull/push remote-failure messages unchanged"
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_manifest_precedence_cli_project_global"
        status: pass
      - kind: other
        ref: "cargo test (585 unit + 181 e2e passed)"
        status: pass
    human_judgment: false

duration: 15min
completed: 2026-12-12
status: complete
---

# Phase 4 Plan 10: Init Template Root from central_repo Summary

**When `.ude.toml` sets `sync.central_repo`, `ude init` now reads its templates from the same remote cache as sync and holds the same cache lock, so a file that only the remote has a template for reads In Sync instead of Conflicted. If the remote cannot be fetched, init exits 2 before writing anything. Fixes IN-04 (D-24), issue #15.**

## Performance

- **Duration:** about 15 min
- **Started:** 2026-12-12T13:23:04Z
- **Completed:** 2026-12-12T13:37:47Z
- **Tasks:** 2 (both TDD)
- **Files modified:** 2

## Accomplishments

- `try_open_sync_templates` holds the old `open_sync_templates` logic and returns a `Result`. `open_sync_templates` now just prints the error and exits 2. The error texts are the same as before, and the URL still goes through `process::redact_userinfo`.
- When `effective_config.sync.central_repo` is set, the Init arm opens the remote cache after loading the config and before `plan_init`. It passes the cache's `templates_dir` as `InitInputs.template_root` and keeps the `RemoteCache` (and its lock) bound until the arm returns. Without `central_repo`, init still uses `find_templates_dir()` and its own refusal message.
- A fetch failure prints `✗ Initialization failed: Failed to sync with remote <redacted url>: …` and exits 2. This happens before `plan_init` and before the project directory is created.
- `ude_cache_dir()` replaces the cache-path code that was inline in the Sync arm. Init and sync now resolve the same `<cache>/ude`.

## Task Commits

1. **Task 1 (RED): failing IN-04 repro with control** - `9a95d67` (test)
2. **Task 1 (GREEN): init reads the central_repo root** - `a7b04b8` (fix)
3. **Task 2 (RED): failing fetch-failure test** - `72db23d` (test)
4. **Task 2 (GREEN): Initialization failed on a fetch failure** - `056e3f6` (fix)

No REFACTOR commits were needed.

## TDD Evidence

RED evidence is the nextest JUnit report, checked with `gsd-tools check tdd-red-evidence`. The records are in `.gsd/tdd-evidence/04-10/` (git-ignored). Both returned `RED_EVIDENCE_OK`.

- **Task 1 RED** (`9a95d67`), record `task1-e2e-red`: `test_init_uses_central_repo_template_root` failed on the planned status assertion (tests/e2e_lifecycle.rs:10777). Init printed `Kept existing scratch/check-publish-boundary.sh … no shared template`. The status run against the remote then exited 1 with `scratch/check-publish-boundary.sh: Conflicted (requires manual resolution)`, which is RESEARCH F7 reproduced. Semantic check: the target ran and failed for the intended reason. There was no build, fixture or load fault.
- **Task 2 RED** (`72db23d`), record `task2-e2e-red`: `test_init_central_repo_fetch_failure_writes_nothing` got past the exit-2 assertion and failed on the planned `Initialization failed` assertion (tests/e2e_lifecycle.rs:10817). Task 1 still printed the sync-side message without that prefix.
- **GREEN:** after `a7b04b8` and `056e3f6`, the plan's verify commands pass: 3/3 targeted e2e tests.

## Files Created/Modified

- `src/main.rs`: adds `ude_cache_dir` and `try_open_sync_templates`; `open_sync_templates` becomes the wrapper; the Init arm picks the template root from the effective config and binds the `RemoteCache`.
- `tests/e2e_lifecycle.rs`: adds `test_init_uses_central_repo_template_root` (rows A and B) and `test_init_central_repo_fetch_failure_writes_nothing` (plain URL row, userinfo URL row, and a negative control).

## Decisions Made

- Only `Some(central_repo)` goes through `try_open_sync_templates`, so the sync-side "pass --remote" text cannot reach init's output.
- Init builds a plain `SyncEngine::new()` for the fetch. `sync.exclude` affects scans, not the checkout.
- `ude_cache_dir()` is shared, so init and sync contend on the same advisory lock (T-04-29).

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Test fixture] The F7 repro needed an edited pre-existing file**
- **Found during:** Task 1 RED
- **Issue:** With the pre-existing `scratch/check-publish-boundary.sh` byte-identical to the template, status read In Sync even though init tombstoned it. That test would have passed before the fix and proved nothing.
- **Fix:** The fixture appends `# local edit` to the pre-existing copy, as in F7. With the fix, init backs the file up and writes the remote template, so status reads In Sync.
- **Files modified:** tests/e2e_lifecycle.rs
- **Committed in:** 9a95d67

**2. [Rule 2 - Missing critical] Userinfo redaction row in the fetch-failure test (T-04-28)**
- **Found during:** Task 2 RED
- **Issue:** The plan's row used a URL without userinfo, so nothing tested redaction in init's output, including the `Cloning remote repository into cache:` line.
- **Fix:** Added a `file://ude-user:redact-me@localhost…/missing.git` row that asserts `redact-me` never appears in stdout or stderr.
- **Committed in:** 72db23d

**3. [Rule 3 - Sequencing] Task 1 printed the fetch error without a prefix**
- **Found during:** Task 1 GREEN
- **Issue:** Task 1 had to handle `Err` somehow. Writing Task 2's `Initialization failed` mapping in Task 1 would have left Task 2 with no RED.
- **Fix:** Task 1 printed the sync-style `✗ <message>` and exited 2. Task 2 added the prefix.
- **Committed in:** a7b04b8, 056e3f6

**4. [Refactor] `ude_cache_dir()` extracted from the Sync arm** so the two arms cannot drift apart. The cache path is unchanged.

**5. [Process] Filed GitHub issue #15 with `## Attribution`**
- The project's commit guard blocks a `fix` commit that names no issue, and the global rules require an attributed issue before a fix. Issue #15 was filed after the Task 1 RED commit, so `9a95d67` has no `Refs: #15`. The other three commits have it.

### Plan-listed file not changed

- `src/init.rs` is listed in `files_modified`, but `InitInputs.template_root` already existed from plan 04-07. Only the caller in src/main.rs changed.

---

**Total deviations:** 3 auto-fixed (1 Rule 1, 1 Rule 2, 1 Rule 3), 1 refactor, 1 process step.
**Impact on plan:** None in scope. All must-haves are met.

## Issues Encountered

- A `bash-command-guard` hook warns about GSD index drift: ROADMAP.md does not list 04-01..04-03-PLAN.md. This was there before this plan and is not touched here.
- `cargo build` warns `unused dependency walkdir` (Cargo's `unused_dependencies` lint; the crate is only used in tests). This was there before this plan. `cargo machete` reports no unused dependencies.
- `cargo deny` and `mise run supply-chain` warn about yanked `serde_core`/`serde_derive` 1.0.229. Both exit 0. This was there before this plan.

## Verification

- `cargo nextest run --no-tests=fail --test e2e_lifecycle test_init_central_repo_fetch_failure_writes_nothing test_init_uses_central_repo_template_root test_manifest_precedence_cli_project_global`: 3 passed.
- `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test`: exit 0 (585 unit passed, 1 ignored; 181 e2e passed).
- Phase close: `cargo deny check` (advisories, bans, licenses and sources all ok), `cargo machete` (no unused deps), `mise run supply-chain` (exit 0).
- After the e2e runs, `git status --short` shows only the pre-existing unrelated changes. `git config --local --list` has the usual keys (no user or identity keys were added).
- Acceptance greps: `fn try_open_sync_templates`, `try_open_sync_templates(`, both test fns, and `template_root` in src/init.rs are all present.

## User Setup Required

None. Operator follow-up after merge (from the plan): republish the central template repository from the decoupled `templates/` tree so existing projects pull the cleaned templates.

## Next Phase Readiness

This is the last plan of phase 04. The phase is ready for verification. Issue #15 can be closed once the branch merges.

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-12*

## Self-Check: PASSED

- Commits 9a95d67, a7b04b8, 72db23d, 056e3f6, 9154eea are ancestors of HEAD
- 04-10-SUMMARY.md present; acceptance greps and plan verification re-run green
