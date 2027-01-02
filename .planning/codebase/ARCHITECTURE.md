---
last_mapped_commit: e7b959ba762ea2c4e7a67d418d68c038f2a02ac1
last_mapped_at: 2027-01-01
---
<!-- refreshed: 2027-01-01 -->
# Architecture

**Analysis Date:** 2027-01-01

## System Overview

```text
┌──────────────────────────────────────────────────────────────────────┐
│ `eidetic` binary: clap types `src/cli/mod.rs`, dispatch `src/main.rs`  │
├────────────────┬───────────────────┬─────────────────┬───────────────┤
│ Environment    │ Inventory and     │ Declared intent │ Demo          │
│ baseline       │ history           │                 │               │
│ doctor, init,  │ scan, history     │ profiles, diff  │ taxonomy      │
│ sync           │                   │                 │               │
│ `src/audit/`   │ `src/scan/`       │ `src/profiles/` │`src/taxonomy/`│
│ `src/init.rs`  │ `src/scan/history`│                 │               │
│ `src/sync/`    │ `src/records/`    │                 │               │
└───────┬────────┴─────────┬─────────┴────────┬────────┴───────────────┘
        ▼                  ▼                  ▼
┌──────────────────────────────────────────────────────────────────────┐
│ Shared: `src/sanitizer/`  `src/process.rs`  `src/manifest/`           │
│         `src/template/`   `src/names.rs`    `src/semantic/`           │
└──────────────────────────────────┬───────────────────────────────────┘
                                   ▼
┌──────────────────────────────────────────────────────────────────────┐
│ Project checkout and `.eidetic/state.json`; remote cache checkout;    │
│ central git repo; `templates/`; history under the XDG state dir       │
│ (`eidetic/history`); JSON declaration files; host (read-only)         │
└──────────────────────────────────────────────────────────────────────┘
```

## Component Responsibilities

| Component | Responsibility | File |
|-----------|----------------|------|
| CLI types | `Commands`: Doctor, Init, Project, Sync, Taxonomy, Profiles, Diff, Scan, History | `src/cli/mod.rs` |
| Dispatch and handlers | `main()`; doctor, init and sync handling inline; template discovery; TypeSafe approval for push | `src/main.rs` |
| Auditor | Host and repository baseline checks, SSH signer validation | `src/audit/mod.rs`, `src/audit/ssh.rs` |
| Init | Two-phase plan then apply, backups, staged writes | `src/init.rs` |
| Sync engine | 3-way compare, status, pull, push, resolve, overrides, remote cache and locks, publication gate | `src/sync/mod.rs` |
| Sync state | Ancestors, tombstones, conflicts; versioned load and save | `src/sync/state.rs` |
| Merge / staging | diffy merge and conflict sidecars; all-or-nothing multi-file writes | `src/sync/merge.rs`, `src/sync/staging.rs` |
| Scan | Selection, concurrent collectors, coverage, report | `src/scan/mod.rs`, `src/scan/engine.rs`, `src/scan/plan.rs`, `src/scan/coverage.rs`, `src/scan/report.rs` |
| Collectors | packages, tools/runtimes, user services, project manifests, fixed-path presence | `src/scan/{packages,tools,services,projects,presence}.rs` |
| Collector I/O and parsing | Bounded host access; provider bytes to approved fields | `src/scan/host.rs`, `src/scan/parse.rs`, `src/scan/units.rs` |
| Record model | Closed vocabulary, privacy projection, alignment and comparison | `src/records/live.rs`, `src/records/model.rs`, `src/records/mod.rs` |
| History | Opt-in immutable snapshots, baselines, compare (Linux only) | `src/scan/history/{mod,store,codec,compare,report,scope}.rs` |
| Profiles | Declaration parsing, resolution, parent-change preview, setting edit, save | `src/profiles/{mod,input,resolve,preview,edit,save}.rs`, `src/profiles/edit/impact.rs` |
| Diff | Declared-vs-declared and observation comparison with mapping evidence | `src/profiles/diff.rs`, `src/profiles/diff/report.rs`, `src/profiles/evidence.rs` |
| Taxonomy demo | Read-only classification of embedded synthetic data | `src/taxonomy/` |
| Sanitizer | Vendored gitleaks rules, entropy screen, path parameterisation | `src/sanitizer/{mod,gitleaks,entropy}.rs` |
| Process runner | Timeouts, capped output, process groups, git env scrub, userinfo redaction | `src/process.rs` |
| Manifest | `EideticManifest`, layered global/project config, unknown keys are errors | `src/manifest/mod.rs` |
| Templates | Context building, project type resolution, minijinja rendering | `src/template/mod.rs` |
| Names | Current and legacy (`ude`) file names | `src/names.rs` |
| Semantic client | TypeSafe System One drift verdict through curl | `src/semantic/mod.rs` |

