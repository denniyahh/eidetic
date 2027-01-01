I found no confirmed blocking defect, but nothing here was executed: I only had file-read access, so every runner-behaviour claim below is from reading, not from a run. The nextest invocation and the filter `not binary(/_properties$/)` are valid as written and select `eidetic`, `naming` and `e2e_lifecycle`.

## 1. The in-source property tests run at half the default case count, and only on push/PR — should-fix, CONFIRMED (source), effect SUSPECTED

- `.github/workflows/full-suite.yml:39-40`: `# Property tests inside src/sync, src/sanitizer, src/audit and src/init.rs run only here.` / `PROPTEST_CASES: "128"`
- The blocks at `src/sync/mod.rs:6034`, `6367`, `15128`, `16355`, `16958`, `17118`, `src/sync/merge.rs:479`, `src/sanitizer/mod.rs:772` and `src/audit/ssh.rs:593` are bare `proptest::proptest! {` with no `proptest_config`.
- Proptest's default is 256 cases, so the variable lowers coverage to 128 for the modules issue 41 calls high priority ("Sync publishes files and the sanitizer guards what it publishes").
- `full-suite.yml:6-10` has no `schedule:`, so these never get the 1024-case nightly run that `property-tests.yml:22` gives the `*_properties` targets.
- The comment is also wrong about `src/init.rs`: a search for `proptest|property|cases` there returns nothing.

## 2. The "fails when no test runs" guard is weaker than the one it sits beside, and one test still runs nowhere — should-fix, CONFIRMED

- `full-suite.yml:54`: `nextest also fails when no test runs.` That is true only for the whole run. Deleting or `cfg`-gating every sync test leaves the job green as long as any other test runs.
- `property-tests.yml:42-46` checks each selection: `One that ran tests must not hide one that did not.` The new job has no equivalent, such as a minimum count or a required `test(/^sync::/)` match.
- `src/sanitizer/gitleaks.rs:1083`: `#[ignore = "writes the gitleaks parity corpus; run by the 02-06 parity command"]`. nextest skips ignored tests, and no workflow runs that parity command.
- `tests/e2e_lifecycle.rs:6922-6924`: `which::which("ssh-keygen").ok()` then `eprintln!("OpenSSH comparison unavailable: ssh-keygen is missing")`. The OpenSSH control is silently dropped if the binary is absent; it is present on hosted images today (minor).
- `ISSUE-41.md:26`: `Prove the job works with a deliberately failing sync test on a throwaway branch.` Nothing in the diff shows this was done.

## 3. `rust-toolchain.toml` changes every job and the pre-push hook, with no install step anywhere — should-fix, SUSPECTED

- `full-suite.yml:23-27`: the lint job's first Rust command is `rustc --version`, with no toolchain setup. It depends on the runner's rustup auto-installing `channel = "1.101.0"` plus `clippy` and `rustfmt`. Rustup 1.28.0 turned that off and 1.28.1 restored it; if it is off, the step fails.
- `property-tests.yml:137`: `phase10-tests` keeps `timeout-minutes: 10` and now also pays for the toolchain download. That job has no "Report Rust toolchain" step, so the download lands inside the test step.
- `property-tests.yml:134`: `Keep the feature checks in parallel with the wildcard run within the same time budget.` This is now false: 20 minutes against 10.
- `supply-chain.yml:46` and `scripts/hooks/pre-push:42`: cargo-deny invokes `cargo metadata`, so the `dependencies` job and every contributor's first push now download 1.101.0. An offline push fails before the hook's only offline fallback (`pre-push:47-50`, advisories only).
- `rust-toolchain.toml:1`: `CI and local builds use this version`. That holds only through rustup proxies; `Cargo.toml` has no `rust-version`, so a distro or Nix cargo ignores the pin silently.
- `.github/dependabot.yml:13` covers only `github-actions`, so nothing proposes bumps for the Rust or nextest pins.

## 4. Parallel nextest runs timing-bounded tests that the existing workflow deliberately serialises — should-fix, SUSPECTED

- `full-suite.yml:57-58` runs with default parallelism; `.config/nextest.toml` sets only the JUnit path, with no retries, slow-timeout or test groups.
- `property-tests.yml:95-97` and `:106` run the same `scan::`, `records::live_tests::` and `process::tests::test_capped_` tests with `--test-threads=1`.
- Wall-clock bounds now compete with roughly four concurrent processes at `opt-level 1`:
  - `src/sync/mod.rs:10836`: `Duration::from_secs(2)`
  - `src/profiles/tests.rs:94`: `"--kill-after=1s", "10s"`
  - `src/scan/history/tests/verification_cases.rs:75`: `Duration::from_secs(5)`
  - `src/scan/history/tests/publication.rs:8`: `DEADLINE: Duration = Duration::from_secs(15)`
- Process isolation removes the cross-thread fd inheritance behind "text file busy"; it does nothing for CPU contention. A hung test also has only the 30-minute job limit to stop it.

## 5. Supply chain: the test runner binary is pinned by version only — minor, SUSPECTED

- `mise.toml:9`: `"aqua:nextest-rs/nextest/cargo-nextest" = "0.9.155"`. There is no `mise.lock` or checksum in the tree, so integrity rests on whatever the aqua registry entry verifies at install time. The actions themselves are SHA-pinned.
- `full-suite.yml:45-48`: `jdx/mise-action` trusts the PR's own `mise.toml` and, as far as I recall, exports its default `github_token` to later steps. If so, PR-controlled test code sees a token despite `persist-credentials: false`. Under `permissions: contents: read` the impact is low.
- `mise.toml:8`: `the mise version CI pins has no short name for it`. I could not check this.

## Other statements not met (minor)

- `property-tests.yml:17`: `The property targets alone take 8 to 10 minutes on a hosted runner (#35).` Issue 35 reports 9m25s for the whole previous green job and a cancellation during the wildcard step; it gives no figure for the property targets alone.
- `full-suite.yml:2-3`: the new job re-runs everything `property-tests.yml` selects outside the property targets (`naming`, the `--bin eidetic` filters, the 52 prefixed e2e tests). That is harmless but doubles the cost, and the old selections are now redundant.

## Files read

In full:
- `REVIEW.diff`, `ISSUE-41.md`, `ISSUE-35.md`
- `.github/workflows/full-suite.yml`, `property-tests.yml`, `hygiene.yml`, `supply-chain.yml`
- `.github/dependabot.yml`, `.config/nextest.toml`
- `mise.toml`, `rust-toolchain.toml`, `Cargo.toml`
- `scripts/hooks/pre-push`, `scripts/hooks/pre-commit`
- `tests/naming.rs`
- `src/scan/history/tests/verification_cases.rs`
- `template/scratch/check-workflow-budgets.sh` (unrelated to these workflows)

In part:
- `src/profiles/tests.rs` (1-126)
- `src/scan/history/tests.rs` (60-169)
- `src/scan/history/tests/publication.rs` (1-120)
- `src/scan/history/store.rs` (290-389)
- `src/sanitizer/gitleaks.rs` (1040-1129)
- `src/sync/mod.rs` (10800-10859)
- `tests/e2e_lifecycle.rs` (30-119, 6900-6969, 14160-14209)

Everything else was pattern-searched only, including `src/init.rs`, the rest of `src/sync`, `src/sanitizer` and `src/audit`, and the docs.
