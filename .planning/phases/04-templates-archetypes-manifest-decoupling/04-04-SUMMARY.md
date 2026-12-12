---
phase: 04-templates-archetypes-manifest-decoupling
plan: 04
subsystem: sync
tags: [rust, globset, sync, manifest, config, tdd]

requires:
  - phase: 04-01
    provides: per-layer load_layer validation, describe_toml_error/redact_toml_message, cfg bound before the Sync action match
  - phase: 04-03
    provides: effective-config render context used by status, pull and push
provides:
  - "sync.auto_pr = true sends a plain sync push down the --pr path, including the exit-2 refusal without a remote"
  - "sync.exclude globs compiled into one globset::GlobSet and applied in the shared scan loop (status, pull, push)"
  - "per-layer exclude validation: <path>: sync.exclude[<index>]: invalid glob pattern (<reason>), never the pattern text"
  - "SyncEngine::with_exclude(GlobSet), SyncEngine::excludes(&Path), SyncConfig::exclude_patterns() -> Result<GlobSet, String>"
affects: [04-07, 04-08, 04-09, 04-10, sync, manifest]

actuals:
  tokens: 7400
  tasks: 3
  commits: 21
plan_head_before: efe7926390995f5c84832866734fb23bcf188829
plan_head_after: 9152cfae825b81cda1443def74a1f13da3828732

tech-stack:
  added: ["globset 0.4.22 (default features off; Cargo.lock adds bstr 1.14.0 and globset 0.4.22 only)"]
  patterns:
    - "Every GlobBuilder option is set explicitly so a dependency default cannot widen a match"
    - "Third-party error text is mapped to fixed reasons before it reaches a diagnostic, because it can quote configured values"

key-files:
  created: []
  modified:
    - Cargo.toml
    - Cargo.lock
    - src/manifest/mod.rs
    - src/sync/mod.rs
    - src/main.rs
    - tests/e2e_lifecycle.rs
    - docs/SPECIFICATION.md

key-decisions:
  - "Task 2 resolved by operator (Dennis Kim): use globset instead of glob, reason: UDE must scale to very large, complex systems (GlobSet matches many patterns in one pass)."
  - "Glob compile errors map globset::ErrorKind to fixed reasons; ErrorKind's Display is not used, because InvalidRange quotes two pattern characters and Regex carries regex text."
  - "An excluded .agents/AGENTS.md skips the TypeSafe approval entirely, so nothing about an excluded file is sent and no misleading 'could not classify' warning prints."

patterns-established:
  - "Exclude semantics: case-sensitive; *, ? and [...] never match /; only ** crosses directories; a leading **/ also matches zero directories; no prefix match; backslash escapes on every platform"

requirements-completed: [TMPL-04]

coverage:
  - id: D1
    description: "sync.auto_pr = true makes a plain push take the PR path and refuses without a remote (exit 2, tree and state unchanged)"
    requirement: TMPL-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_auto_pr_plain_push_requires_remote"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_auto_pr_plain_push_takes_pr_path"
        status: pass
    human_judgment: false
  - id: D2
    description: "sync.exclude globs filter the managed paths every scan reports, and the four defaults change nothing"
    requirement: TMPL-04
    verification:
      - kind: unit
        ref: "src/sync/mod.rs#sync::tests::test_scan_applies_exclude"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_status_omits_excluded_files"
        status: pass
    human_judgment: false
  - id: D3
    description: "An invalid exclude pattern exits 2 naming the layer file and sync.exclude[<index>], never echoing the pattern"
    requirement: TMPL-04
    verification:
      - kind: unit
        ref: "src/manifest/mod.rs#manifest::tests::test_manifest_rejects_invalid_exclude"
        status: pass
      - kind: unit
        ref: "src/manifest/mod.rs#manifest::tests::test_exclude_error_reasons"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_status_omits_excluded_files"
        status: pass
    human_judgment: false

duration: 22min
completed: 2026-12-12
status: complete
---

# Phase 4 Plan 04: sync.auto_pr and sync.exclude Summary

