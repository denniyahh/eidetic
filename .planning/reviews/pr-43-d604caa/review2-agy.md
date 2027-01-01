There is **no blocking defect**.

The round-one fixes work as intended under `ubuntu-24.04`, `cargo-nextest 0.9.155`, and `mise 2026.10.3` (verified against the exact `mise 2026.10.3` release binary in a clean `env -i` environment simulating `jdx/mise-action@v5.0.1`: `mise install "$NEXTEST"` installs only `cargo-nextest@0.9.155`, `mise ls` and `mise env --json` succeed with `mise.toml`'s tools missing, `mise exec "$NEXTEST" -- cargo-nextest ...` selects mise's pinned binary ahead of a decoy earlier on `PATH` without installing `gitleaks`/`cargo-deny` or writing anything to stdout even with `MISE_LOG_LEVEL=info`). `cargo fmt --check` also passes under Rust `1.101.0`, and the edits to [property-tests.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/.github/workflows/property-tests.yml) do not disturb the workflow-script assertions in [tests.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/src/profiles/tests.rs) or [verification_cases.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/src/scan/history/tests/verification_cases.rs).

### Findings

1. **CONFIRMED — should-fix**: Guard `test(/^.../)` expressions are not scoped to the run step's filter or `binary(eidetic)`.
   - File: [.github/workflows/full-suite.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/.github/workflows/full-suite.yml#L58-L61) (lines 58–61)
   - Quoted text:
     ```yaml
          for group in 'binary(naming)' 'binary(e2e_lifecycle)' 'test(/^sync::/)' \
            'test(/^sanitizer::/)' 'test(/^audit::/)' 'test(/^init::/)' \
            'test(/^template::/)' 'test(/^manifest::/)'; do
            tests=$(mise exec "$NEXTEST" -- cargo-nextest nextest list --locked -E "$group")
     ```
   - Detail: The six `test(/^.../)` filters match across **all** binaries, including the `*_properties` targets that line 72 (`-E 'not binary(/_properties$/)'`) excludes from execution. No integration test in `tests/` defines a top-level `sync`, `sanitizer`, `audit`, `init`, `template`, or `manifest` module today, so it passes for the right reason right now; however, if any `*_properties` target later adds one, the guard would stay green even if all unit tests in `src/<module>` disappeared, while the run step would execute zero tests for that module. Intersecting with `binary(eidetic)` (or `($group) & not binary(/_properties$/)`) keeps the guard aligned with what actually runs and avoids querying every other test binary on each loop iteration.

2. **CONFIRMED — should-fix**: `rust-toolchain.toml` adds IDE-only components (`rust-analyzer`, `rust-src`) to the repo-wide minimal toolchain.
   - File: [rust-toolchain.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/rust-toolchain.toml#L4-L6) (lines 4–6)
   - Quoted text:
     ```toml
     channel = "1.101.0"
     profile = "minimal"
     components = ["clippy", "rust-analyzer", "rust-src", "rustfmt"]
     ```
   - Detail: None of the workflows cache `~/.rustup`, so every CI job that invokes `rustc` or `cargo`—both jobs in [full-suite.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/.github/workflows/full-suite.yml), both jobs in [property-tests.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/.github/workflows/property-tests.yml) (including `phase10-tests` with `timeout-minutes: 10`), and `dependencies` in [supply-chain.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/.github/workflows/supply-chain.yml) (where `cargo-deny` runs `cargo metadata`)—downloads and unpacks `rust-analyzer` (~9.3 MiB) and `rust-src` (~5.8 MiB) without ever using them. `rust-analyzer` is also a host-binary component not built for every host triple (and many editors bundle their own). Keeping `components = ["clippy", "rustfmt"]` avoids wasted CI downloads and host-target coupling.

3. **CONFIRMED — minor**: Moving `cargo-nextest` out of `mise.toml` into `install_args` makes the `mise.lock` limitation worse than stated—committing a `mise.lock` for `mise.toml` will break `full-suite.yml`.
   - File: [.github/workflows/full-suite.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/.github/workflows/full-suite.yml#L41-L50) (lines 41–42, 47–50)
   - Quoted text:
     ```yaml
      # Pinned here, not in mise.toml, where every mise task would install it.
      NEXTEST: aqua:nextest-rs/nextest/cargo-nextest@0.9.155
     ```
     ```yaml
      - uses: jdx/mise-action@7a4e45a543138629540c9a1616d08632b893e492 # v5.0.1
        with:
          version: 2026.10.3
          install_args: ${{ env.NEXTEST }}
     ```
   - Detail: `jdx/mise-action@v5.0.1` (`7a4e45a543138629540c9a1616d08632b893e492`) automatically injects `--locked` into `mise install` whenever any `mise.lock` exists in the repo. Because `cargo-nextest` is not in `mise.toml`, a `mise.lock` generated from `mise.toml` will omit it; verified with `mise 2026.10.3` that `mise install --locked aqua:nextest-rs/nextest/cargo-nextest@0.9.155` then fails (`No lockfile URL found ... (--locked mode)`). Harmless today while no `mise.lock` exists, but adding one later will require special handling for this job.

4. **CONFIRMED — minor**: The guard step relies on GitHub Actions' implicit `bash -eo pipefail` and implicit `--message-format auto` rather than stating its shell/format contract explicitly.
   - File: [.github/workflows/full-suite.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/.github/workflows/full-suite.yml#L56-L66) (lines 56–66)
   - Quoted text:
     ```yaml
      - name: Check that every test group has tests
        run: |
          for group in 'binary(naming)' 'binary(e2e_lifecycle)' 'test(/^sync::/)' \
            'test(/^sanitizer::/)' 'test(/^audit::/)' 'test(/^init::/)' \
            'test(/^template::/)' 'test(/^manifest::/)'; do
            tests=$(mise exec "$NEXTEST" -- cargo-nextest nextest list --locked -E "$group")
            if [ -z "$tests" ]; then
              echo "::error::No tests match $group"
              exit 1
            fi
          done
     ```
   - Detail: On GitHub-hosted `ubuntu-24.04`, default `run:` uses `bash --noprofile --norc -eo pipefail`, so a non-zero exit from `mise exec` or `cargo-nextest` (including `NoBinaryNameMatch` if `naming` or `e2e_lifecycle` is removed) aborts immediately, and piped stdout selects `oneline` format with `RunIgnored::Default` (omitting ignored tests and emitting 0 bytes on an empty match). However, unlike [property-tests.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/.github/workflows/property-tests.yml), this step omits `shell: bash`, `set -euo pipefail`, and `--message-format oneline`—so running the extracted block under a plain `bash -c` (as this repo's CI-guard unit tests do) would turn a tool/build error into a misleading `::error::No tests match ...` exit 1.

### Files read

- [REVIEW.diff](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/REVIEW.diff)
- [SINCE-LAST-REVIEW.diff](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/SINCE-LAST-REVIEW.diff)
- [ISSUE-41.md](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/ISSUE-41.md)
- [ISSUE-35.md](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/ISSUE-35.md)
- [.github/workflows/full-suite.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/.github/workflows/full-suite.yml)
- [.github/workflows/property-tests.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/.github/workflows/property-tests.yml)
- [.github/workflows/hygiene.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/.github/workflows/hygiene.yml)
- [.github/workflows/supply-chain.yml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/.github/workflows/supply-chain.yml)
- [rust-toolchain.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/rust-toolchain.toml)
- [mise.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/mise.toml)
- [Cargo.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/Cargo.toml)
- [.config/nextest.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/.config/nextest.toml)
- [DECISIONS.md](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/DECISIONS.md)
- [deny.toml](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/deny.toml)
- [scripts/hooks/pre-commit](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/scripts/hooks/pre-commit)
- [scripts/hooks/pre-push](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/scripts/hooks/pre-push)
- [src/profiles/tests.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/src/profiles/tests.rs)
- [src/profiles/mod.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/src/profiles/mod.rs#L345-L410)
- [src/scan/history/tests/verification_cases.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/src/scan/history/tests/verification_cases.rs)
- [src/scan/history/tests.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/src/scan/history/tests.rs#L95-L145)
- [tests/phase10_properties.rs](file:///var/tmp/agents-1000/claude-1000/s/521212960301/scratchpad/review2/snapshot/tests/phase10_properties.rs#L1740-L1795)
