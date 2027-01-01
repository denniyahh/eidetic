---
last_mapped_commit: e7b959ba762ea2c4e7a67d418d68c038f2a02ac1
last_mapped_at: 2027-01-01
---
# Codebase Concerns

**Analysis Date:** 2027-01-01

Method: static reading of the tree at `e7b959b` plus open GitHub issues. Nothing was built or run. "Confirmed in source" means the code path was read, not reproduced.

## Tech Debt

**CI runs only a selection of the tests (issue #41, highest priority):**
- Issue: `.github/workflows/property-tests.yml` runs the `*_properties` targets, `naming`, a few `--bin eidetic` filters (`records::fixtures::`, `scan::`, `records::live_tests::`, `process::tests::test_capped_`, Phase 10 guards) and four prefixes of `tests/e2e_lifecycle.rs`. No workflow runs the full suite, `cargo clippy` or `cargo fmt --check`.
- Files: `.github/workflows/property-tests.yml`, `src/sync/`, `src/sanitizer/`, `src/audit/`, `src/init.rs`, `tests/e2e_lifecycle.rs`
- Impact: The sync, sanitizer, audit, init, template, manifest and TypeSafe unit tests (about 430 `#[test]` in `src/sync/` alone) and about 207 of the 259 top-level `test_` functions in `tests/e2e_lifecycle.rs` can regress with green checks. `scripts/hooks/pre-push` runs cargo-deny only, so they depend on manual runs.
- Fix approach: Add a Linux job running `cargo test --locked` and `cargo clippy --all-targets -- -D warnings`, with its own time budget (the property jobs already sit near their 10 minute limit, see issue #35). Settle issue #38 first or run history tests single-threaded.

**Very large files:**
- Issue: `src/sync/mod.rs` is 22,177 lines, of which the inline `mod tests` starts at line 5153. `tests/e2e_lifecycle.rs` is 19,327 lines. `src/main.rs` is 2,932 lines and holds command dispatch and the TypeSafe approval flow.
- Files: `src/sync/mod.rs`, `tests/e2e_lifecycle.rs`, `src/main.rs`
- Impact: Slow review and navigation, merge conflicts.
- Fix approach: Move the sync tests to `src/sync/tests/` (the `src/scan/tests/` layout), then split remote/git plumbing, push validation and path safety into submodules. Split the e2e file by command. Keep CI name filters valid when moving tests.

**Binary-only crate, sources re-included by property tests:**
- Issue: There is no `src/lib.rs`. `tests/phase07_properties.rs`, `tests/phase08_properties.rs`, `tests/phase10_properties.rs` and `tests/naming_properties.rs` compile production files through `#[path = "../src/..."]`.
- Files: `src/main.rs`, `tests/`
- Impact: Moving a module or adding a `crate::` dependency to an included file breaks test targets. The tests exercise a second compilation of the code.
- Fix approach: Add a library target, have `src/main.rs` and the tests use it.

**Exit codes spread across `main`:**
- Issue: `std::process::exit` is called at many sites in `src/main.rs` (about 45 matching lines under `src/`).
- Files: `src/main.rs`, `src/cli/mod.rs`
- Impact: The 0/1/2 exit contract is kept by convention.
- Fix approach: Commands return a typed outcome; one mapping function and one exit site.

**Fixture-only code in the production module tree:**
- Issue: `src/records/mod.rs` puts `#[cfg_attr(not(test), allow(dead_code))]` on `model` because comparison and retention run only in tests. `taxonomy demo` (synthetic data) ships as a command.
- Files: `src/records/mod.rs`, `src/records/model.rs`, `src/taxonomy/`, `src/main.rs`
- Impact: The `allow` can hide real dead code in `model`.
- Fix approach: Gate the fixture-only items with `#[cfg(test)]` or connect them to a live path.

**Two template trees:**
- Issue: The legacy `template/` tree mirrors parts of `templates/projects/`. `test_legacy_template_mirror_matches_shipped` in `src/template/mod.rs` pins four files byte for byte (`LEGACY_MIRROR`). The hook copies under `template/scripts/hooks/` are outside that list. `template/scratch/ci-mac.sh` and `check-workflow-budgets.sh` exist only in the legacy tree.
- Files: `template/`, `templates/projects/`, `src/template/mod.rs`
- Impact: Edits can land in one copy. That unpinned test is also outside CI.
- Fix approach: Retire `template/`, or add the hooks to `LEGACY_MIRROR`.

**Stale backlog and docs:**
- Issue: `docs/BACKLOG.md` item 1 calls TypeSafe pipeline wiring a placeholder, but `src/main.rs` runs it during `sync push` (`typesafe_push_approval`). The proposed `[sync.semantic]` configuration does not exist: endpoint and model are literals in `src/semantic/mod.rs`. `README.md` line 101 advertises Linux, macOS and Windows.
- Files: `docs/BACKLOG.md`, `README.md`, `src/semantic/mod.rs`
- Impact: Planning can start from wrong assumptions.
- Fix approach: Update the backlog item; state platform support per feature.

**Open issues whose fixes appear merged:**
- Issue: Phase 09 fix commits address selected-executable changes, project label proof and catalog-before-body staging (issues #24 to #26), and `docs/SPECIFICATION.md` covers uncertain baseline recovery (#27), yet those issues are open.
- Files: `src/scan/history/store.rs`, `docs/SPECIFICATION.md`
- Impact: The issue list overstates open defects.
- Fix approach: Re-verify each and close. This audit did not run them.

**Vendored gitleaks config uses deprecated syntax:**
- Issue: `# TODO: change to [[allowlists]]`.
- Files: `src/sanitizer/rules/gitleaks.toml` (line 21)
- Impact: Breaks if upstream drops the old key. Refresh is manual.
- Fix approach: Script a vendor refresh pinned to a gitleaks tag.

## Known Bugs

**Unreadable project override counts as missing (issue #20, confirmed in source, high):**
- Symptoms: `sync push` can publish the file an override protects.
- Files: `src/sync/mod.rs` (`check_for_override` uses `Path::exists()`)
- Trigger: Remove search permission on a directory under `.eidetic/overrides/`.
- Workaround: Keep override directories readable.
- Fix approach: Mirror `checked_agent_override`, which returns an error. Add an e2e push test with a readable control.

**One symlinked managed file stops the whole scan:**
- Symptoms: `scan_project_capturing_rules` propagates the `read_if_present` refusal with `?`, so status, pull and push fail for all managed files.
- Files: `src/sync/mod.rs`
- Trigger: e.g. `.agents/AGENTS.md` as a link to another file (confirmed in source).
- Workaround: Replace the link with a regular file, or exclude the path.

**History cannot be first created under a setgid parent (issue #31, confirmed in source):**
- Symptoms: The first `scan --save` returns `history.invalid`.
- Files: `src/scan/history/store.rs` (`EntryMode::PrivateDirectory` requires mode exactly `0700`; a new directory inherits setgid)
- Workaround: Clear setgid on the state parent.

**Parallel `cargo test` can fail with `history.busy` (issue #38, reported, cause unverified):**
- Files: `src/scan/history/tests.rs`, `src/scan/history/tests/generated_history_cases.rs`
- Workaround: `--test-threads=1` or nextest.

**Reported, not re-checked in this audit:**
- Ordinary project paths withheld as secrets (issue #17), in `src/scan/projects.rs`. Fails safe with `partial` coverage.
- User-service comparison reports `different-population` when `XDG_RUNTIME_DIR` is replaced (issue #32), in `src/scan/services.rs`.

## Security Considerations

**Clone URL passed without `--` (issue #42, low):**
- Risk: `ensure_remote_repo` runs `git clone --depth 1 -b <branch> <remote_url> <target>`. A URL starting with `-` is parsed as an option. `sync.central_repo` can come from a project's manifest.
- Files: `src/sync/mod.rs` (`ensure_remote_repo`), `src/manifest/mod.rs`
- Current mitigation: Only push runs `ls-remote` (which uses `--`) first; `init`, `sync status` and `sync pull` reach the clone directly. Run directly with git 2.98.0, `--upload-pack=<command>` and `--bare` both failed without running a command. Other options were not tried.
- Recommendations: Insert `--`, and test a dash-prefixed URL against a normal control.

**Check-then-write on managed paths:**
- Risk: Symlink checks are separate from the path-based write or rename, so a link planted in between can redirect it.
- Files: `src/sync/mod.rs` (`refuse_symlink_under`, `validate_safe_write_target`), `src/sync/staging.rs`, `src/init.rs`
- Current mitigation: Pre-flight refusal over all targets, re-check at staging. `src/init.rs` states the check is not race-safe. No `openat`/`O_NOFOLLOW` use was found in `src/`.
- Recommendations: Directory-handle-relative operations (cap-std or rustix).

**Agent rules leave the machine when TypeSafe is configured:**
- Risk: With `TYPESAFE_API_KEY` set, `sync push` sends the original and candidate `AGENTS.md` text to `https://api.typesafe.ai`.
- Files: `src/semantic/mod.rs`, `src/main.rs`
- Current mitigation: Opt-in by key; pre-send refusal (`typesafe_send_refusal`); key and body on curl stdin; `curl -q`; timeouts; confidence and margin thresholds.
- Recommendations: Keep the opt-in documented. Depends on a `curl` found on `PATH`.

**Generated projects' pre-commit does not require a secret scan:**
- Risk: The hook runs the global pre-commit if one is executable; otherwise commits pass unscanned.
- Files: `templates/projects/generic/hooks/pre-commit`, `template/scripts/hooks/pre-commit`
- Current mitigation: This repository's own `scripts/hooks/pre-commit` uses pinned gitleaks and fails closed.
- Recommendations: Have the template hook scan staged changes, or say plainly that it does not.

**Toolchain binaries are executed during scan (accepted):**
- Risk: `scan` runs `rustc --version` from each real toolchain in the home (T-08-20, accepted by the operator 2026-12-25).
- Files: `src/scan/tools.rs`, `.planning/phases/08-system-discovery/08-SECURITY.md`
- Current mitigation: Cleared environment, run from `/`, linked toolchains skipped.
- Recommendations: Revisit if scans run over untrusted homes.

## Performance Bottlenecks

No bottleneck has been measured. Candidates:

**Repeated CLI launches in property tests:**
- Problem: CI property jobs run near their 10 minute limit (issue #35).
- Files: `tests/phase10_properties.rs`, `.github/workflows/property-tests.yml`
- Cause: Properties launch the binary repeatedly.
- Improvement path: Call a library target directly for pure invariants; keep a smaller CLI set.

**Subprocess git plumbing in sync:**
- Problem: Remote operations spawn `git` repeatedly and serialize on a cache lock with a 10 second acquire timeout.
- Files: `src/sync/mod.rs`, `src/process.rs`
- Cause: External `git`/`gh` by design.
- Improvement path: Measure before changing.

## Fragile Areas

**Push path validation:**
- Files: `src/sync/mod.rs` (`push_updates`, `stage_publication`, `validate_committed_tree`, `push_direct`, `push_pr_branch`), `src/sync/staging.rs`
- Why fragile: Many guards against hooks and config in the cache checkout must agree.
- Safe modification: Reproduce with a failing control first, then run the full suite locally (CI does not run these tests).
- Test coverage: Large inline suite in `src/sync/mod.rs`.

**History store and comparison:**
- Files: `src/scan/history/store.rs`, `src/scan/history/compare.rs`, `src/scan/history/codec.rs`
- Why fragile: Publication order, exact mode checks, and absence proofs; reviews found several false-removal cases (issues #24, #29).
- Safe modification: Keep body-then-catalog order; treat missing evidence as unknown; extend `tests/phase09_properties.rs` and `src/scan/history/tests/`.

**Diff and profile-edit eligibility:**
- Files: `src/profiles/diff.rs`, `src/profiles/evidence.rs`, `src/profiles/diff/report.rs`, `src/profiles/edit.rs`
- Why fragile: `diff` and `profiles edit` must agree on mapping uniqueness and provider evidence; issues #36, #37, #39 and #40 were all review findings here.
- Safe modification: Test both commands for each rule, with an eligible positive control.

**Sanitizer thresholds:**
- Files: `src/sanitizer/entropy.rs`, `src/sanitizer/gitleaks.rs`, `src/sanitizer/mod.rs`
- Why fragile: Threshold and boundary tables, shared by sync and by saved or displayed identifiers.
- Safe modification: Keep known-positive and known-negative samples for every change.

**Text-matched CI selections:**
- Files: `.github/workflows/property-tests.yml`, `src/profiles/tests.rs`
- Why fragile: Renaming a test or module can drop it from a prefix filter while other matches keep the step green.
- Safe modification: A full-suite job removes the dependency.

## Scaling Limits

**History store:**
- Current capacity: 8 MiB catalog, 10,000 captures, 10,000 baselines, 64 MiB per body (`src/scan/history/store.rs`).
- Limit: Saves fail with `history.limit`. `history` offers only `list`, `baseline` and `compare` (`src/cli/mod.rs`), with no delete or prune. Issue #33 estimates about 98 saves for a 64-root, depth-12 scope from two measurements.
- Scaling path: Smaller retained evidence or a retention command.

**Orphan bodies:**
- An interruption between body install and catalog replacement leaves an unreferenced body; no collector was found (`src/scan/history/store.rs`, `publish`).

## Dependencies at Risk

**Vendored gitleaks rules:**
- Risk: Manual refresh, deprecated syntax.
- Impact: Detection ages.
- Migration plan: Scripted refresh from a pinned tag (`src/sanitizer/rules/`).

No other at-risk dependency was identified; advisories are checked weekly by `.github/workflows/supply-chain.yml`.

## Missing Critical Features

**Full-suite and lint CI:**
- Problem: See Tech Debt.
- Blocks: Trusting a green PR as a regression check.

**History retention:**
- Problem: No way to delete captures.
- Blocks: Long-running monitoring (Phase 11) that saves repeatedly.

**Per-file refusal status in sync:**
- Problem: `SyncStatus` has no refused variant.
- Blocks: Partial sync when one file is a symlink or unreadable.

**Non-Linux history:**
- Problem: Saved history, observed copy and project scanning are Linux only (`src/scan/mod.rs`, `src/scan/projects.rs`).
- Blocks: Cross-platform comparison.

## Test Coverage Gaps

**Tests outside CI:**
- What's not tested: Sync, sanitizer, audit, init and TypeSafe behaviour on PRs.
- Files: `src/sync/mod.rs`, `src/sanitizer/`, `src/audit/`, `src/init.rs`, `tests/e2e_lifecycle.rs`
- Risk: Data-publishing and security regressions merge unnoticed.
- Priority: High

**Generated hook behaviour:**
- What's not tested: No dedicated suite for commit-msg, branch protection and pre-push scrubbing (`docs/BACKLOG.md` item 2; `tests/hooks_chaining.rs` does not exist).
- Files: `templates/projects/generic/hooks/`
- Risk: Broken hooks ship to projects.
- Priority: Medium

**Windows and macOS:**
- What's not tested: All workflows run on `ubuntu-24.04`. The Windows null device path in `src/process.rs` is marked as never run.
- Files: `src/process.rs`, `src/sync/`
- Risk: Platform-specific breakage despite the README claim.
- Priority: Medium

**Live remotes:**
- What's not tested: Real `gh` authentication, rate limits and PR creation (`docs/BACKLOG.md` item 3).
- Files: `src/sync/mod.rs`
- Risk: Offline fixtures miss real failure modes.
- Priority: Low

---

*Concerns audit: 2027-01-01*
