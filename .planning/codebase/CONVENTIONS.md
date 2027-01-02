---
last_mapped_commit: e7b959ba762ea2c4e7a67d418d68c038f2a02ac1
last_mapped_at: 2027-01-01
---
# Coding Conventions

**Analysis Date:** 2027-01-01

## Naming Patterns

**Files:**
- Two module layouts are in use: `<name>/mod.rs` for top-level areas (`src/sync/mod.rs`, `src/scan/mod.rs`, `src/profiles/mod.rs`), and `<name>.rs` plus a `<name>/` directory for a file that grows a child (`src/profiles/diff.rs` with `src/profiles/diff/report.rs`, `src/profiles/edit.rs` with `src/profiles/edit/impact.rs`).
- Single-file modules at the root: `src/process.rs`, `src/init.rs`, `src/names.rs`.
- The crate is a binary only (no `src/lib.rs`). Modules are declared in `src/main.rs` lines 1-14. Newer areas are private (`mod profiles; mod records; mod scan; mod taxonomy; mod names;`). Declare new modules private unless something needs `pub`.
- Test files sit in a `tests/` subdirectory of the module (`src/scan/tests/`, `src/records/tests/`, `src/scan/history/tests/`). History case files are named `<topic>_cases.rs`.
- The product and command name is `eidetic`. Do not write `ude` anywhere outside `src/names.rs` and the exceptions listed in `tests/naming.rs`; that test fails the build otherwise.

**Functions:**
- snake_case, verb-first: `load_from_dir`, `run_bounded`, `prepare_command`, `resolve_target`, `read_declaration`, `redact_userinfo`.
- Variant suffixes state the difference: `run_bounded_with_input`, `run_bounded_ignoring_grafts`, `run_capped` (`src/process.rs`), `render_str_checked` (`src/template/mod.rs`).
- Command entry points are `run` / `run_<verb>`: `scan::run`, `scan::run_history`, `profiles::run`, `profiles::run_diff`, `taxonomy::run_demo`.
- `run_with(..)` takes injected environment, registry and writer for tests (`src/scan/mod.rs`).

**Variables:**
- snake_case. Constants are SCREAMING_SNAKE; resource limits are `MAX_*` with a unit in the name (`MAX_CATALOG`, `MAX_BODY` in `src/scan/history/store.rs`; `MAX_LISTING_BYTES` in `src/sync/mod.rs`). Timeouts are typed `Duration` constants (`LOCAL_TIMEOUT`, `NETWORK_TIMEOUT` in `src/process.rs`).

**Types:**
- PascalCase. Error enums end in `Error` (`CappedError`, `PushRemoteError`, `RecordError`, `SignerLineError`).
- Screened values have their own types, separate from raw ones: `RawItem`/`RawId` versus `SafeId`/`ScanProjection` (`src/records/live.rs`), `CheckedRecord` (`src/records/model.rs`).
- Deterministic output uses `BTreeMap`/`BTreeSet`. `HashMap` appears only for internal lookups in `src/sync/mod.rs`; never serialise it.
- Input documents use `#[serde(deny_unknown_fields)]`. State that must load older files uses `#[serde(default, skip_serializing_if = ...)]` (`src/sync/state.rs`).

## Code Style

**Formatting:**
- `cargo fmt` defaults; no `rustfmt.toml`. Edition 2024 (`Cargo.toml`), so let-chains are used (`src/main.rs`, `parse_cli`).

**Linting:**
- No `clippy.toml`. Run `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --check` before pushing; the `lint` job in `.github/workflows/full-suite.yml` enforces both.
- Suppressions are narrow, per item. Give a reason with `reason = "..."` or a trailing comment (`tests/phase10_properties.rs`, `src/records/live.rs`).
- Dependency policy is `deny.toml` (`mise run supply-chain`). Dependencies disable default features where possible and pin exactly when behaviour matters (`diffy = "=0.5.2"`, `process-wrap = "=10.0.1"` in `Cargo.toml`).
- Shell: `#!/usr/bin/env bash`, `set -euo pipefail`, a header comment, fail loudly on a missing tool (`scripts/hooks/pre-commit`). Resolve pinned tools with `mise which`, never `mise exec`.

## Import Organization

**Order:**
1. Module attributes and `mod` declarations (`src/scan/mod.rs`).
2. A `use` block in rustfmt's sorted order, typically `self::`, then `crate::`, external crates and `std` interleaved alphabetically. No manual grouping scheme.

**Path Aliases:**
- None. Use `crate::` and `super::`.

**Path-included modules:** Property tests compile production files by path (`#[path = "../src/scan/parse.rs"] mod parse;` in `tests/phase08_properties.rs`). A file included this way must depend only on what the test target also supplies (see the header of `src/scan/units.rs`). Check `tests/phase*_properties.rs` and `tests/naming_properties.rs` before adding a `crate::` import to a pure module.

## Error Handling

**Patterns:**
- No `anyhow`/`thiserror`.
- **Commands that handle private data** (`profiles`, `diff`, `history`, `taxonomy`) return `Result<_, &'static str>` with a dotted diagnostic code. A static string cannot carry input text. Define codes as constants:

