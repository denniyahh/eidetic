---
last_mapped_commit: e7b959ba762ea2c4e7a67d418d68c038f2a02ac1
last_mapped_at: 2027-01-01
---
# External Integrations

**Analysis Date:** 2027-01-01

The binary has no HTTP client library. Every network or tool integration is a child process, run through `src/process.rs` with a time limit (`LOCAL_TIMEOUT` 30 s, `NETWORK_TIMEOUT` 60 s, and per-collector limits in `src/scan/`).

## APIs & External Services

**Semantic rule classification:**
- TypeSafe System One, `POST https://api.typesafe.ai/v1/systemone`, model `jev-latest` - classifies a change to a governance rule as `benign_rephrase`, `project_exception` or `policy_shift`
  - SDK/Client: none; `TypeSafeClient` in `src/semantic/mod.rs` runs `curl -q` (`--connect-timeout 5 --max-time 15`) and passes key and body as a curl config on stdin
  - Auth: `TYPESAFE_API_KEY` (unset or blank means unavailable); removed from curl's environment
  - HTTP status is checked separately from the body
  - `sync push` publishes a changed `.agents/AGENTS.md` only on a `benign_rephrase` verdict or with `--force`. Without a key it is withheld; `policy_shift` without `--force` exits 1; a secret found in the local file stops the push before anything is sent (`typesafe_push_approval` in `src/main.rs`)
  - The request sends the rule name, original text and proposed text off the machine

**Git remote (central template store):**
- Any git URL, used by `eidetic sync` (`src/sync/mod.rs`): `clone --depth 1`, `fetch` (including `--unshallow`), `ls-remote --refs`, `push`
  - Auth: the user's own git credentials and SSH setup
  - Checkouts are cached under `<cache dir>/eidetic` (`eidetic_cache_dir` in `src/main.rs`)
  - A push is confirmed against the remote before success is reported; URL userinfo is redacted from messages (`redact_userinfo` in `src/process.rs`)

**GitHub:**
- `gh pr create`, only for `eidetic sync push --pr` (`src/sync/mod.rs`). If it fails, the branch stays pushed and the user is told to open the PR
  - Auth: the `gh` login

**Local git:**
- `eidetic doctor` (`src/audit/mod.rs`) reads repository paths, index hook modes and global config (`gpg.format`, allowed signers path)
- `eidetic init` (`src/main.rs`, `src/init.rs`, `src/template/mod.rs`) runs `git ls-files`, sets `include.path` and `core.hooksPath`, and marks written hooks executable with `git update-index`

**Host inventory tools (`eidetic scan`, `src/scan/`):**
- `rpm-ostree status --json --booted` and `rpm -q` (`src/scan/packages.rs`)
- `flatpak list --app` per installation (`src/scan/packages.rs`)
- `systemctl --user --output=json list-unit-files` (`src/scan/services.rs`)
- `python3 --version`, `node --version`, and `rustc --version` from each rustup toolchain directory (`src/scan/tools.rs`)
- Homebrew and mise are read from their files (install receipts and directories), without running them
- Project manifests (such as `Cargo.toml`, `package.json`, `pyproject.toml`, `go.mod`) and a fixed list of config paths (`src/scan/projects.rs`, `src/scan/presence.rs`)
- Child rules (`src/scan/host.rs`): working directory `/`, cleared environment with `LC_ALL`, `HOME`, `XDG_RUNTIME_DIR` and per-call extras; output capped at 4 MiB stdout and 64 KiB stderr. `resolve_tool` uses absolute `PATH` entries and rejects shims and programs under a home, the Homebrew prefix or version-manager data

**Audit presence checks:**
- `eidetic doctor` looks up `git` (required), `cargo`, `zig`, `gitleaks`, `mise`, `podman` (optional) on `PATH` (`src/audit/mod.rs`)

**Vendored rules:**
- gitleaks v8.30.1 ruleset `src/sanitizer/rules/gitleaks.toml` (license `src/sanitizer/rules/LICENSE-gitleaks`) is evaluated in process by `src/sanitizer/gitleaks.rs`, with its SHA-256 pinned by a test. The binary does not run `gitleaks`

**Generated into target projects:**
- Agent harness configs (`templates/universal/agents/claude/settings.json.jinja`, `templates/universal/agents/codex/hooks.json.jinja`), signing config (`templates/universal/generic/gitconfig.global.jinja`, `allowed_signers.jinja`)
- MemPalace stage and Graphify anchor (`templates/projects/agents/mempalace.yaml.jinja`, `copier.yaml`); the binary calls neither service

## Data Storage

**Databases:**
- None

**File Storage:**
- Local filesystem only
- Snapshot history (Linux): `<XDG state dir>/eidetic/history`, JSON with format version 1; directories must be mode 0700, files 0600, owned by the current user (`src/scan/history/store.rs`). Written only by `eidetic scan --save` and `eidetic history baseline`
- Profile declarations and mapping files: user-supplied JSON (`--input`, `--mapping`; `src/profiles/input.rs`, `src/profiles/evidence.rs`). `profiles edit --save` creates a new file after a `--confirm` token (`src/profiles/save.rs`)
- Sync state and staging: `.eidetic/state.json` (`src/sync/state.rs`), `src/sync/staging.rs`

**Caching:**
- Remote template checkouts only (see above)

## Authentication & Identity

**Auth Provider:**
- None. The tool relies on `git` and `gh` credentials and the TypeSafe bearer key

## Monitoring & Observability

**Error Tracking:**
- None

**Logs:**
- Text on stdout and stderr; JSON output through `--format json` on `doctor`, `scan`, `history list`/`compare`, `diff`, `profiles` and `taxonomy demo`
- Exit codes: 1 for drift, conflicts or skipped files, 2 for hard failures (`src/main.rs`)
- No telemetry

## CI/CD & Deployment

**Hosting:**
- GitHub repository; no deployment target

**CI Pipeline:** GitHub Actions on `ubuntu-24.04`, actions pinned by commit SHA
- `.github/workflows/property-tests.yml` - property targets (128 cases; 1024 nightly against `develop`) and named test selections for phases 7-10; PR and push to `main`/`develop`, cron `17 3 * * *`. It is a filtered set
- `.github/workflows/full-suite.yml` - every non-ignored test outside the property targets (cargo-nextest), plus clippy and rustfmt; PR and push to `main`/`develop`
- `.github/workflows/supply-chain.yml` - gitleaks over full history and cargo-deny; push, PR, weekly cron, manual
- `.github/workflows/hygiene.yml` - `scripts/check-personal-artifacts.sh` on PR and push to `main`/`develop`
- `.github/dependabot.yml` - weekly grouped GitHub Actions updates to `develop`; no Cargo updates
- `.github/secret_scanning.yml` - excludes the vendored gitleaks rules

**Local hooks:**
- `scripts/hooks/pre-commit` runs gitleaks on staged changes; `scripts/hooks/pre-push` runs the personal-artifact check and cargo-deny. Neither runs tests

## Environment Configuration

**Required env vars:**
- None; `TYPESAFE_API_KEY` is optional, but without it `sync push` publishes agent rules only with `--force`

**Secrets location:**
- The developer's environment. The workflows reference no repository secrets

## Webhooks & Callbacks

**Incoming:**
- None

**Outgoing:**
- None. The only outbound traffic is the TypeSafe request, git remote operations and `gh pr create`

---

*Integration audit: 2027-01-01*
