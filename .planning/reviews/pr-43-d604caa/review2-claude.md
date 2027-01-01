I found no blocking defect. This was a static read only, since I have no shell here: nothing was executed, and I saw no evidence of a hosted run of the new `mise exec` form.

## Findings

**1. SUSPECTED, should-fix: `mise exec` installs the `mise.toml` tools in the tests job** — `.github/workflows/full-suite.yml:61` and `:71`

> `tests=$(mise exec "$NEXTEST" -- cargo-nextest nextest list --locked -E "$group")`

- `mise exec` builds its toolset from `mise.toml` plus the argument, and by default (`exec_auto_install`) installs whatever is missing.
- The action step installed only nextest, so the first guard iteration would also download gitleaks 8.30.1 and cargo-deny 0.20.2.
- That download happens in a plain `run` step, after the action's cache is keyed and possibly without its GitHub token. It adds a network and rate-limit failure mode to the guard.
- The tests then run with both tools on `PATH`. I found no test that depends on this: doctor tests use a fixture `PATH` and the sanitizer uses vendored rules.
- It is the reverse of what line 41 claims: `# Pinned here, not in mise.toml, where every mise task would install it.`
- This rests on my reading of mise's behaviour, not a run against 2026.10.3. Setting `MISE_EXEC_AUTO_INSTALL: "false"` in the job env, or resolving the binary once with `mise where "$NEXTEST"`, would avoid it.

**2. CONFIRMED, should-fix: editor components are now in the toolchain every CI job installs** — `rust-toolchain.toml:6`

> `components = ["clippy", "rust-analyzer", "rust-src", "rustfmt"]`

- This was added since round one. The file applies to every `cargo` call in every workflow, not just `full-suite`.
- `phase10-tests` has no toolchain step and still has `timeout-minutes: 10` (`property-tests.yml:137`). Unless the runner image already ships exactly 1.101.0, rustup downloads the toolchain plus these components inside its one timed step.
- That is the budget ISSUE-35 is about. The size of the cost is unmeasured.
- Neither component is used by CI, and the header says the file is for "CI and local builds".
- Separately, the pin silently moves the existing property jobs from the runner's stable Rust to 1.101.0. That is probably wanted, but it is a change to workflows the diff otherwise barely touches.

**3. CONFIRMED, minor: the guard covers only six of the binary's modules and accepts one test** — `full-suite.yml:58-60`

> `for group in 'binary(naming)' 'binary(e2e_lifecycle)' 'test(/^sync::/)' \`

- The shell behaviour is correct. The default `bash -e` aborts on a failed command substitution in an assignment, there is no pipe to need `pipefail`, and the quoting is right.
- All eight groups exist today: `init` has 7 tests, `template` 18, `manifest` 9.
- Modules that also run only in this job are unguarded: `tests::` in `src/main.rs` (16), `semantic`, `taxonomy`, and `process` outside `test_capped_`.
- `[ -z "$tests" ]` passes if `sync` drops from 434 tests to one.
- Each iteration re-invokes cargo and lists every test binary, eight times.

**4. CONFIRMED, minor: the nextest pin now exists only in the workflow** — `full-suite.yml:42`

> `NEXTEST: aqua:nextest-rs/nextest/cargo-nextest@0.9.155`

- `.config/nextest.toml:4` still tells developers to use `cargo nextest run` for RED evidence.
- `mise.toml:3` still says `mise install` is the first-use setup, and that no longer provides nextest.
- Nothing documents the CI command for local use, so local runs use whatever nextest version is installed.

## Checked and found sound

- **Filter expressions:** `not binary(/_properties$/)` excludes exactly the five property targets and keeps `eidetic`, `naming` and `e2e_lifecycle`.
- **Ignored helper under nextest:** the `publication_child` helper is spawned through `current_exe` with `--ignored --exact`, which works under nextest.
- **Embedded workflow tests:** the tests that embed `property-tests.yml` (`src/profiles/tests.rs`, `verification_cases.rs`) parse only step bodies, so the timeout and comment edits do not affect them.
- **Naming test:** `tests/naming.rs` scans tracked files, and the two new files contain nothing it rejects.
- **`PROPTEST_CASES: "256"`:** the in-source blocks in `sync`, `sanitizer` and `audit` set no explicit case count, so the variable takes effect. The "run only here" comment is accurate.
- **`install_args: ${{ env.NEXTEST }}`:** job-level `env` is available in a step's `with`.
- **Toolchain version:** 1.101.0 is consistent with the release cadence for late December 2026.

## Not verified

- That `cargo-nextest` 0.9.155 resolves through the aqua backend on mise 2026.10.3.
- That `nextest list` prints nothing to stdout for a zero-match filter. I believe it does; if not, the guard can never fire.

## Files read

- `REVIEW.diff`, `SINCE-LAST-REVIEW.diff`, `ISSUE-41.md`, `ISSUE-35.md`
- `.github/workflows/full-suite.yml`, `property-tests.yml`, `supply-chain.yml`, `hygiene.yml`
- `mise.toml`, `rust-toolchain.toml`, `.config/nextest.toml`, `Cargo.toml`
- `src/scan/history/tests/verification_cases.rs`
- `src/scan/history/tests/publication.rs` (lines 1-70)
- `tests/naming.rs` (lines 1-135)
- `tests/e2e_lifecycle.rs` (lines 6190-6389 and 6640-6739)
- Grep matches only, not full reads: `src/profiles/tests.rs`, `src/main.rs`, `src/init.rs`, and repo-wide searches of `*.rs` and the docs for proptest, ignore, PATH, mise and workflow references.