**`sync.auto_pr` now routes a plain push through the PR path, and `sync.exclude` globs (globset 0.4.22, one compiled GlobSet) filter status, pull and push. Each layer validates its patterns and reports errors without echoing the pattern text.**

## Performance

- **Duration:** about 22 min over two sessions: Task 1 on 2026-12-11 (commits 22:29 to 22:33 -05:00), and this continuation 2026-12-12T11:30Z to 11:48Z
- **Tasks:** 3 (Task 1 tracer, Task 2 operator checkpoint, Task 3)
- **Files modified:** 7

## Accomplishments

- `sync.auto_pr = true` is folded into the push PR flag before `missing_proposal_remote`. Without a remote, the push is refused with the auto_pr-specific message and exit 2, and `--pr` behaves as before (Task 1, from the earlier session).
- `sync.exclude` is real. `SyncConfig::exclude_patterns()` compiles each pattern with `GlobBuilder::new(p).case_insensitive(false).literal_separator(true).backslash_escape(true).empty_alternates(false).allow_unclosed_class(false)` into one `GlobSet`. `SyncEngine::with_exclude` holds the set, and `scan_project_capturing_rules` skips matching paths. Status, pull, push and the TypeSafe rule snapshot all go through that loop.
- `load_layer` compiles each layer's patterns. A bad pattern stops the command with `<path>: sync.exclude[<index>]: invalid glob pattern (<reason>)` and exit 2 (via the existing `Invalid configuration` line).
- docs/SPECIFICATION.md now describes the actual globset semantics and auto_pr.

## Task Commits

1. **Task 1 (RED): failing auto_pr plain-push tests** - `7c5d039` (test), earlier session
2. **Task 1 (GREEN): route a plain push through the PR path on sync.auto_pr** - `30b6806` (feat), earlier session
3. **Task 2: package checkpoint** - no commit; resolved by the operator (globset instead of glob)
4. **Task 3 (RED): failing exclude scan, validation and status tests** - `2a83fe3` (test)
5. **Task 3 (GREEN): filter sync scans with compiled sync.exclude globs** - `022f2ca` (feat)
6. **Task 3 docs: describe globset semantics and auto_pr** - `e9d18b6` (docs)
7. **Task 3 test hardening: pin each glob error kind to its fixed reason** - `9152cfa` (test)

Commit ledger: `git rev-list --count efe7926..HEAD` = 21 at SUMMARY time. Six of these are 04-04's own commits. The other 15 are plans 04-05 and 04-06, which landed between Task 1 and this continuation (expected).

## Files Created/Modified

- `Cargo.toml` / `Cargo.lock`: `globset = { version = "0.4.22", default-features = false }`. Cargo.lock gained exactly two packages, **bstr 1.14.0** and **globset 0.4.22**. No other package changed (aho-corasick, memchr, regex-automata, regex-syntax and serde_core were already locked).
- `src/manifest/mod.rs`: `SyncConfig::exclude_patterns`, `compile_exclude`, `exclude_error_reason`, the per-layer check in `load_layer`, and the tests `test_manifest_rejects_invalid_exclude` and `test_exclude_error_reasons`.
- `src/sync/mod.rs`: the `exclude: globset::GlobSet` field (`GlobSet::empty()` by default), `with_exclude`, `excludes`, the scan-loop filter, and `test_scan_applies_exclude`.
- `src/main.rs`: the Sync arm builds its engine after the config loads, with `.with_exclude(cfg.sync.exclude_patterns())` (exit 2 on error). `typesafe_push_approval` returns its fallback for an excluded agent-rule file. Task 1 added the `pr_flag || cfg.sync.auto_pr` fold.
- `tests/e2e_lifecycle.rs`: `test_auto_pr_plain_push_requires_remote` and `test_auto_pr_plain_push_takes_pr_path` (Task 1), and `test_status_omits_excluded_files`.
- `docs/SPECIFICATION.md`: exclude and auto_pr key wording.

## Decisions Made

