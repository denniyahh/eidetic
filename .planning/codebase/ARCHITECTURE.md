---
last_mapped_commit: 4c989438704756ce0fc9ee95f24d3f493f6606d3
last_mapped_at: 2026-11-21
---
<!-- refreshed: 2026-11-21 -->
# Architecture

**Analysis Date:** 2026-11-21

## System Overview

```text
┌─────────────────────────────────────────────────────────────┐
│              CLI layer (clap derive) + dispatch              │
│   `src/cli/mod.rs` (args)   `src/main.rs` main() (handlers) │
├───────────────┬──────────────────┬──────────────────────────┤
│ ude doctor    │ ude init /       │ ude sync status|pull|     │
│ (main.rs L23) │ project init     │ push|resolve (L721)       │
└──────┬────────┴────────┬─────────┴──────────┬───────────────┘
       ▼                 ▼                    ▼
┌────────────┐  ┌────────────────┐  ┌──────────────────────────┐
│ audit      │  │ template       │  │ sync (SyncEngine)        │
│ src/audit/ │  │ src/template/  │  │ src/sync/{mod,state,     │
│            │  │ (minijinja)    │  │  merge,staging}.rs       │
└─────┬──────┘  └───────┬────────┘  └───┬─────────┬────────────┘
      │                 │               │         │
      │                 ▼               ▼         ▼
      │        ┌────────────────┐ ┌──────────┐ ┌────────────────┐
      │        │ sanitizer      │ │ manifest │ │ semantic       │
      │        │ src/sanitizer/ │ │ .ude.toml│ │ TypeSafe (curl)│
      │        └────────────────┘ └──────────┘ └────────────────┘
      ▼                 ▼               ▼
┌─────────────────────────────────────────────────────────────┐
│ process: bounded subprocess runner (git, gh, curl)           │
│ `src/process.rs`                                             │
└─────────────────────────────────────────────────────────────┘
      ▼
┌─────────────────────────────────────────────────────────────┐
│ Filesystem: project checkout, `.ude/` state, remote cache     │
│ checkout, central git repo; template tree `templates/`        │
└─────────────────────────────────────────────────────────────┘
```

## Component Responsibilities

| Component | Responsibility | File |
|-----------|----------------|------|
| CLI definitions | `Cli`, `Commands` (Doctor, Init, Project, Sync), `SyncAction` (Status, Pull, Push{force,pr}, Resolve{file}) | `src/cli/mod.rs` |
| Command handlers | Dispatch, human/JSON output, exit codes, init materialisation, push boundary checks, template-dir discovery | `src/main.rs` |
| Auditor | Host checks (`audit_host`) and repo baseline checks (`audit_repo`); `CheckStatus` Pass/Warning/Fail/Critical | `src/audit/mod.rs` |
| Template renderer | `TemplateContext` detection, `TemplateRenderer::render_str[_checked]`, `should_render` | `src/template/mod.rs` |
| Sync engine | 3-way compare, scan, pull, push, resolve, remote cache + lock, publication gate over git objects | `src/sync/mod.rs` |
| Project state | `.ude` state file: ancestors, tombstones, conflicts; versioned load, migration, atomic save | `src/sync/state.rs` |
| Merge | `merge_texts` (diffy), conflict marker relabel, conflict sidecar rendering | `src/sync/merge.rs` |
| Staging | `StagedTransaction` all-or-nothing writes/deletes with rollback on drop | `src/sync/staging.rs` |
| Sanitizer | Secret scanning (vendored gitleaks rules + entropy), path parameterisation, local-only path boundary | `src/sanitizer/mod.rs`, `src/sanitizer/gitleaks.rs`, `src/sanitizer/entropy.rs`, `src/sanitizer/rules/gitleaks.toml` |
| Manifest | `UdeManifest` parse of `.ude.toml` (sync remote/branch/strategy) | `src/manifest/mod.rs` |
| Semantic client | Optional TypeSafe System One drift judgment (`TypeSafeClient`, `SemanticDriftVerdict`) via curl config on stdin | `src/semantic/mod.rs` |
| Process runner | `run_bounded*` with timeouts (`LOCAL_TIMEOUT` 30 s, `NETWORK_TIMEOUT` 60 s), process-group kill, git env scrub, userinfo redaction | `src/process.rs` |

