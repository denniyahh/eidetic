---
last_mapped_commit: e7b959ba762ea2c4e7a67d418d68c038f2a02ac1
last_mapped_at: 2027-01-01
---
# Codebase Structure

**Analysis Date:** 2027-01-01

## Directory Layout

```
eidetic/
├── src/                  # Rust crate `eidetic` (single binary)
│   ├── main.rs           # entry, module declarations, doctor/init/sync handlers
│   ├── init.rs           # two-phase init
│   ├── names.rs          # current and legacy file names
│   ├── process.rs        # bounded subprocess runner
│   ├── cli/              # clap types
│   ├── audit/            # doctor checks
│   ├── sync/             # engine, state, merge, staging
│   ├── template/         # context and minijinja rendering
│   ├── manifest/         # .eidetic.toml and global config
│   ├── sanitizer/        # secret scan; rules/ vendored gitleaks
│   ├── semantic/         # TypeSafe client
│   ├── scan/             # inventory collectors; history/; tests/
│   ├── records/          # record model and privacy projection; tests/
│   ├── profiles/         # declarations, resolve, preview, edit, diff; diff/, edit/
│   └── taxonomy/         # synthetic-data demo
├── tests/                # integration and property tests; fixtures/
├── templates/            # read by `eidetic init`/`sync`: {universal,projects}/{generic,agents}
├── template/             # Copier template (copier.yaml)
├── scripts/              # this repo's hooks and artifact check
├── docs/                 # specification, architecture contract, PRD, baselines
├── .github/              # workflows, dependabot, secret scanning
├── .config/nextest.toml
├── Cargo.toml / Cargo.lock / deny.toml / mise.toml / devflow.toml / copier.yaml
├── AGENTS.md / GEMINI.md / SPECIFICATION.md / DECISIONS.md / README.md
└── .planning/            # GSD artifacts
```

## Directory Purposes

**`src/scan/`:**
- Purpose: host inventory and opt-in observation history
- Key files: `mod.rs` (registry, `run`, `run_history`), `engine.rs`, `plan.rs`, `coverage.rs`, `host.rs`, `parse.rs`, `report.rs`, collectors `packages.rs`, `tools.rs`, `services.rs`, `projects.rs`, `presence.rs`
- `history/`: `store.rs` (persistence), `codec.rs` (wire format), `compare.rs`, `report.rs`, `scope.rs` (population evidence, mounted by `coverage.rs` via `#[path]`)

**`src/records/`:**
- Purpose: shared record vocabulary and projection
- Key files: `live.rs` (live scan contract v2), `model.rs` (generic compare), `fixtures.rs` and `report.rs` (test builds)

**`src/profiles/`:**
- Purpose: declared intent and comparison
- Key files: `mod.rs` (`run`, `run_diff`), `input.rs`, `resolve.rs`, `preview.rs`, `edit.rs`, `edit/impact.rs`, `save.rs`, `diff.rs`, `diff/report.rs`, `evidence.rs` (mounted as `diff::evidence`)

**`src/sync/`:** `mod.rs` (engine, `MANAGED_FILES`), `state.rs`, `merge.rs`, `staging.rs`

**`src/sanitizer/`:** `mod.rs`, `gitleaks.rs`, `entropy.rs`, `rules/gitleaks.toml` with `rules/LICENSE-gitleaks`

**`templates/`:**
- Purpose: sources the binary renders into projects
- Key files: `templates/projects/generic/hooks/{commit-msg,pre-commit,pre-push}`, `templates/projects/generic/container/check-in-container.sh`, `templates/projects/generic/gitignore.repo`, `templates/projects/generic/gitconfig.repo`, `templates/projects/agents/{agents.md.jinja,mise.toml.jinja,scratch/}`, `templates/universal/`
- The managed-path to template mapping is `map_to_upstream` (`src/sync/mod.rs:5048`)

**`template/`:** Copier output tree: `mise.toml.jinja`, `README.md.jinja`, `scripts/hooks/`, `scratch/`, `.agents/`