- **Task 2 resolved by operator (Dennis Kim): use globset instead of glob. Reason: UDE must scale to very large, complex systems (GlobSet matches many patterns in one pass).**
- The orchestrator's legitimacy evidence for globset was:
  - `cargo info globset` reports version 0.4.22, license "Unlicense OR MIT" (both already allowed in deny.toml), repository github.com/BurntSushi/ripgrep/tree/master/crates/globset, and rust-version 1.88. Local rustc is 1.100.1.
  - The crates.io API reports the crate was created 2016-10-11, with about 329M total and about 94M recent downloads. 0.4.22 is not yanked (published 2026-11-22).
- Executor check of the downloaded source (~/.cargo/registry/.../globset-0.4.22):
  - The crate has no `build.rs`, and `build = false` is set in Cargo.toml.
  - With default features off, the dependencies are aho-corasick, bstr (std only), regex-automata and regex-syntax. The optional `log` dependency is dropped.
- Builder options were checked against the 0.4.22 source (`GlobBuilder::{case_insensitive, literal_separator, backslash_escape, empty_alternates, allow_unclosed_class}`, `GlobSetBuilder::{add, build}`, `GlobSet::{empty, is_match}`, `Error::kind`). All options are stated explicitly. `backslash_escape(true)` makes `\` an escape on every platform. globset's own default is platform-dependent.
- **`**/` and zero directories:** a leading `**/` also matches at the root, so `**/*.sh` would match a root-level `x.sh`. No managed path is a root-level `.sh`, so every plan row holds: `**/*.sh` removes exactly the three scratch scripts and `scripts/check-in-container.sh`. The spec documents the zero-directory match.
- **No pattern echo:** `globset::Error`'s Display prints `error parsing glob '<pattern>'`, `ErrorKind::InvalidRange` prints the two range characters, and `ErrorKind::Regex` carries regex text. `exclude_error_reason` therefore maps each kind to a fixed string, with a fixed fallback for the `#[non_exhaustive]` rest. The `exclsentinel_p4` rows guard this, along with a `[q-b]` row that would leak `'q'` through ErrorKind's Display and a negative control showing that globset's raw text does echo the pattern.

## TDD Gate Compliance

- **RED (Task 3):** the three target tests were committed in `2a83fe3`, together with the globset dependency and compile-only stubs (`exclude_patterns` returning `Ok(GlobSet::empty())`, `with_exclude` storing the set but not filtering, no layer check). The stubs exist so the RED is an assertion failure and not a build failure. Evidence is nextest JUnit in `.gsd/tdd-evidence/04-04/` (git-ignored). Each record was classified `RED_EVIDENCE_OK` by `gsd_run check tdd-red-evidence`:
  - `task3-scan-exclude-red.json`: `sync::tests::test_scan_applies_exclude`, exit 100, failed at the `exclude = ["scratch/*"]` assert_eq. All 11 paths were returned where 8 were expected. Semantic check: the scan ran and the earlier no-pattern row passed, so this is the planned assertion.
  - `task3-invalid-exclude-red.json`: `manifest::tests::test_manifest_rejects_invalid_exclude`, exit 100, failed in `layer_error`'s `expect_err`, because `load_layer` returned `Ok` for `exclude = ["target/**", "a["]`. This is the planned behaviour assertion, not a fixture fault.
  - `task3-status-exclude-red.json`: `test_status_omits_excluded_files`, exit 100. The negative control passed, then the run failed on the scratch assertion with status exit 0 listing all three `scratch/` paths. Planned assertion.
- **GREEN:** `022f2ca`. All three targets pass, and so do the Task 1 tests.
- **Hardening:** `9152cfa` adds `test_exclude_error_reasons`. It passed on arrival. Its failing control was a scoped `cargo mutants` run (via `mac-run`, on `--re exclude` in src/manifest/mod.rs and src/sync/mod.rs): before the test, 8 of 13 mutants in `exclude_error_reason` survived. After it: 12 caught, 1 unviable, 0 missed.
- Task 1's RED and GREEN (`7c5d039` -> `30b6806`) come from the earlier session. Its records are `.gsd/tdd-evidence/04-04/task1-*.json`.

## Deviations from Plan

### Operator-directed substitution