## Pattern Overview

**Overall:** Single Rust binary crate (edition 2024), organised as one module tree per command family behind a clap dispatcher. There is no `src/lib.rs`; modules are declared in `src/main.rs`.

**Key Characteristics:**
- Reconciling engine for managed files: local, recorded ancestor and rendered template are compared 3-way (`MANAGED_FILES`, `src/sync/mod.rs`).
- Privacy by construction on the inventory side: collector output passes a closed record projection screened by the sanitizer before it is printed or stored (`project_scan`, `src/records/mod.rs`).
- Fail closed: invalid config or state stops before writes; publication is refused on any defect.
- Plan/preview before write: `plan_init` then `apply_init_plan`; `profiles edit` preview then `--save` with `--confirm` review token.
- External tools (git, gh, curl, systemctl and similar) run through `src/process.rs`; no HTTP or git library dependency.

## Layers

**CLI / presentation:**
- Purpose: parse, dispatch, print, choose exit code
- Location: `src/cli/mod.rs`, `src/main.rs`, and the `run*` functions of `src/scan/mod.rs`, `src/profiles/mod.rs`, `src/taxonomy/mod.rs`
- Depends on: domain modules
- Used by: binary entry

**Domain:**
- Purpose: audit, init, sync, scan/history, profiles/diff
- Location: `src/audit/`, `src/init.rs`, `src/sync/`, `src/scan/`, `src/records/`, `src/profiles/`
- Depends on: shared modules. Cross-domain edges: `init` -> `sync`; `sync` -> `init::create_backup`; `scan::history` -> `profiles::history_pin`; `profiles` -> `scan::history`; `scan` -> `records`
- Used by: dispatch

**Shared:**
- Purpose: subprocesses, secret screening, config, rendering, naming
- Location: `src/process.rs`, `src/sanitizer/`, `src/manifest/`, `src/template/`, `src/names.rs`, `src/semantic/`
- Note: `src/template/mod.rs` reads `sync::ProjectState` to find the recorded project type; `src/sanitizer/` refers to `crate::template`

## Data Flow

### doctor
1. `Auditor::audit_host` (`src/audit/mod.rs:82`), then `audit_repo` (`src/audit/mod.rs:173`) unless `--host-only`
2. Text or JSON output (`src/main.rs:137`); `doctor_exit_code`: Fail/Critical 2, Warning 1

### init / project init
1. `load_effective_config` (`src/main.rs:283`), load `ProjectState`, resolve project type
2. Choose template root: remote cache when `sync.central_repo` is set, else `find_templates_dir` (`src/main.rs:2165`)
3. `init::plan_init` does every read, render and refusal with no write (`src/init.rs:373`)
4. `init::apply_init_plan` backs up and commits through one `StagedTransaction` (`src/init.rs:699`)
5. Exit 1 when a project type change needs `sync pull`

### sync
1. Config, exclude globs and state-file conflict check (`src/main.rs:550`)
2. `open_sync_templates` / `open_push_templates` give the template root and, for remotes, a locked `RemoteCache`
3. Status: `SyncEngine::scan_project`. Pull: `pull_updates`, which merges and writes conflict sidecars
4. Push: `typesafe_push_approval` (`src/main.rs:1374`), `push_updates`, then `push_to_remote` (direct or `--pr`), which validates committed trees before publication
5. Resolve: offline, except `--take-template`; `--project-only` / `--publish` set overrides

### scan
1. `scan::run` (`src/scan/mod.rs`) validates flags; `registry()` lists every collector/scope pair
2. `plan::select` applies `--include`/`--exclude`
3. `engine::execute` runs one detached thread per collector with its own deadline; panics and timeouts become coverage failures
4. `project_scan` screens and projects items; `report::Report` renders text or JSON
5. With `--save`, `history::save` writes a snapshot and publishes it by atomically renaming the catalog (`src/scan/history/store.rs`)

### profiles and diff
1. `input::read_declaration` parses the JSON declaration; `resolve::Catalog` resolves exact revisions
2. `profiles resolve|target|preview` render reports only
3. `profiles edit` builds a proposal with a review token; `save::confirm` stages a 0600 temp file, reloads the inputs, and installs with no clobber (`src/profiles/save.rs`)
4. `diff` compares `revision:`/`target:` selectors, or `id:`/`baseline:` saved observations (Linux) with optional `--mapping` evidence

**State Management:**
- `.eidetic/state.json` per project (legacy `.ude/state.json` readable)
- History store: `catalog.json`, `writer.lock`, `bodies/<id>.json`
- Profile declarations are user files; edits are written to a new path, never in place

