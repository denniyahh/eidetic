**No blocking defect confirmed.** I found four review findings. Hosted installation and scheduled execution remain unverified.

### 1. SUSPECTED · should-fix — Scheduled property runs may still exceed 20 minutes

- `.github/workflows/property-tests.yml:18` — `timeout-minutes: 20`
- `.github/workflows/property-tests.yml:22` — `PROPTEST_CASES: ${{ github.event_name == 'schedule' && 1024 || 128 }}`
- `tests/phase10_properties.rs:834` — `cases: ProptestConfig::default().cases.min(3),`
- `tests/phase10_properties.rs:1748` — `// The proptest! macro reapplies PROPTEST_CASES.`

The locked proptest 1.11.0 implementation reapplies the environment case count after evaluating the macro configuration. Consequently, the apparent three-case limit becomes 1,024 scheduled cases. Other macro-based limits have the same problem.

The existing manual `TestRunner` workaround at lines 1746–1757 demonstrates awareness of this behavior, but only covers three properties.

The scheduled workload needs independent hosted timing evidence. A green 128-case PR run cannot establish that the 1,024-case run fits the approved budget.

### 2. CONFIRMED · should-fix — Nextest becomes a dependency of unrelated mise tasks

- `mise.toml:9` — `"aqua:nextest-rs/nextest/cargo-nextest" = "0.9.155"`
- `.github/workflows/supply-chain.yml:44` — `install_args: cargo-deny`
- `.github/workflows/supply-chain.yml:46` — `run: mise run supply-chain`
- `README.md:203` — `mise trust && mise install && mise run install-hooks`

Mise automatically installs missing configured tools when running tasks under its default configuration.

I reproduced this with both scanners installed, an isolated configuration and offline mode. A trivial mise task attempted to install nextest and exited **1**. Removing only the new nextest declaration allowed the identical task to exit **0**.

This introduces an unrelated availability dependency for contributors running scanner and hook-installation tasks. The hosted dependency workflow is potentially affected too, although I reproduced it with mise 2026.12.21 rather than CI’s 2026.10.3.

### 3. CONFIRMED · minor — The “every test” claim excludes a sanitizer assertion

- `.github/workflows/full-suite.yml:1` — `# The lint checks and every test except the *_properties targets, which`
- `src/sanitizer/gitleaks.rs:1083` — `#[ignore = "writes the gitleaks parity corpus; run by the 02-06 parity command"]`
- `src/sanitizer/gitleaks.rs:1096–1098` — `assert_eq!(`, `found.as_deref(),`, `Some(row.rule),`

Nextest defaults to non-ignored tests. No workflow invokes this ignored test or supplies its required `EIDETIC_PARITY_DIR`.

This test performs actual scanner verdict assertions in addition to generating the corpus. A regression confined to these assertions could remain green.

Either give parity verification a dedicated invocation or qualify the coverage claim. Globally enabling ignored tests would also select an isolated history helper.

### 4. CONFIRMED · minor — The nextest executable lacks a repository-controlled integrity pin

- `mise.toml:9` — `"aqua:nextest-rs/nextest/cargo-nextest" = "0.9.155"`
- `.github/workflows/full-suite.yml:48` — `install_args: aqua:nextest-rs/nextest/cargo-nextest`
- `.github/workflows/full-suite.yml:57` — `"$(mise which cargo-nextest)" nextest run --locked --no-fail-fast \`

There is no committed `mise.lock`. Cargo’s `--locked` covers Cargo dependency resolution and provides no integrity guarantee for the downloaded nextest executable.

The [pinned mise action](https://github.com/jdx/mise-action/blob/7a4e45a543138629540c9a1616d08632b893e492/action.yml#L35-L37) supports automatic locked installation when a repository lockfile exists. Consider committing one with the relevant artifact checksums. I found no evidence that the downloaded executable is compromised or that Aqua performs no verification.

### Verification limits

- **Nextest filter verified locally.** With nextest 0.9.155, the exact expression `not binary(/_properties$/)` excluded a deliberately failing property target, ran an ordinary integration test, and caught a deliberately failing `sync::fails` unit test. Exit status was 100.
- **Rust selection verified locally.** Rustup selected 1.101.0 through the repository override. Contributors without that named toolchain acquire an additional installation requirement, including when invoking Cargo-backed dependency checks.
- **Unverified** — Clean hosted Ubuntu installation, full repository execution, nightly timing, and the throwaway-branch Actions demonstration requested by `ISSUE-41.md:26`.

No tracked files were edited.

### Files read

- `REVIEW.diff`, `ISSUE-41.md`, `ISSUE-35.md`
- `.github/workflows/{full-suite,property-tests,supply-chain,hygiene}.yml`
- `.github/dependabot.yml`, `.config/nextest.toml`, `.gitignore`
- `Cargo.toml`, `Cargo.lock`, `mise.toml`, `rust-toolchain.toml`
- `README.md`, `scripts/hooks/pre-push`
- `src/main.rs`, `src/profiles/{mod,tests}.rs`
- `src/sanitizer/gitleaks.rs`, `src/scan/history/tests.rs`, `src/scan/history/tests/verification_cases.rs`
- `src/template/mod.rs`, `src/sync/state.rs`
- `tests/e2e_lifecycle.rs`, `tests/naming.rs`, `tests/naming_properties.rs`, `tests/phase{07,08,09,10}_properties.rs`
- Installed proptest 1.11.0 `src/sugar.rs` and `src/test_runner/config.rs`
- Pinned mise-action `action.yml` and `src/index.ts`