**1. [Task 2 decision] globset 0.4.22 replaces glob 0.3.4**
- The plan's `glob::Pattern`, `MatchOptions`, `require_literal_separator` and `PatternError.msg` are replaced by `globset::GlobBuilder`, `literal_separator(true)`, `GlobSet` and `ErrorKind`-mapped reasons. The acceptance criteria were substituted as the orchestrator specified.
- **Commits:** 2a83fe3, 022f2ca

### Auto-fixed Issues

**1. [Rule 2 - Security] Range and regex glob errors could leak pattern characters**
- **Found during:** Task 3 (the API check against the globset source)
- **Issue:** `ErrorKind`'s Display for `InvalidRange` quotes two pattern characters, and `Regex` carries compiled-regex text. Using `err.kind()` Display as suggested would echo part of the configured value (D-20, T-04-12).
- **Fix:** `exclude_error_reason` maps each kind to a fixed string. Added the `[q-b]` sentinel row and `test_exclude_error_reasons`.
- **Files modified:** src/manifest/mod.rs
- **Committed in:** 022f2ca, 9152cfa

**2. [Rule 2 - Correctness] TypeSafe approval on an excluded agent-rule file**
- **Found during:** Task 3
- **Issue:** with `.agents/AGENTS.md` excluded, the rule snapshot scan finds no state. `typesafe_push_approval` would then print "TypeSafe check skipped: could not classify .agents/AGENTS.md" for a file the user excluded.
- **Fix:** `typesafe_push_approval` returns its fallback early when `engine.excludes(rel)` is true. Push never publishes an excluded file either way, because it is absent from the scan.
- **Files modified:** src/main.rs
- **Committed in:** 022f2ca

**3. [Docs] docs/SPECIFICATION.md** was not in the plan's `files_modified`. The orchestrator asked for the exclude wording to match the real semantics, and the auto_pr key was undocumented, so both were added.
- **Committed in:** e9d18b6

---

**Total deviations:** 1 operator-directed substitution and 3 additions (2 Rule 2 fixes and 1 doc update).
**Impact on plan:** All three additions serve the plan's own threat register (T-04-11, T-04-12) and its docs. No scope creep beyond that.

## Verification

- `cargo nextest run --no-tests=fail --bin ude test_scan_applies_exclude test_manifest_rejects_invalid_exclude`: 2 passed
- `cargo nextest run --no-tests=fail --test e2e_lifecycle test_status_omits_excluded_files test_auto_pr_`: 3 passed
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`: exit 0 (clippy re-run after 9152cfa)
- `cargo test` (full suite, at 022f2ca code): bin 579 passed and 1 ignored; e2e_lifecycle 170 passed
- `cargo deny check`: advisories, bans, licenses and sources ok. `cargo machete`: no unused dependencies. `mise run supply-chain`: exit 0
- Acceptance: `rg -q '^globset = ' Cargo.toml`, `rg -q 'fn with_exclude' src/sync/mod.rs`, `rg -q 'literal_separator\(true\)' src/`, `rg -q 'cfg\.sync\.auto_pr' src/main.rs` and `rg -q 'globset::' src/manifest/mod.rs` all PASS
- After the e2e runs: TMPDIR is unset (system temp, outside the checkout). `git status` shows only the four pre-existing unrelated planning changes. `git config --local` holds only the expected remote, branch, gitflow and core keys.

## Issues Encountered

- cargo deny and the supply-chain task print the known yanked serde-family warnings (serde_core/serde_derive 1.0.229) from the base lockfile. These predate this plan and are already recorded in Phase 1 verification and Phase 3 review. Not a deny failure.
- The bash guard reports ROADMAP plan-list drift for 04-01..04-03. This is pre-existing and outside 04-04's files.

## User Setup Required

None. No external service configuration is required.

## Next Phase Readiness

- TMPL-04's two remaining `[sync]` keys now take effect. Ready for 04-07.

## Self-Check: PASSED

- Files present: Cargo.toml, Cargo.lock, src/manifest/mod.rs, src/sync/mod.rs, src/main.rs, tests/e2e_lifecycle.rs, docs/SPECIFICATION.md
- Commits reachable from HEAD: 7c5d039, 30b6806, 2a83fe3, 022f2ca, e9d18b6, 9152cfa

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-12*
