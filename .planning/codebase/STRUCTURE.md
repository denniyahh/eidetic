---
last_mapped_commit: 4c989438704756ce0fc9ee95f24d3f493f6606d3
last_mapped_at: 2026-11-21
---
# Codebase Structure

**Analysis Date:** 2026-11-21

## Directory Layout

```
universal-dev-env/
├── src/                 # Rust crate `ude` (single binary)
│   ├── main.rs          # entry, command handlers, module declarations
│   ├── process.rs       # bounded subprocess runner
│   ├── cli/             # clap argument types
│   ├── audit/           # doctor checks
│   ├── template/        # minijinja rendering + context detection
│   ├── sync/            # SyncEngine + state, merge, staging
│   ├── sanitizer/       # secret scan, path parameterisation; rules/ vendored gitleaks
│   ├── manifest/        # .ude.toml parsing
│   └── semantic/        # TypeSafe System One client
├── tests/               # integration tests (e2e_lifecycle.rs)
├── templates/           # template tree read by `ude init`/`ude sync` (2x2 matrix)
│   ├── universal/{generic,agents}/
│   └── projects/{generic,agents}/
├── template/            # Copier template (used with copier.yaml)
├── scripts/             # this repo's hooks and checks
├── docs/                # specification, architecture contract, baselines, backlog
├── reviews/             # external review outputs
├── .github/             # workflows, dependabot, secret scanning config
├── .config/nextest.toml # nextest profile
├── Cargo.toml / Cargo.lock / deny.toml / mise.toml / copier.yaml
└── .planning/           # GSD planning artifacts
```

## Directory Purposes

**src/sync/:**
- Purpose: bidirectional sync with the central repo
- Key files: `src/sync/mod.rs` (engine, `MANAGED_FILES`), `src/sync/state.rs`, `src/sync/merge.rs`, `src/sync/staging.rs`

**src/sanitizer/:**
- Purpose: publication safety gate
- Key files: `src/sanitizer/mod.rs`, `src/sanitizer/gitleaks.rs` (rule engine), `src/sanitizer/entropy.rs`, `src/sanitizer/rules/gitleaks.toml` (vendored, with `LICENSE-gitleaks`)

**templates/:**
- Purpose: sources rendered into projects/host by `ude`; quadrant layout per `docs/ARCHITECTURE.md`
- Key files: `templates/projects/generic/hooks/{commit-msg,pre-commit,pre-push}`, `templates/projects/generic/container/check-in-container.sh`, `templates/projects/agents/agents.md.jinja`, `templates/projects/agents/mise.toml.jinja`, `templates/universal/agents/claude/settings.json.jinja`, `templates/universal/generic/rules/RULE_ZERO.md`

**template/:**
- Purpose: Copier project template (`copier.yaml` questions: project_name, project_type, enable_mempalace, enable_graphify)
- Key files: `template/mise.toml.jinja`, `template/README.md.jinja`, `template/scripts/hooks/`, `template/scratch/`

**docs/:** `docs/SPECIFICATION.md`, `docs/ARCHITECTURE.md` (design contract), `docs/REMEDIATION_PLAN.md`, `docs/PORTABLE_PROJECT_BASELINE.md`, `docs/GLOBAL_MACHINE_BASELINE.md`, `docs/BACKLOG.md`

## Key File Locations

**Entry Points:**
- `src/main.rs`: `main()` and all handlers
- `src/cli/mod.rs`: command surface

**Configuration:**
- `Cargo.toml`: crate, pinned `diffy`/`process-wrap`
- `deny.toml`: cargo-deny policy
- `mise.toml`: pinned gitleaks/cargo-deny, tasks `supply-chain`, `install-hooks`
- `.config/nextest.toml`: test runner config
- `.github/workflows/hygiene.yml`, `.github/workflows/supply-chain.yml`

**Core Logic:**
- `src/sync/mod.rs`, `src/audit/mod.rs`, `src/sanitizer/mod.rs`, `src/process.rs`

**Testing:**
- Unit tests in `#[cfg(test)] mod tests` at the bottom of each module
- `tests/e2e_lifecycle.rs`: binary-level lifecycle tests

## Naming Conventions

**Files:**
- Module dirs with `mod.rs`: `src/audit/mod.rs`; submodules as siblings: `src/sync/merge.rs`
- Rendered templates end `.jinja`: `agents.md.jinja`; literal files keep a role suffix: `gitconfig.repo`

**Directories:**
- lowercase single word per domain: `src/semantic/`
- templates by `{universal|projects}/{generic|agents}`

## Where to Add New Code

**New CLI command or flag:**
- Args: `src/cli/mod.rs`; handler: a function in `src/main.rs` called from the match arm (or a new module)
- Tests: module unit tests + `tests/e2e_lifecycle.rs`

**New doctor check:**
- `src/audit/mod.rs` in `audit_host` or `audit_repo`, returning `AuditReport` with the right `CheckStatus`

**New managed project file:**
- Template under `templates/projects/...`; add to `MANAGED_FILES` (`src/sync/mod.rs:264`) and the init list in `src/main.rs` (`managed_rels`)

**New sync concern:**
- New sibling file in `src/sync/`, declared in `src/sync/mod.rs`

**Subprocess calls:**
- Always via `src/process.rs` (`run_bounded`, `run_bounded_with_input`)

**New secret rule:**
- `src/sanitizer/` (do not edit vendored `rules/gitleaks.toml` except on upstream refresh)

## Special Directories

**.planning/:**
- Purpose: GSD artifacts; `.planning/codebase/` holds these maps
- Generated: by GSD; Committed: yes

**graphify-out/:**
- Purpose: knowledge graph output; not present in this worktree
- Generated: yes

**target/:**
- Purpose: cargo build output; Generated: yes; Committed: no

**reviews/:**
- Purpose: external review transcripts (`reviews/adversarial/review-codex.md`); Committed: yes

---

*Structure analysis: 2026-11-21*