## Pattern Overview

**Overall:** Single-binary Rust CLI; thin argument layer, fat handler in `main.rs`, domain modules as library-style `pub mod`s declared in `src/main.rs` (no `lib.rs`).

**Key Characteristics:**
- Reconciling state engine: managed files (`MANAGED_FILES`, `src/sync/mod.rs:264`) are compared against a recorded ancestor and the upstream template (3-way).
- All external effects go through `src/process.rs` (git, gh, curl) with hard timeouts; no network crate dependencies.
- Fail-closed: unreadable state is never reset (D-06), writes are staged then committed atomically, publication is refused on any defect.
- Errors are `Result<_, String>` throughout; handlers translate them to exit codes.

## Layers

**CLI / presentation:**
- Purpose: parse args, call domain, print coloured text or JSON, choose exit code
- Location: `src/cli/mod.rs`, `src/main.rs`
- Depends on: every domain module
- Used by: binary entry only

**Domain:**
- Purpose: audit, render, sync, sanitize, semantic judgment
- Location: `src/audit/`, `src/template/`, `src/sync/`, `src/sanitizer/`, `src/semantic/`, `src/manifest/`
- Depends on: `src/process.rs`, filesystem; `sync` uses `crate::sanitizer::Sanitizer` and `crate::process`
- Used by: `src/main.rs`

**Infrastructure:**
- Purpose: bounded subprocess execution
- Location: `src/process.rs`
- Depends on: `process-wrap` crate
- Used by: `sync`, `audit`, `semantic`, `main.rs`

## Data Flow

### ude doctor

1. Parse `DoctorArgs` (`src/cli/mod.rs:42`)
2. `Auditor::audit_host` (`src/audit/mod.rs:68`), then `audit_repo` unless `--host-only` (`src/audit/mod.rs:196`)
3. Print text or JSON (`src/main.rs:23`-`150`); exit 2 on Critical, 1 on Fail

### ude init

1. Resolve path, refuse a regular file, create dir (`src/main.rs:151`)
2. Load prior `ProjectState` (`src/sync/state.rs:124`); abort on error
3. Skip files that already have a record; render templates from `find_templates_dir()` (`src/main.rs:1681`) through `TemplateRenderer` (`src/main.rs:279`, `materialize_template` L1710)
4. Record ancestors and save state

### ude sync pull / push

1. Read `.ude.toml` via `manifest::UdeManifest::parse_str` (`src/main.rs:740`) for remote/branch; CLI `--remote`/`--branch` override
2. `SyncEngine::ensure_remote_repo[_for_push]` maintains a cached checkout under `RemoteLockGuard` (`src/sync/mod.rs:300`, L1125, L1238)
3. Pull: `pull_updates` (L1344) 3-way merges, writes conflict sidecars, commits via `StagedTransaction`, then stages state
4. Push: `push_updates` (L1668) sanitizes (`Sanitizer::scan_bytes`, `parameterize_paths`), optional TypeSafe verdict (`src/main.rs:1055`), `push_to_remote` (L1985) runs the publication gate over trees/commits and pushes or opens a PR via gh (`--pr`)
5. Exit 1 (`EXIT_DRIFT`) for drift/conflicts/skips, 2 (`EXIT_HARD_FAILURE`) for hard failures

**State Management:**
- Per-project state file under `.ude/` (`ProjectState`, versioned, migrates v1 raw hashes); saved atomically with restrictive mode; symlinked `.ude` refused.
- Remote cache checkout per remote (`RemoteCache`, `src/sync/mod.rs:354`) guarded by a lock file.