```rust
// src/profiles/save.rs
const STALE: &str = "profiles.edit.stale-review";

// src/profiles/mod.rs
fn render_json(report: &impl Serialize) -> Result<String, &'static str> {
    let mut rendered = serde_json::to_string(report).map_err(|_| "profiles.output-error")?;
    rendered.push('\n');
    Ok(rendered)
}
```

  Discard the source error (`map_err(|_| CODE)`). Argument-parse errors for `diff` and `profiles edit` are replaced by a code too (`parse_cli` in `src/main.rs`).
- **Sync, init, state and template code** returns `Result<T, String>` with a readable message naming the path or command (`src/sync/state.rs`, `src/init.rs`).
- Use a typed enum only where callers branch on the failure (`CappedError` in `src/process.rs` holds no text, on purpose).
- `src/main.rs` maps errors to exit codes: `EXIT_DRIFT` = 1 (drift, conflicts, skipped files), `EXIT_HARD_FAILURE` = 2. Libraries return; `main` exits.
- Production code does not `unwrap()`. `expect("...")` is reserved for stated invariants (static regex in `src/process.rs`, `writeln!` to a `String` in `src/scan/history/report.rs`).
- Writes are atomic: temp file in the target's directory, then persist (`src/sync/staging.rs`, `Store::replace` in `src/scan/history/store.rs`). Multi-file writes use `StagedTransaction`; plan first with no writes, then apply (`plan_init` / `apply_init_plan` in `src/init.rs`).
- Fail closed: unreadable state is never reset, and incomplete coverage never proves absence (`confirms_absence` in `src/records/model.rs`).
- Never adopt or overwrite silently between old and new file names; use `names::resolve` / `names::adopt` (`src/names.rs`).

## Privacy Boundary

- Screen every user-derived token before it reaches output or disk: `Sanitizer::scan_bytes` (`screen_profile_token` in `src/profiles/mod.rs`), and `input::validate_token` for identifiers (1-64 bytes of `[A-Za-z0-9._-]`, `src/profiles/input.rs`).
- Never echo rejected input, file paths or child stderr from these commands.
- Print remote URLs only through `process::redact_userinfo` / `stderr_excerpt`.

## External Processes

- Run `git`/`gh` through `process::run_bounded` (process group, timeout, prompts disabled, `GIT_LOCAL_ENV_VARS` removed) in `src/process.rs`.
- Run commands whose output is not trusted through `process::run_capped` with `OutputCaps`, and check `truncated` before parsing.
- Scan collectors spawn through `src/scan/host.rs`. Bound every file read, directory walk and graph traversal with a `MAX_*` budget (`src/scan/projects.rs`, `charge` in `src/profiles/preview.rs`).
- Read environment variables once into a struct (`ScanEnv`, `HOST_VARS` in `src/scan/mod.rs`). Do not call `std::env::set_var`.

## Logging

**Framework:** `println!`/`eprintln!` with `colored::Colorize`. No logging crate.

**Patterns:**
- Almost all printing is in `src/main.rs`. `scan`, `history`, `profiles` and `taxonomy` render to a `String` or a supplied writer and handle write/flush errors (`run_diff` in `src/profiles/mod.rs`). Do the same in new modules.
- Every report command offers `--format text|json`; both formats must state the same facts. JSON is compact, one line with a trailing newline, for the profile and scan reports.
- Errors and diagnostics go to stderr; stdout stays empty on failure.

## Comments

**When to Comment:**
- State why, the invariant and the limit of the guarantee, in plain sentences (see `run_bounded` in `src/process.rs`). Older sync and sanitizer code cites IDs (`SYNC-02`, `D-05`).
- No `TODO`/`FIXME` markers exist in `src/` or `tests/` Rust files; keep it so.

**JSDoc/TSDoc:**
- `//!` module header says what the module does and what it never does (`src/scan/mod.rs`, `src/scan/history/store.rs`). `///` on items and fields whose meaning is not obvious.

**Documentation sync:** Lists and limits in code are checked against `docs/SPECIFICATION.md` by tests (`src/scan/tests/docs.rs`, `src/scan/history/tests/history_docs_cases.rs`). Update the specification in the same change.

## Function Design

**Size:** Keep new functions small. `src/main.rs` (2,932 lines, with a very long `main`) and `src/sync/mod.rs` (22,177 lines with tests) are oversized; add new command logic in its own module with a `run` entry point.

**Parameters:** Borrow (`&Path`, `&str`, slices). Inject dependencies as closures or values for testability (the `safe` screening closure in `run_diff`).

**Return Values:** See Error Handling. Outcomes with several cases are enums.

## Module Design

**Exports:** Prefer `pub(crate)` / `pub(super)` in newer modules. Gate platform features with `#[cfg(target_os = "linux")]` (`scan::history`, profile file input and history pins).

**Barrel Files:** Not used; `mod.rs` holds real logic.

---

*Convention analysis: 2027-01-01*