## Key Abstractions

**SyncEngine / SyncStatus / PushResult:** builder-configured engine with enum outcomes (`src/sync/mod.rs`).
**StagedTransaction:** stage to temp files, then rename (`src/sync/staging.rs`).
**InitPlan:** complete write plan produced without side effects (`src/init.rs`).
**CollectorSpec / Budget / Collected:** one collector, one scope, one deadline (`src/scan/mod.rs`, `src/scan/engine.rs`, `src/scan/coverage.rs`).
**RawItem / SafeId / ScanProjection:** untrusted input versus screened output (`src/records/live.rs`).
**Target / Capture / Catalog:** history records (`src/scan/history/mod.rs`, `store.rs`).
**AuditReport / CheckStatus:** Pass, Info, Warning, Fail, Critical (`src/audit/mod.rs`).

## Entry Points

**`eidetic` binary:** `src/main.rs:101`, triggered by the CLI; all commands.
**Copier template:** `copier.yaml` with `template/`, run with Copier; separate from the `templates/` tree the binary reads.
**Repo hooks and CI:** `scripts/hooks/`, `.github/workflows/{full-suite,hygiene,property-tests,supply-chain}.yml`.

## Architectural Constraints

- **Threading:** synchronous. Threads serve scan collectors (`src/scan/engine.rs`), `--root` validation (`src/scan/mod.rs`) and subprocess pipe readers (`src/process.rs`). Stalled collector threads are abandoned, not joined.
- **Panic safety in collectors:** no `unwrap`, `expect` or unchecked slicing on collected data; the panic hook would print it.
- **Platform:** history, `scan --save` and saved-observation diff are Linux only, gated with `#[cfg(target_os = "linux")]`; other targets return `history.unsupported`.
- **Path-included sources:** integration tests compile some files with `#[path]` (`src/records/{live,model,report}.rs`, `src/scan/{coverage,parse,plan,report,units}.rs`, `src/profiles/{input,resolve,preview,edit,save}.rs`, `src/names.rs`). Keep their imports compatible with the including test; several forbid `crate::` paths or inline test modules, as their headers state.
- **Global state:** compiled gitleaks rules are initialised once per process (`src/sanitizer/gitleaks.rs`).
- **Module cycles:** `init`/`sync`, `scan`/`profiles`, `template`/`sync`.

## Anti-Patterns

### Handlers accumulating in main.rs

**What happens:** doctor, init and sync are handled inline in `main()`, and `src/init.rs` calls back into `crate::kept_ancestor`, `crate::committed_paths`, `crate::rendered_template` and `crate::missing_tracked_files` in `src/main.rs`.
**Why it's wrong:** domain logic depends on the entry file and cannot be reused or path-included.
**Do this instead:** give a command a module with a `run` function, as `src/profiles/mod.rs` and `src/scan/mod.rs` do, and keep the match arm to a call.

### Growing src/sync/mod.rs

**What happens:** one file of about 22,000 lines, of which roughly 5,100 are production code before `mod tests`.
**Why it's wrong:** review and navigation cost.
**Do this instead:** add concerns as siblings like `src/sync/merge.rs`; outline with `ast-grep outline` before reading.

### Printing untrusted text in errors

**What happens to avoid:** formatting parser input, paths or system messages into scan, history, profiles or diff errors.
**Why it's wrong:** it defeats the privacy boundary.
**Do this instead:** return a fixed `&'static str` code such as `history.invalid` or `profiles.unsafe-input`; `parse_cli` (`src/main.rs:69`) likewise suppresses argument echo for `diff` and `profiles edit`.

## Error Handling

**Strategy:** two styles. Doctor/init/sync use `Result<_, String>` with redacted detail. Scan, history, profiles, diff and taxonomy use fixed dotted codes (`Result<_, &'static str>`; some outer `run` functions widen to `String`).

**Patterns:**
- Exit codes: `EXIT_DRIFT` = 1, `EXIT_HARD_FAILURE` = 2 (`src/main.rs`)
- Scan collector failures are coverage rows, not command failures

## Cross-Cutting Concerns

**Logging:** no logging crate; `println!`/`eprintln!` with `colored`, or explicit writers.
**Validation:** symlink and write-target checks (`refuse_symlink_under`, `src/sync/mod.rs:4811`); `deny_unknown_fields` on stored formats; sanitizer screening of identifiers, names and paths.
**Authentication:** delegated to git/gh; `TYPESAFE_API_KEY` is passed to curl through stdin config, not argv (`src/semantic/mod.rs`).

---

*Architecture analysis: 2027-01-01*
