---
last_mapped_commit: e7b959ba762ea2c4e7a67d418d68c038f2a02ac1
last_mapped_at: 2027-01-01
---
# Testing Patterns

**Analysis Date:** 2027-01-01

## Test Framework

**Runner:**
- Rust built-in harness (`cargo test`); cargo-nextest is also configured.
- Config: `.config/nextest.toml` writes JUnit to `target/nextest/default/junit.xml`, used as TDD RED evidence.

**Assertion Library:**
- `assert!`/`assert_eq!` with context; `proptest` 1.6 (the only dev-dependency).

**Run Commands:**
```bash
cargo test --locked                                    # Everything
cargo nextest run --bin eidetic <filter>               # Unit tests, JUnit evidence
cargo test --locked --test '*_properties' -- --test-threads=1
cargo test --locked --test e2e_lifecycle -- --test-threads=1 test_diff_cli_
PROPTEST_CASES=1024 cargo test --locked --test '*_properties'
```
- Use `--test-threads=1` for tests that write and then execute fake programs under `cargo test`; a concurrent fork can cause "text file busy" (comment in `.github/workflows/property-tests.yml`).

## Test File Organization

**Location:**
- Inline `#[cfg(test)] mod tests` for older modules (`src/sync/mod.rs`, `src/process.rs`, `src/audit/mod.rs`, `src/main.rs`).
- Module `tests/` directories for newer ones: `src/scan/tests/` (declared in `src/scan/mod.rs`), `src/scan/history/tests.rs` plus `src/scan/history/tests/`, `src/records/tests/`.
- `src/records/fixtures.rs` pulls its test files in with `include!`.
- Binary-level and property tests in `tests/`.

**Naming:**
- Behaviour in words. Prefixes are CI selection filters, so keep them exact:
  - `test_scan_cli_`, `test_history_cli_`, `test_diff_cli_`, `test_profiles_edit_cli_` in `tests/e2e_lifecycle.rs`
  - `property_diff_`, `property_edit_` in `tests/phase10_properties.rs`
  - `diff_screened_selection`, `edit_publication_boundaries`, `phase10_ci_guards`, `test_capped_` in unit tests

**Structure:**
```
tests/e2e_lifecycle.rs          # drives the built binary (259 #[test])
tests/naming.rs                 # old-name guard and upgrade compatibility
tests/naming_properties.rs      # rename never loses content
tests/phase07_properties.rs     # records model
tests/phase08_properties.rs     # scan parsing, projection, privacy
tests/phase09_properties.rs     # saved history through the binary (Linux)
tests/phase10_properties.rs     # profile diff and edit
src/<module>/tests/*.rs         # module-level behaviour
```

## Test Structure

**Suite Organization:**
```rust
// src/scan/tests/ pattern: synthetic host, fake executables, real parser and registry
let mut host = FakeHost::new();
fs::create_dir(host.path("work/runtime")).unwrap();
host.set("XDG_RUNTIME_DIR", host.path("work/runtime"));
host.script("bin/node", "printf 'v22.1.0\\n'");
let scan = host.scan(Collector::UserServices);
scan.assert_incomplete(false);
```
(`FakeHost` in `src/scan/tests/support.rs`; `Scan` and `scan_args` in `src/scan/tests/mod.rs`)

**Patterns:**
- Setup: one `tempfile::tempdir()` per test; the guard cleans up. Restore permissions with a drop guard (`Denied` in `support.rs`, which returns `None` when running as root).
- Pair each refusal with a positive control that succeeds.
- Assert exit code, exact diagnostic code and empty stdout for failures; assert empty stderr for success.
- Privacy: plant a marker (`private-marker`) in paths and names, then assert it is absent from stdout, stderr and retained files.
- Non-mutation: snapshot the tree and compare after (`diff_inventory` in `tests/e2e_lifecycle.rs`).
- Platform gates: `#[cfg(unix)]`, `#![cfg(target_os = "linux")]`.

## Mocking

**Framework:** None. Use fake executables, isolated environments, injected values and `#[cfg(test)]` seams.

**Patterns:**
```rust
// tests/phase09_properties.rs: fully isolated binary invocation
Command::new(env!("CARGO_BIN_EXE_eidetic"))
    .env_clear()
    .env("HOME", root.join("home"))
    .env("PATH", root.join("no-providers"))
    .env("XDG_CONFIG_HOME", root.join("config"))
    .env("XDG_STATE_HOME", root.join("state"))
    .current_dir(root)
    .stdin(Stdio::null())
```
- In `tests/e2e_lifecycle.rs` construct commands only through `eidetic_command`, `taxonomy_command` or `scan_command`. The first removes `TYPESAFE_API_KEY`, points `XDG_CONFIG_HOME` away from the host and sets `GIT_CEILING_DIRECTORIES`.
- Git fixtures clear the repository-local git variables and use a fixture gitconfig (`FIXTURE_GITCONFIG`).
- Injection: `ScanEnv::for_tests(root)` fixes time, system root and PATH; `run_with` takes a registry and writer; a failing `io::Write` tests flush errors (`src/profiles/mod.rs`).
- Seams: builder hooks on `SyncEngine` (`with_after_tree_listing`, `with_listing_record_limit`, `with_blob_read_counter` in `src/sync/mod.rs`); thread-local `with_publication_probe` with `PublicationBoundary` (`src/scan/history/store.rs`).
- Crash and concurrency tests re-run the test binary as a child: an `#[ignore]` helper (`publication_child` in `src/scan/history/tests.rs`) synchronised by barrier files with a deadline (`src/scan/history/tests/publication.rs`).

