---
last_mapped_commit: 4c989438704756ce0fc9ee95f24d3f493f6606d3
last_mapped_at: 2026-11-21
---
# External Integrations

**Analysis Date:** 2026-11-21

## APIs & External Services

**Semantic classification:**
- TypeSafe System One API (`api.typesafe.ai`, model `jev-latest`) - classifies rule drift as benign rephrase / project exception / policy shift
  - SDK/Client: none; `TypeSafeClient` in `src/semantic/mod.rs` spawns `curl` (`--connect-timeout 5 --max-time 15`), passing key and body as a curl config on stdin so the key never appears in argv
  - Auth: `TYPESAFE_API_KEY` (absent or blank -> client unavailable)
  - Tests strip the key (`env_remove` in `tests/e2e_lifecycle.rs`) and use a stub `curl` (`typesafe_stub_cli`)

**Host CLIs invoked:**
- `git` - repo state, config, push/sync operations (`src/sync/`, `src/cli/mod.rs`, `src/audit/mod.rs`); stderr credentials redacted by `redact_userinfo` in `src/process.rs`
- gitleaks rules - vendored upstream v8.30.1 ruleset `src/sanitizer/rules/gitleaks.toml` evaluated in-process (`src/sanitizer/gitleaks.rs`), SHA-256 pinned by a test; not the gitleaks binary
- `sh`, `kill`, `setsid`, `flock`, `sleep` - process control (`src/process.rs` and tests)
- GPG/SSH signing config is rendered (`templates/universal/generic/allowed_signers.jinja`, `gitconfig.global.jinja`), not called directly
- MemPalace and Graphify - scaffolded by init (`template/.planning/.mempalace-stage/`, `copier.yaml` toggles `enable_mempalace`, `enable_graphify`); no runtime calls
- Agent harness configs rendered: `templates/universal/agents/claude/settings.json.jinja`, `templates/universal/agents/codex/hooks.json.jinja`

## Data Storage

**Databases:**
- None. Sync state is a local file serialised with serde (`src/sync/state.rs`)

**File Storage:**
- Local filesystem only (staging in `src/sync/staging.rs`)

**Caching:**
- None

## Authentication & Identity

**Auth Provider:**
- None for the CLI itself; TypeSafe uses a bearer key from env

## Monitoring & Observability

**Error Tracking:**
- None

**Logs:**
- Terminal output (`colored`); child stderr is summarised and URL userinfo redacted (`src/process.rs`)

## CI/CD & Deployment

**Hosting:**
- GitHub repository; no deployment target

**CI Pipeline:**
- GitHub Actions on `ubuntu-24.04`, actions pinned by SHA:
  - `.github/workflows/supply-chain.yml` - gitleaks over full history + `mise run supply-chain` (cargo-deny); on push, PR, weekly cron `0 6 * * 1`, manual
  - `.github/workflows/hygiene.yml` - `scripts/check-personal-artifacts.sh` on PR/push to `main`/`develop`
- No build/test workflow, and no hook runs tests: `scripts/hooks/pre-push` runs only cargo-deny; tests are run by hand
- `.github/dependabot.yml` - weekly grouped github-actions updates targeting `develop`; no cargo updates
- `.github/secret_scanning.yml` - excludes `src/sanitizer/rules/gitleaks.toml` from GitHub secret scanning

## Environment Configuration

**Required env vars:**
- None required; `TYPESAFE_API_KEY` optional

**Secrets location:**
- Developer environment only; no repo secrets referenced by workflows

## Webhooks & Callbacks

**Incoming:**
- None

**Outgoing:**
- None (only the TypeSafe HTTPS request above)

---

*Integration audit: 2026-11-21*
