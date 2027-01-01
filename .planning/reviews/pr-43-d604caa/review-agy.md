There is **no blocking defect** that prevents PR or push runs of `full-suite.yml` or `property-tests.yml` from executing on `ubuntu-24.04` (toolchain `1.101.0` auto-installs, `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` both pass on `1.101.0`, `mise 2026.10.3` installs `aqua:nextest-rs/nextest/cargo-nextest@0.9.155` and resolves `mise which cargo-nextest`, and `-E 'not binary(/_properties$/)'` partitions the crate's exact targets into `eidetic`, `e2e_lifecycle`, and `naming` vs. the five `*_properties` targets). Note that the full runtime test suite was not executed end-to-end inside this non-git snapshot.

Below are 5 findings (4 `should-fix`, 1 `minor`).

---

### 1. [CONFIRMED] [should-fix] Adding `cargo-nextest` to `mise.toml` causes `supply-chain.yml`'s `dependencies` job (and offline `mise run supply-chain`) to download it uncached and unauthenticated

- **Locations & quotes:**
  - [mise.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/mise.toml#L9): `"aqua:nextest-rs/nextest/cargo-nextest" = "0.9.155"`
  - [.github/workflows/supply-chain.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/.github/workflows/supply-chain.yml#L41-L46):
    ```yaml
      - uses: jdx/mise-action@7a4e45a543138629540c9a1616d08632b893e492 # v5.0.1
        with:
          version: 2026.10.3
          install_args: cargo-deny
      - name: Advisories, bans, licenses, sources
        run: mise run supply-chain
    ```
- **Evidence:** Reproduced with exact `mise 2026.10.3` in an isolated `MISE_DATA_DIR`: after `mise install cargo-deny`, running `mise run --dry-run supply-chain` prints:
  ```text
  mise gitleaks@8.30.1 ⇢ would install
  mise aqua:nextest-rs/nextest/cargo-nextest@0.9.155 ⇢ would install
  ```
- **Impact:** `supply-chain.yml`'s `dependencies` job restricts `jdx/mise-action` via `install_args: cargo-deny`, then invokes `mise run supply-chain`. By default `mise run` auto-installs every missing tool in `[tools]`, so `dependencies` now downloads `cargo-nextest@0.9.155` (12.4 MB) on every run outside `jdx/mise-action`—bypassing its cache and running **without `GITHUB_TOKEN`** in that step's environment, exposing the job to GitHub's 60 req/hr unauthenticated rate limit on shared `ubuntu-24.04` runners. Locally, any contributor running `mise run supply-chain` offline without `cargo-nextest` installed hits a network install attempt. (`scripts/hooks/pre-commit` and `scripts/hooks/pre-push` are unaffected because they call `mise which` directly, and `cargo-deny` was verified not to invoke `cargo`.)

---

### 2. [CONFIRMED] [should-fix] Raising `property-tests` from 10 to 20 minutes still fails `ISSUE-35.md`'s scheduled-case-count requirement

- **Locations & quotes:**
  - [ISSUE-35.md](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/ISSUE-35.md#L5): `"Cover wildcard and dedicated property runs, independent CLI selections, the scheduled case count, and failure of empty or unsuccessful selections."`
  - [.github/workflows/property-tests.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/.github/workflows/property-tests.yml#L17-L22):
    ```yaml
    # The property targets alone take 8 to 10 minutes on a hosted runner (#35).
    timeout-minutes: 20
    env:
      # CLI properties launch the test binary repeatedly. Keep debug assertions and case counts.
      CARGO_PROFILE_TEST_OPT_LEVEL: "1"
      PROPTEST_CASES: ${{ github.event_name == 'schedule' && 1024 || 128 }}
    ```
  - [tests/phase10_properties.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/tests/phase10_properties.rs#L1748-L1749):
    ```rust
    // The proptest! macro reapplies PROPTEST_CASES. Cap these CLI tests
    // after reading the environment so the CI budget also holds at night.
    ```
  - [tests/phase10_properties.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/tests/phase10_properties.rs#L144) (`.min(24)`), [L603](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/tests/phase10_properties.rs#L603) (`.min(6)`), [L834](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/tests/phase10_properties.rs#L834) (`.min(3)`), [L1786](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/tests/phase10_properties.rs#L1786) (`.min(12)`), [L2722](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/tests/phase10_properties.rs#L2722) (`cases: 8`).
- **Evidence:** Confirmed in [sugar.rs](file:///home/denniyahh/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/proptest-1.11.0/src/sugar.rs#L160) (`contextualize_config($config.clone())`): `proptest!` overwrites `config.cases` with `PROPTEST_CASES` after `#![proptest_config(...)]` is evaluated. Thus on `schedule` (`PROPTEST_CASES=1024`), every `proptest!` block across all five `*_properties` targets—including the 5 `phase10_properties` blocks that attempted to cap `cases` inside `#![proptest_config(...)]`—scales up 8× (only the 3 `run_issue37_property` functions at lines 1762, 1769, 1779 actually enforce a cap).
- **Impact:** If the property targets already take 8–10 minutes at `PROPTEST_CASES=128`, a 2× timeout increase (to 20 minutes) cannot absorb an 8× nightly workload; scheduled runs will still time out and skip the subsequent dedicated targets and CLI checks. Additionally, `full-suite.yml` has no `schedule` trigger, so the property tests in `src/sync`, `src/sanitizer`, and `src/audit` never get the scheduled 1024-case run.

---

### 3. [CONFIRMED] [should-fix] `full-suite.yml` stays green if an entire test binary or module compiles zero tests

- **Locations & quotes:**
  - [.github/workflows/full-suite.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/.github/workflows/full-suite.yml#L53-L58):
    ```yaml
      # nextest gives each test its own process. Under a parallel `cargo test`, history
      # tests can fail with history.busy (#38). nextest also fails when no test runs.
      - name: Run every test outside the property targets
        run: |
          "$(mise which cargo-nextest)" nextest run --locked --no-fail-fast \
            -E 'not binary(/_properties$/)'
    ```
  - Compare [.github/workflows/property-tests.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/.github/workflows/property-tests.yml#L42-L45):
    ```yaml
      # Each target prints its own result line. One that ran tests must not hide one that did not.
      if grep -Eq '^test result: ok[.] 0 passed;' "$results"; then
        echo "::error::A property target ran no tests"
        exit 1
      fi
    ```
- **Evidence:** Reproduced with `cargo-nextest 0.9.155` using synthetic metadata for this crate's exact targets (`eidetic`, `e2e_lifecycle`, `naming`, and the five `*_properties` targets): when `eidetic::e2e_lifecycle` reports 0 tests while `eidetic` and `naming` pass, `cargo-nextest nextest run --no-fail-fast -E 'not binary(/_properties$/)'` exits `0` (green). It only exits `4` when zero tests match across **all** binaries combined.
- **Impact:** Unlike `property-tests.yml` (which checks every target's result line and has guard tests in [src/profiles/mod.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/src/profiles/mod.rs#L352) and [src/scan/history/tests/verification_cases.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/src/scan/history/tests/verification_cases.rs#L116)), a broken `#[cfg(...)]`, accidental `#[ignore]`, or empty `tests/e2e_lifecycle.rs` / `tests/naming.rs` / `src/sync` test suite is silently masked as long as any other non-`*_properties` binary runs at least one test. (Note also that `cargo-nextest` never runs doctests; none exist today because there is no `src/lib.rs`, and the only two `#[ignore]` tests in the tree are `publication_child`—spawned by publication tests—and `test_dump_parity_corpus`.)

---

### 4. [CONFIRMED] [should-fix] Supply-chain gap: `mise.toml` pins tool versions without a `mise.lock` digest lockfile while `jdx/mise-action` caches extracted binaries

- **Locations & quotes:**
  - [mise.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/mise.toml#L6-L9):
    ```toml
    gitleaks = "8.30.1"
    cargo-deny = "0.20.2"
    # The full name, because the mise version CI pins has no short name for it.
    "aqua:nextest-rs/nextest/cargo-nextest" = "0.9.155"
    ```
  - [.github/workflows/full-suite.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/.github/workflows/full-suite.yml#L45-L48):
    ```yaml
      - uses: jdx/mise-action@7a4e45a543138629540c9a1616d08632b893e492 # v5.0.1
        with:
          version: 2026.10.3
          install_args: aqua:nextest-rs/nextest/cargo-nextest
    ```
- **Evidence:** No `mise.lock` exists in the repository. While `mise tool aqua:nextest-rs/nextest/cargo-nextest` reports `Security: checksum (sha256)`, `aqua` fetches that checksum file dynamically from the same mutable GitHub release tag at install time rather than checking a repository-pinned digest. Without `mise.lock`, `jdx/mise-action@v5` does not run `--locked` and caches installed executables (`~/.local/share/mise`) by default (`cache: true`) without re-verifying restored binaries against committed hashes.
- **Impact:** A re-tagged or compromised upstream release that updates both tarball and release checksum file is accepted silently, and restored CI caches are trusted without hash verification. (Workflow action SHAs, `persist-credentials: false`, `permissions: contents: read`, and `cargo --locked` are all properly set.)

---

### 5. [CONFIRMED] [minor] Inaccurate comment on `src/init.rs` property tests, plus uncached/offline side effects of `rust-toolchain.toml`

- **Locations & quotes:**
  - [.github/workflows/full-suite.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/.github/workflows/full-suite.yml#L39):
    ```yaml
      # Property tests inside src/sync, src/sanitizer, src/audit and src/init.rs run only here.
    ```
  - [rust-toolchain.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/rust-toolchain.toml#L3-L6):
    ```toml
    [toolchain]
    channel = "1.101.0"
    profile = "minimal"
    components = ["clippy", "rustfmt"]
    ```
  - [ISSUE-41.md](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/ISSUE-41.md#L28): `"Prove the job works with a deliberately failing sync test on a throwaway branch."`
- **Evidence & impact:**
  1. [src/init.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/src/init.rs#L827-L1213) has **zero** property tests (`proptest` does not appear in the file; it has 7 plain `#[test]` functions).
  2. `rust-toolchain.toml` causes all four Rust CI jobs (`full-suite.yml` `lint` & `tests`, `property-tests.yml` `property-tests` & `phase10-tests`) to auto-download `1.101.0` + `clippy` + `rustfmt` from `static.rust-lang.org` on every `ubuntu-24.04` run without caching or retry—including on the three test jobs that never run `clippy` or `rustfmt`, and cutting into `phase10-tests`'s 10-minute timeout. Locally, `profile = "minimal"` without `rust-src` drops `rust-analyzer` stdlib support until contributors manually add `rust-src` to `1.101.0`, and breaks offline `cargo` builds on machines without `1.101.0` preinstalled.
  3. [ISSUE-41.md](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/ISSUE-41.md#L28)'s throwaway-branch failing-sync-test verification cannot be verified from the diff alone (marked unverified).

---

### Files Read

- [REVIEW.diff](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/REVIEW.diff)
- [ISSUE-41.md](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/ISSUE-41.md)
- [ISSUE-35.md](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/ISSUE-35.md)
- [.github/workflows/full-suite.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/.github/workflows/full-suite.yml)
- [.github/workflows/property-tests.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/.github/workflows/property-tests.yml)
- [.github/workflows/hygiene.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/.github/workflows/hygiene.yml)
- [.github/workflows/supply-chain.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/.github/workflows/supply-chain.yml)
- [.github/dependabot.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/.github/dependabot.yml)
- [.github/secret_scanning.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/.github/secret_scanning.yml)
- [.config/nextest.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/.config/nextest.toml)
- [Cargo.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/Cargo.toml)
- [mise.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/mise.toml)
- [rust-toolchain.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/rust-toolchain.toml)
- [deny.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/deny.toml)
- [DECISIONS.md](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/DECISIONS.md)
- [README.md](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/README.md)
- [scripts/hooks/pre-commit](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/scripts/hooks/pre-commit)
- [scripts/hooks/pre-push](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/scripts/hooks/pre-push)
- [scripts/check-personal-artifacts.sh](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/scripts/check-personal-artifacts.sh)
- [src/init.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/src/init.rs)
- [src/profiles/tests.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/src/profiles/tests.rs)
- [src/profiles/mod.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/src/profiles/mod.rs)
- [src/scan/history/store.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/src/scan/history/store.rs)
- [src/scan/history/tests.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/src/scan/history/tests.rs)
- [src/scan/history/tests/publication.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/src/scan/history/tests/publication.rs)
- [src/scan/history/tests/verification_cases.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/src/scan/history/tests/verification_cases.rs)
- [src/sanitizer/gitleaks.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/src/sanitizer/gitleaks.rs)
- [src/sanitizer/entropy.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/src/sanitizer/entropy.rs)
- [tests/e2e_lifecycle.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/tests/e2e_lifecycle.rs)
- [tests/naming.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/tests/naming.rs)
- [tests/phase10_properties.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review/snapshot/tests/phase10_properties.rs)
- [sugar.rs](file:///home/denniyahh/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/proptest-1.11.0/src/sugar.rs)
- [config.rs](file:///home/denniyahh/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/proptest-1.11.0/src/test_runner/config.rs)