## Key Abstractions

**SyncEngine:** builder-style (`new`, `with_deletion_history`, `with_extra_env`, `with_limits`) in `src/sync/mod.rs:500`.
**ProjectState / StagedState:** `src/sync/state.rs`; stage-then-commit.
**StagedTransaction:** `src/sync/staging.rs:86`; rollback in `Drop`.
**AuditReport / CheckStatus:** `src/audit/mod.rs`; serialisable for `--format json`.
**Finding / SanitizationResult:** `src/sanitizer/mod.rs`; findings report rule and line, never the secret value.
**RunOutput:** `src/process.rs:86`.

## Entry Points

**Binary `ude`:**
- Location: `src/main.rs` `main()` (L21)
- Triggers: CLI
- Responsibilities: all command handling

**Copier template:**
- Location: `copier.yaml` + `template/`
- Triggers: `copier copy` (separate from the `ude` binary; `ude` reads `templates/`)

**Repo hooks / CI:** `scripts/hooks/pre-commit`, `scripts/hooks/pre-push`, `.github/workflows/hygiene.yml`, `.github/workflows/supply-chain.yml`, mise tasks in `mise.toml`.

## Architectural Constraints

- **Threading:** synchronous; threads only for pipe readers in `src/process.rs` (`spawn_reader`).
- **Global state:** none in Rust; shared state is on disk (`.ude/` state file, remote cache + lock).
- **Circular imports:** none detected; `sync` -> `sanitizer`, `process`; sanitizer tests use `crate::template`.
- **No lib crate:** modules are declared in `src/main.rs`, so integration tests (`tests/e2e_lifecycle.rs`) drive the binary rather than import APIs.
- **Templates located at runtime:** `find_templates_dir` searches cwd, `CARGO_MANIFEST_DIR`, exe-relative and XDG data dir; absence is refused.
- **Edition 2024** (let-chains used).

## Anti-Patterns

### God handler in main.rs

**What happens:** `src/main.rs` (1928 lines) holds all command logic inline in one `match`, including duplicated status-printing loops for host and repo reports in doctor.
**Why it's wrong:** hard to unit test; changes to one command touch a giant function.
**Do this instead:** put new command logic in a function or module (pattern: `run_sync_resolve`, `src/main.rs:1652`) and keep the match arm a call.

### Monolithic sync module

**What happens:** `src/sync/mod.rs` is ~19.9k lines (engine + git object parsing + tests).
**Why it's wrong:** navigation and review cost.
**Do this instead:** add new sync concerns as sibling files like `src/sync/merge.rs`, `src/sync/staging.rs`.

### Unwrap in output path

**What happens:** `serde_json::to_string_pretty(...).unwrap()` in doctor JSON output (`src/main.rs`).
**Do this instead:** map errors to `EXIT_HARD_FAILURE` with a message, as init does.

## Error Handling

**Strategy:** `Result<T, String>` in domain code; handlers print `✗` lines to stderr and `std::process::exit` with `EXIT_DRIFT` (1) or `EXIT_HARD_FAILURE` (2); doctor uses literal 1/2.

**Patterns:**
- Subprocess failures carry a redacted stderr excerpt (`stderr_excerpt`, `redact_userinfo`, `with_excerpt`).
- Result enums for outcomes: `PullResult`, `PushResult`, `ResolveOutcome`, `MergeOutcome`.

## Cross-Cutting Concerns

**Logging:** no logging crate; `println!`/`eprintln!` with `colored`.
**Validation:** path safety helpers in `src/sync/mod.rs` (`refuse_symlink_under`, `validate_safe_write_target`); sanitizer gate before publication.
**Authentication:** delegated to git/gh credentials; TypeSafe key read by `TypeSafeClient` and passed to curl via stdin config, never argv.

---

*Architecture analysis: 2026-11-21*
