---
last_mapped_commit: 4c989438704756ce0fc9ee95f24d3f493f6606d3
last_mapped_at: 2026-11-21
---
# Coding Conventions

**Analysis Date:** 2026-11-21

## Naming Patterns

**Files:**
- One Rust module per directory with `mod.rs` (`src/sync/mod.rs`, `src/sanitizer/mod.rs`); submodules as sibling files (`src/sync/state.rs`, `src/sync/staging.rs`, `src/sync/merge.rs`, `src/sanitizer/entropy.rs`, `src/sanitizer/gitleaks.rs`).
- Single-file modules sit at `src/` root (`src/process.rs`). All modules are declared `pub mod` in `src/main.rs` (lines 1-8); the crate is a binary only (no `lib.rs`).
- Shell scripts: kebab-case `.sh` (`scripts/check-personal-artifacts.sh`); git hooks use their git names without extension (`scripts/hooks/pre-commit`, `scripts/hooks/pre-push`).
- Templates rendered by minijinja end in `.jinja` (`templates/universal/agents/claude/settings.json.jinja`, `template/mise.toml.jinja`).

**Functions:**
- snake_case, verb-first: `load_from_dir`, `save_to_dir`, `stage_to_dir`, `stage_write`, `render_str_checked`, `parameterize_paths`, `refuse_symlink_under`, `read_if_present`.
- Fallible-variant suffix: `render_str` / `render_str_checked` (`src/template/mod.rs`).

**Variables:**
- snake_case; `Command` builders named `<purpose>_cmd` (`include_cmd`, `hooks_cmd` in `src/main.rs`; `gpg_format_cmd`, `hooks_path_cmd` in `src/audit/mod.rs`).
- Constants SCREAMING_SNAKE: `STATE_FILE_REL`, `CURRENT_STATE_VERSION` (`src/sync/state.rs`), `GIT_LOCAL_ENV_VARS` (`src/process.rs`).

**Types:**
- PascalCase structs/enums. Outcome enums are named `*Result` / `*Outcome` / `*Status`: `SyncStatus`, `PushResult`, `PullResult`, `ResolveOutcome` (`src/sync/mod.rs`), `MergeOutcome` (`src/sync/merge.rs`), `SanitizationResult` (`src/sanitizer/mod.rs`), `CheckStatus` (`src/audit/mod.rs`), `SemanticDriftVerdict` (`src/semantic/mod.rs`).
- Persisted records derive `Debug, Clone, Serialize, Deserialize, PartialEq, Eq` and use `#[serde(default, skip_serializing_if = ...)]` for optional/new fields (`src/sync/state.rs` lines 10-60). Follow this so older `.ude/state.json` files still load.
- Maps that serialise use `BTreeMap` (deterministic JSON order), not `HashMap`.

## Code Style

**Formatting:**
- `cargo fmt` defaults; no `rustfmt.toml`. Edition 2024 (`Cargo.toml`).

**Linting:**
- No `clippy.toml`; run `cargo clippy --workspace --all-targets -- -D warnings` (operator global rule). No CI job runs clippy or tests: `.github/workflows/hygiene.yml` only runs `scripts/check-personal-artifacts.sh`, and `.github/workflows/supply-chain.yml` runs dependency scanning.
- Dependency policy in `deny.toml`, run via `mise run supply-chain` and the pre-push hook.
- Shell: `#!/usr/bin/env bash` + `set -euo pipefail`, a header comment stating purpose, fail loudly to stderr when a prerequisite is missing (see `scripts/hooks/pre-commit`). Resolve pinned tools with `mise which <tool>`, never `mise exec` (comment in `scripts/hooks/pre-push`).

## Import Organization

**Order:**
1. `mod` declarations and `use` of submodule items (`src/sync/mod.rs` lines 1-4)
2. `crate::` imports (`use crate::process::{self, RunOutput};`)
3. External crates (`sha2`, `serde`, `clap`, `colored`)
4. `std` imports, grouped with braces (`use std::path::{Path, PathBuf};`)

**Path Aliases:**
- None. Use `crate::` and `super::` paths; tests use `use super::*;`.

## Error Handling

**Patterns:**
- Fallible functions return `Result<T, String>` with a human-readable message; no `anyhow`/`thiserror` (not in `Cargo.toml`). Examples: `ProjectState::load_from_dir` (`src/sync/state.rs:124`), `Staging::stage_write` (`src/sync/staging.rs:108`), `RuleSet::from_toml` (`src/sanitizer/gitleaks.rs:123`), `git_exit_flag` (`src/audit/mod.rs:381`).
- Convert foreign errors with small closures passed to `map_err` (`.map_err(write_err)?`, `.map_err(stage_err)?` in `src/sync/state.rs:204`, `src/sync/staging.rs:119`). Messages name the path or command involved.
- Typed enums only where callers branch on the failure: `PushRemoteError`, `PushPorcelain` (`src/sync/mod.rs:419,438`).
- No `.unwrap()`/`.expect()` in non-test code; they appear only in `#[cfg(test)]` modules.
- Writes are atomic: stage into `tempfile::NamedTempFile::new_in(<same dir>)`, then `commit()` (`src/sync/state.rs:84-92`, `src/sync/staging.rs:78-119`). Do not write managed files in place.
- Refuse symlinks below a managed root (`refuse_symlink_under`, `src/sync/mod.rs`); errors name the offending link.
- Never fail closed silently: a skip prints what was expected and what blocked it.

## External Processes

- All subprocesses go through `std::process::Command` with inherited repo-local git variables removed (`process::GIT_LOCAL_ENV_VARS`, `src/process.rs`). Long-running children use `process-wrap` (process-group / job-object) with timeouts (`src/process.rs`, `std::time::Duration` in `src/sync/mod.rs`).
- Add new git invocations through the existing helpers in `src/process.rs` / `src/audit/mod.rs` (`git_exit_flag`) rather than a raw `Command::new("git")`.

## Logging

**Framework:** `println!`/`eprintln!` with `colored::Colorize` (`src/main.rs:11`); no logging crate.

**Patterns:**
- User-facing output and status lines are printed from `src/main.rs` command handlers; library modules return values/`Result` and do not print.
- Errors and warnings go to stderr.

## Comments

**When to Comment:**
- Explain *why* and invariants, citing requirement/decision IDs (`SYNC-01`, `D-01`, `D-08`) as in `src/sync/state.rs`.
- Mark negative controls in tests with `// Negative control: ...`.
- TODO only with an issue reference (one vendored exception: `src/sanitizer/rules/gitleaks.toml:21`).

**JSDoc/TSDoc:**
- Rust `///` docs on public items and fields (~2000 doc-comment lines across `src/`). Document every new `pub` item.

## Function Design

**Size:** Target ~40 lines per function; `src/main.rs` (1928 lines) and `src/sync/mod.rs` (19867 lines incl. tests) hold oversized handlers — split new logic into helpers.

**Parameters:** Borrow (`&Path`, `&str`, `&[&str]`); take `&TemplateContext`-style context structs instead of long parameter lists.

**Return Values:** `Result<T, String>` for fallible work; outcome enums for multi-way results (`PushResult`, `MergeOutcome`).

## Module Design

**Exports:** `pub` items per module; test-only seams gated with `#[cfg(test)]` inside the module (`src/sync/mod.rs:147,511`, `src/sanitizer/gitleaks.rs:18,149`).

**Barrel Files:** Not used; `mod.rs` files hold real logic plus `pub mod` for submodules.

---

*Convention analysis: 2026-11-21*