**`docs/`:** `SPECIFICATION.md` (implementation contract), `ARCHITECTURE.md` (2x2 matrix and sync design), `PRD-v0.1.md`, `data-model-proposal.md`, `host-probes.md`, baselines, `BACKLOG.md`

## Key File Locations

**Entry Points:**
- `src/main.rs`: `main()`
- `src/cli/mod.rs`: command surface

**Configuration:**
- `Cargo.toml`, `deny.toml`, `mise.toml` (pinned gitleaks and cargo-deny; tasks `supply-chain`, `install-hooks`), `.config/nextest.toml`
- Names of runtime config and state files: `src/names.rs`

**Core Logic:**
- `src/sync/mod.rs`, `src/init.rs`, `src/scan/mod.rs`, `src/records/live.rs`, `src/scan/history/store.rs`, `src/profiles/evidence.rs`

**Testing:**
- Inline `#[cfg(test)] mod tests`
- Sibling test files mounted with `#[path]`: `src/scan/tests/`, `src/records/tests/`, `src/profiles/tests.rs`, `src/scan/history/tests.rs` and `history/tests/`
- `tests/e2e_lifecycle.rs` (binary lifecycle), `tests/naming.rs`, `tests/naming_properties.rs`
- Property targets: `tests/phase07_properties.rs` to `tests/phase10_properties.rs`; CI runs `--test '*_properties'` (`.github/workflows/property-tests.yml`)

## Naming Conventions

**Files:**
- Module directory with `mod.rs`, concerns as snake_case siblings: `src/sync/staging.rs`
- Property tests end `_properties.rs`: `tests/naming_properties.rs`
- Templates end `.jinja` when rendered; literal files carry a role suffix (`gitconfig.repo`)

**Directories:**
- Lowercase, one word per domain: `src/records/`
- Templates by `{universal|projects}/{generic|agents}`

**Identifiers:**
- Error codes are dotted and prefixed by command: `scan.output-error`, `diff.input-required`

## Where to Add New Code

**New CLI command or flag:**
- Types in `src/cli/mod.rs`; handler in the owning module's `run`; one match arm in `src/main.rs`
- Tests: module tests plus a `tests/*.rs` target that drives the binary

**New scan collector:**
- `src/scan/<name>.rs` exposing `SPECS`, added to `registry()` in `src/scan/mod.rs`
- Add the `Collector` variant in `src/records/live.rs`, parsing in `src/scan/parse.rs`, host access through `src/scan/host.rs`, scope proof arm in `valid_scope_proof` (`src/scan/history/mod.rs`)
- Tests: `src/scan/tests/<name>.rs`

**New profile or diff behaviour:**
- `src/profiles/`; screen every input token with the sanitizer closure

**New doctor check:**
- `audit_host` or `audit_repo` in `src/audit/mod.rs`

**New managed project file:**
- Template under `templates/projects/`; add to `MANAGED_FILES` (`src/sync/mod.rs`), `MANAGED_RELS` (`src/init.rs:14`) and `map_to_upstream`; check `template/` for a Copier counterpart

**New property test:**
- `tests/<area>_properties.rs` so the CI glob picks it up

**Utilities:**
- Subprocesses: `src/process.rs`. File names: `src/names.rs`. Secret screening: `src/sanitizer/`

## Special Directories

**`.planning/`:**
- Purpose: GSD artifacts; `.planning/codebase/` holds these maps; `.planning/archive/` is history
- Generated: by GSD. Committed: yes, on workspace branches only (`AGENTS.md`)

**`src/sanitizer/rules/`:**
- Purpose: vendored gitleaks rules with a recorded SHA-256; change only on upstream refresh
- Generated: No. Committed: Yes

**`target/`, `graphify-out/`, `.planning/graphs/`:**
- Purpose: build and graph output. Generated: Yes. Committed: No

---

*Structure analysis: 2027-01-01*