**What to Mock:**
- Host providers (`rpm-ostree`, `flatpak`, `systemctl`, runtimes), the clock, and the remote TypeSafe service.

**What NOT to Mock:**
- git, the filesystem, the argument parser or the `eidetic` binary.
- Never call `std::env::set_var`; set environment on the child or in `ScanEnv`.

## Fixtures and Factories

**Test Data:**
```rust
// src/scan/tests/mod.rs
fn fake_item(at: CollectorScope, name: &'static str) -> RawItem {
    RawItem {
        at,
        class: ItemClass::Applications,
        name: RawId::label(name),
        slot: None,
        state: LiveState::Presence { presence: PresenceKind::File },
    }
}
```

**Location:**
- Helpers live beside their tests. The only data file is `tests/fixtures/allowed_signers_rows.txt`. Profile declarations are built with `serde_json::json!` (`edit_declaration` in `tests/phase10_properties.rs`).

## Coverage

**Requirements:** None enforced; no coverage tool is configured in `mise.toml` or CI.

**View Coverage:**
```bash
cargo llvm-cov --html   # if installed locally
```

## CI

`.github/workflows/property-tests.yml` (pull requests and pushes to `main`/`develop`, plus nightly on `develop`):
- `property-tests` job: all `*_properties` targets (128 cases; 1024 nightly), Phase 8 and 9 targets by name, `tests/naming.rs`, and selected unit and e2e filters.
- `phase10-tests` job: seven filtered selections.
- Every step fails when zero tests pass, so a renamed filter is caught.

`.github/workflows/full-suite.yml` (pull requests and pushes to `main`/`develop`):
- `tests` job: every non-ignored test outside the `*_properties` targets, with cargo-nextest and 256 property cases. It first checks that each named test group is not empty.
- `lint` job: `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings`.

Together the two workflows run every non-ignored test on Linux. `develop` requires both, plus the hygiene and supply-chain checks, before a merge. Still run the full suite before pushing.

**Changing the Phase 10 step:** update `SELECTIONS` in `src/profiles/tests.rs` too. `phase10_ci_guards` (`src/profiles/mod.rs`) executes the workflow script against a fake `cargo` and mutates its guards to show each one matters.

## Test Types

**Unit Tests:**
- Module behaviour, including whole-command flows through synthetic hosts.

**Integration Tests:**
- `tests/e2e_lifecycle.rs`: init, sync, doctor, scan, history, profiles, diff against temp repositories and roots.

**E2E Tests:**
- Same binary-level tests; no separate framework.

**Property Tests:**
- Put invariants (parsing, privacy, publication, ordering, bounds) in `tests/phase<NN>_properties.rs` or another `*_properties.rs` target so the required CI glob runs them. Module-local `proptest!` also exists (`src/sync/mod.rs`, `src/sync/merge.rs`, `src/scan/history/tests.rs`) and runs in the `tests` job of `full-suite.yml`.

```rust
proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]
    #[test]
    fn moving_to_the_new_name_never_loses_content(new in content(), old in content()) {
        // tempdir per case, prop_assert!/prop_assert_eq!
    }
}
```
(`tests/naming_properties.rs`)
- Property targets set `failure_persistence: None`. Lower `cases` only for expensive cases (`tests/phase10_properties.rs`).
- The package has no library: include production files with `#[path = "../src/..."]`, or drive the binary. Stand-ins for unavailable dependencies are documented in place (`screen` in `tests/phase08_properties.rs`).

## Common Patterns

**Async Testing:**
```rust
// No async runtime. Wait on child processes or files with an explicit deadline.
let deadline = Instant::now() + DEADLINE;
while !path.exists() {
    assert!(Instant::now() < deadline, "helper never reached {point}");
    thread::sleep(Duration::from_millis(5));
}
```

**Error Testing:**
```rust
prop_assert_eq!(rejected.status.code(), Some(2));
prop_assert!(rejected.stdout.is_empty());
let diagnostic = std::str::from_utf8(&rejected.stderr).unwrap();
prop_assert_eq!(diagnostic.trim(), "diff.invalid-filter");
```
(`tests/phase10_properties.rs`)

---

*Testing analysis: 2027-01-01*
