---
last_mapped_commit: 4c989438704756ce0fc9ee95f24d3f493f6606d3
last_mapped_at: 2026-11-21
---
# Testing Patterns

**Analysis Date:** 2026-11-21

## Test Framework

**Runner:**
- Rust built-in test harness, run via `cargo test` or cargo-nextest.
- Config: `.config/nextest.toml` (JUnit at `target/nextest/default/junit.xml`, used as TDD RED evidence; plain `cargo test` output is not accepted as RED evidence).

**Assertion Library:**
- `assert!`, `assert_eq!` with a context message (`"{err}"`); `proptest` 1.6 (dev-dependency) for property tests.

**Run Commands:**
```bash
cargo nextest run                       # Run all tests
cargo nextest run --bin ude <filter>    # Unit tests, JUnit RED evidence
cargo test --test e2e_lifecycle         # End-to-end suite only
cargo llvm-cov                          # Coverage (operator rule; not configured in repo)
```
- No CI workflow runs tests; run them locally before pushing.

## Test File Organization

**Location:**
- Unit tests co-located in `#[cfg(test)] mod tests` at the bottom of each module (`src/sync/mod.rs:4219`, `src/sync/state.rs:342`, `src/sanitizer/mod.rs:342`, `src/main.rs:1889`).
- One integration test file driving the built binary: `tests/e2e_lifecycle.rs` (114 tests).

**Naming:**
- `test_<behaviour_in_words>` (`test_refuse_symlink_under_checks_parents_below_root_only`, `test_fixture_commands_stop_git_discovery_at_the_temp_dir`); property tests `prop_<property>` (`prop_no_partial_substring_corruption`). Names describe behaviour, never review rounds.

**Structure:**
```
src/<module>/mod.rs     # #[cfg(test)] mod tests { use super::*; ... }
tests/e2e_lifecycle.rs  # binary-level lifecycle tests
```
- Counts: `src/sync/mod.rs` 378 tests, `src/sanitizer/*` 58, `src/process.rs` 14, `src/sync/state.rs` 13, `src/sync/merge.rs` 13.

## Test Structure

**Suite Organization:**
```rust
#[cfg(unix)]
#[test]
fn test_refuse_symlink_under_checks_parents_below_root_only() {
    let temp = tempdir().unwrap();
    // Negative control: a regular path is accepted.
    refuse_symlink_under(&real, &real.join("hooks/pre-push")).unwrap();
    // ...then the failing case, asserting on the message text:
    let err = refuse_symlink_under(&real, &real.join("hooks/pre-push")).unwrap_err();
    assert!(err.contains("symlink"), "{err}");
}
```
(`src/sync/mod.rs` ~line 4226)

**Patterns:**
- Setup: `tempfile::tempdir()` per test; the `TempDir` guard owns cleanup (dropped at test end).
- Every guard test includes a negative control (a case that must pass) beside the case that must fail.
- Assert on error text (`err.contains(...)`), not only `is_err()`.
- Byte-level non-mutation checks: `assert_eq!(fs::read(&path).unwrap(), garbage, "state.json was modified")` (`src/sync/state.rs:405`).
- Platform-specific tests gated `#[cfg(unix)]`.

## Mocking

**Framework:** None (no mocking crate). Use real git in hermetic temp repos and `#[cfg(test)]` seams.

**Patterns:**
```rust
/// The only git Command constructor in this file
fn scrubbed_git(dir: &Path, global_config: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.current_dir(dir);
    for name in FIXTURE_GIT_LOCAL_ENV_VARS { cmd.env_remove(name); }
    cmd.env("GIT_CONFIG_GLOBAL", global_config)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
        .stdin(Stdio::null());
    cmd
}
```
(`tests/e2e_lifecycle.rs` ~line 42; unit-test twin `GitFixture::cmd` in `src/sync/mod.rs` tests uses `process::GIT_LOCAL_ENV_VARS`)
- Invoke the binary only through `ude_command(bin)` (`tests/e2e_lifecycle.rs:31`), which removes `TYPESAFE_API_KEY` and sets `GIT_CEILING_DIRECTORIES`; a test asserts this (`tests/e2e_lifecycle.rs:2844`).
- Test seams: `#[cfg(test)]` items in production modules (`src/sync/mod.rs:147,511`, `src/sanitizer/gitleaks.rs:18,149-161`); deterministic `SeededChars` for entropy tests (`tests/e2e_lifecycle.rs:5806` comment).

**What to Mock:**
- Remote/network services (TypeSafe semantic API): remove the key so the code takes its offline path.
- Git identity/config: a fixture gitconfig (`FIXTURE_GITCONFIG`).

**What NOT to Mock:**
- git itself, the filesystem, and the `ude` binary — use real ones inside temp dirs.
- Never mutate process-global env (`std::env::set_var`); set env on the spawned `Command`.

## Fixtures and Factories

**Test Data:**
```rust
const FIXTURE_GITCONFIG: &str =
    "[user]\n\tname = UDE Tester\n\temail = tester@example.com\n[commit]\n\tgpgsign = false\n";

struct GitFixture { _home: tempfile::TempDir, gitconfig: PathBuf }
impl GitFixture {
    fn run(&self, dir: &Path, args: &[&str]) { run_checked(self.cmd(dir), args); }
    fn output(&self, dir: &Path, args: &[&str]) -> String { /* trimmed stdout */ }
}
```
- `run_checked` panics with the git args and stderr on failure (`tests/e2e_lifecycle.rs` ~line 70).

**Location:**
- Inline in each test module; no shared fixtures directory. Templates under `templates/` and `template/` are read as real inputs.

## Coverage

**Requirements:** None enforced (no coverage tooling configured).

**View Coverage:**
```bash
cargo llvm-cov --html
```

## Test Types

**Unit Tests:**
- Module-internal behaviour: sync merge/state/staging, sanitizer rules and entropy, process timeouts, audit checks.

**Integration Tests:**
- `tests/e2e_lifecycle.rs`: drives the compiled `ude` binary (init, sync push/pull/resolve, doctor) against hermetic temp repos and remotes.

**E2E Tests:**
- Same as integration (binary-level); no separate framework.

**Property Tests:**
- `proptest::proptest! { #[test] fn prop_...(x in "<regex>") { proptest::prop_assert_eq!(...) } }` (`src/sanitizer/mod.rs:728`). Use for parsing, sanitisation and state machines.

## Common Patterns

**Async Testing:**
```rust
// Not applicable: no async runtime. Timeouts are tested via process-wrap
// children in src/process.rs tests.
```

**Error Testing:**
```rust
let dir = tempdir().unwrap();
// write garbage state, then:
let err = ProjectState::load_from_dir(dir.path()).unwrap_err();
assert!(err.contains("..."), "{err}");
assert_eq!(fs::read(&path).unwrap(), garbage, "state.json was modified");
```
(`src/sync/state.rs` ~lines 385-405)

---

*Testing analysis: 2026-11-21*
