---
last_mapped_commit: e7b959ba762ea2c4e7a67d418d68c038f2a02ac1
last_mapped_at: 2027-01-01
---
# Technology Stack

**Analysis Date:** 2027-01-01

## Languages

**Primary:**
- Rust, edition 2024 - the `eidetic` CLI (`src/`) and its integration and property tests (`tests/`), about 90k lines of `.rs` together. The largest files are `src/sync/mod.rs` (~22k lines, inline tests included) and `tests/e2e_lifecycle.rs` (~19k)

**Secondary:**
- POSIX sh / bash - git hooks (`scripts/hooks/pre-commit`, `scripts/hooks/pre-push`), `scripts/check-personal-artifacts.sh`, and scripts shipped in templates (`templates/projects/`, `template/scratch/`)
- Jinja (MiniJinja) - `*.jinja` under `templates/` and `template/`
- TOML / YAML / JSON - config files, and the JSON declaration and report formats of `src/profiles/` and `src/scan/`

## Runtime

**Environment:**
- One native binary, `eidetic` (package `eidetic` 0.1.0, `Cargo.toml`, license `MIT OR Apache-2.0`). There is no library crate: `src/main.rs` declares every module
- `rust-toolchain.toml` pins Rust 1.101.0 for CI and local builds
- No async runtime. Concurrency is std threads and channels (`src/scan/engine.rs`, `src/scan/mod.rs`, `src/process.rs`)
- Host programs run as child processes: `git`, `gh`, `curl`, and the tools `eidetic scan` queries (see `INTEGRATIONS.md`)

**Package Manager:**
- Cargo; lockfile `Cargo.lock` present and committed. CI passes `--locked`
- mise pins the scanner tools (`mise.toml`): gitleaks 8.30.1, cargo-deny 0.20.2; the workflows install mise 2026.10.3

## Frameworks

**Core:**
- clap 4.6.7 (`derive`, `env`) - CLI definition in `src/cli/mod.rs`: `doctor`, `init`, `project init`, `sync`, `taxonomy`, `profiles`, `diff`, `scan`, `history`
- minijinja 2.24.0 (`loader`) - template rendering in `src/template/mod.rs`

**Testing:**
- Built-in `cargo test` harness. Unit tests are inline or in `tests` submodules (`src/scan/tests/`, `src/scan/history/tests/`, `src/records/tests/`, `src/profiles/tests.rs`)
- proptest 1.11.0 (dev-dependency) - `tests/*_properties.rs` and generated cases inside `src/`
- cargo-nextest - JUnit XML output configured in `.config/nextest.toml`, used as TDD RED evidence; CI runs 0.9.155, pinned in `.github/workflows/full-suite.yml`

**Build/Dev:**
- cargo-deny 0.20.2 - dependency policy `deny.toml`, run with `mise run supply-chain`
- gitleaks 8.30.1 - secret scan in the pre-commit hook and CI
- Copier 9.0.0 or later - `copier.yaml` defines questions and tasks for project generation
- No `build.rs`, `rustfmt.toml` or `clippy.toml`

## Key Dependencies

Versions are the ones locked in `Cargo.lock`.

**Critical:**
- serde 1.0.229, serde_json 1.0.157, toml 0.8.23 - config, sync state, declarations, reports and saved snapshots (`src/manifest/mod.rs`, `src/sync/state.rs`, `src/profiles/input.rs`, `src/scan/history/codec.rs`)
- sha2 0.10.9 - content fingerprints and review tokens (`src/profiles/edit.rs`, `src/records/model.rs`, sync state)
- regex 1.13.1 - evaluates the vendored secret rules (`src/sanitizer/gitleaks.rs`)
- diffy 0.5.2 (pinned `=`) - three-way merge (`src/sync/merge.rs`)
- process-wrap 10.0.1 (pinned `=`, features `std`, `process-group`, `job-object`) - process groups and bounded runs (`src/process.rs`)

**Infrastructure:**
- globset 0.4.22 - `[sync] exclude` patterns (`src/manifest/mod.rs`)
- base64ct 1.8.3 - SSH allowed-signers key validation (`src/audit/ssh.rs`)
- walkdir 2.5.0 - tree traversal (`src/init.rs`, `src/scan/projects.rs`)
- tempfile 3.27.0 - temporary files and staging
- directories 6.0.0 - home, config, cache, data and state directories
- which 7.0.3 - program lookup (`src/audit/mod.rs`, `src/scan/host.rs`)
- colored 3.1.1 - terminal color

## Configuration

**Tool configuration (TOML, `src/manifest/mod.rs`):**
- Layers, lowest first: built-in defaults, `<config dir>/eidetic/config.toml`, `<project>/.eidetic.toml` (no upward search); CLI flags override
- `[sync] central_repo` names the remote template store; `--remote` and `--branch` override on `eidetic sync`
- Legacy `.ude.toml`, `ude/config.toml` and `.ude/state.json` are still read; the rules are in `src/names.rs`
- Per-project sync state: `.eidetic/state.json`, schema version 3, older versions migrated on load (`src/sync/state.rs`)

**Environment:**
- `TYPESAFE_API_KEY` - optional, for the semantic rule check (`src/semantic/mod.rs`)
- `HOME` / `USERPROFILE`, `XDG_CONFIG_HOME`, `XDG_CACHE_HOME`, `XDG_DATA_HOME`, and the XDG state directory (via `directories`)
- `eidetic scan` reads only `PATH`, `XDG_RUNTIME_DIR`, `XDG_DATA_HOME`, `HOMEBREW_PREFIX`, `RUSTUP_HOME`, `MISE_DATA_DIR`, `FLATPAK_SYSTEM_DIR`, `FLATPAK_USER_DIR`, `FLATPAK_CONFIG_DIR` (`HOST_VARS` in `src/scan/mod.rs`), plus the home directory
- Test only: `EIDETIC_PARITY_DIR` (gitleaks parity corpus, `src/sanitizer/gitleaks.rs`), `PROPTEST_CASES`
- No `.env` files are tracked

**Build:**
- `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `mise.toml`, `.config/nextest.toml`, `devflow.toml` (DevFlow base branch)
- Enable hooks with `mise run install-hooks` (sets `core.hooksPath scripts/hooks`)
- `src/sanitizer/rules/gitleaks.toml` is compiled in with `include_str!`
- `env!("CARGO_MANIFEST_DIR")/templates` is one of the runtime template search paths (`template_candidates` in `src/main.rs`). The order is `./templates`, the build checkout, paths next to the executable, then `share/` and user data directories

## Platform Requirements

**Development:**
- Rust (edition 2024), git, mise (`mise trust && mise install && mise run install-hooks`)
- `git rev-parse --path-format=absolute` is used (`src/audit/mod.rs`), which needs git 2.31 or later
- Process tests use `setsid`, `flock`, `kill`, `sh`, and on Linux `/proc`

**Production:**
- A locally run CLI; no server and no release or packaging workflow
- Saved snapshots and `eidetic history` are Linux only (`src/scan/mod.rs`, `src/scan/history/`); other systems get `history.unsupported`
- `eidetic scan` targets Fedora, including rpm-ostree systems (`README.md`, `src/scan/packages.rs`)
- Windows has `cfg(windows)` paths in `src/process.rs` (job objects); no CI job builds or tests Windows or macOS

---

*Stack analysis: 2027-01-01*
