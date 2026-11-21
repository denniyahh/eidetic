---
last_mapped_commit: 4c989438704756ce0fc9ee95f24d3f493f6606d3
last_mapped_at: 2026-11-21
---
# Technology Stack

**Analysis Date:** 2026-11-21

## Languages

**Primary:**
- Rust, edition 2024 - the whole `ude` CLI (`src/`, ~35k lines including `tests/e2e_lifecycle.rs`)

**Secondary:**
- POSIX sh/bash - git hooks (`scripts/hooks/pre-commit`, `scripts/hooks/pre-push`), guard script `scripts/check-personal-artifacts.sh`, and template scripts under `template/scratch/` and `templates/projects/*/`
- Jinja (MiniJinja dialect) - templates `*.jinja` under `template/` and `templates/`
- TOML / YAML - config (`Cargo.toml`, `mise.toml`, `deny.toml`, `copier.yaml`, `src/sanitizer/rules/gitleaks.toml`)

## Runtime

**Environment:**
- Native binary `ude` (crate `ude` v0.1.0, `Cargo.toml`); no rust-toolchain file is committed, so the toolchain is whatever stable rustc supports edition 2024 (1.85+)
- Runtime shells out to host tools: `git`, `curl`, `sh`, `kill`, `setsid`, `flock`, `sleep` (see INTEGRATIONS.md)

**Package Manager:**
- Cargo; lockfile `Cargo.lock` present and committed
- mise pins dev tools (`mise.toml`): gitleaks 8.30.1, cargo-deny 0.20.2; CI uses mise 2026.10.3

## Frameworks

**Core:**
- clap 4.5 (`derive`, `env`) - CLI parsing, `src/cli/mod.rs`
- minijinja 2.7 (`loader`) - template rendering, `src/template/mod.rs`

**Testing:**
- Built-in `cargo test` harness; unit tests inline in `src/**`, e2e in `tests/e2e_lifecycle.rs`
- proptest 1.6 (dev-dependency) - property tests
- cargo-nextest - JUnit XML report via `.config/nextest.toml` (`target/nextest/default/junit.xml`), used as TDD RED evidence

**Build/Dev:**
- cargo-deny 0.20.2 - advisories/bans/licenses/sources, policy in `deny.toml`, run with `mise run supply-chain`
- gitleaks 8.30.1 - secret scan in pre-commit hook and CI
- Copier (>= 9.0.0, `copier.yaml`) - project template scaffolding definition for `template/`

## Key Dependencies

**Critical:**
- serde 1.0 / serde_json 1.0 / toml 0.8 - manifest, state and API payload (de)serialisation (`src/manifest/mod.rs`, `src/sync/state.rs`, `src/semantic/mod.rs`)
- regex 1.11 - gitleaks rule matching in `src/sanitizer/gitleaks.rs`
- sha2 0.10 - content hashing (sync state, pinned SHA-256 of vendored `src/sanitizer/rules/gitleaks.toml`)
- diffy =0.5.2 (exact pin) - three-way merge in `src/sync/merge.rs`
- process-wrap =10.0.1 (exact pin, no default features; `std`, `process-group`, `job-object`) - child process groups/timeouts in `src/process.rs`

**Infrastructure:**
- walkdir 2.5 - tree traversal; tempfile 3.17 - atomic writes/staging (`src/sync/staging.rs`)
- directories 6.0 - platform home/config dirs; which 7.0 - locating host binaries
- colored 3.0 - terminal output

## Configuration

**Environment:**
- `TYPESAFE_API_KEY` - optional; enables semantic drift check (`src/semantic/mod.rs`)
- `HOME` / `USERPROFILE` - home resolution; `PATH` - tool lookup; `UDE_PARITY_DIR` - directory of the gitleaks parity corpus, read by a test in `src/sanitizer/gitleaks.rs`
- No `.env` files in the repo

**Build:**
- `Cargo.toml`, `Cargo.lock`, `deny.toml`, `.config/nextest.toml`, `mise.toml`
- Hooks enabled with `mise run install-hooks` (sets `core.hooksPath scripts/hooks`)

## Platform Requirements

**Development:**
- Rust toolchain with edition 2024, git, mise (then `mise trust && mise install && mise run install-hooks`)
- Unix assumptions in code paths using `setsid`, `flock`, `kill`; Windows handled via process-wrap `job-object`

**Production:**
- Distributed as a local CLI binary; no server deployment

---

*Stack analysis: 2026-11-21*
