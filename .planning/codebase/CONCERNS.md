---
last_mapped_commit: 4c989438704756ce0fc9ee95f24d3f493f6606d3
last_mapped_at: 2026-11-21
---
# Codebase Concerns

**Analysis Date:** 2026-11-21

## Tech Debt

**Monolithic sync module:**
- Issue: `src/sync/mod.rs` is 19,867 lines (production code plus ~147 inline `#[test]` functions), about 57% of all Rust in the repo. Scan, render, merge, push, remote clone and path-safety logic share one file.
- Files: `src/sync/mod.rs`, siblings `src/sync/merge.rs`, `src/sync/staging.rs`, `src/sync/state.rs`
- Impact: Hard to review, slow to navigate, high merge-conflict rate across phase branches; graph/grep results are dominated by this file.
- Fix approach: Split by responsibility (scan/classify, push, pull, remote/git plumbing, path safety) into submodules under `src/sync/`; move inline tests into per-submodule `#[cfg(test)]` blocks. Refactor with the full suite green before and after.

**Exit paths scattered through `main`:**
- Issue: `src/main.rs` calls `std::process::exit` at ~30 sites (lines 63-484) with a mix of literals `1`/`2` and `EXIT_HARD_FAILURE`.
- Files: `src/main.rs`, `src/cli/mod.rs`
- Impact: The POSIX exit contract (0 clean / 1 drift / 2 critical, CLI-04) is enforced by convention only; easy to regress.
- Fix approach: One pure `outcome -> exit code` mapping per command (Pattern 2 in `.planning/phases/03-doctor-cli-hardening/03-RESEARCH.md`), commands return a result, a single exit site in `main`.

**Heavy `unwrap`/`expect` use:**
- Issue: `src/sync/mod.rs` has ~890 `unwrap()`/`expect(` occurrences, `src/sync/state.rs` ~70, `src/process.rs` ~24 (counts include inline tests; production share not separated).
- Files: `src/sync/mod.rs`, `src/sync/state.rs`, `src/process.rs`
- Impact: Any production unwrap is a panic, which bypasses the exit-code contract.
- Fix approach: Audit non-test occurrences; replace with `?` and typed errors; add `clippy::unwrap_used` for non-test code.

**Semantic gate (Gate 4) is a placeholder:**
- Issue: `src/semantic/mod.rs` implements `TypeSafeClient` and verdict models, but pipeline wiring, config (`[sync.semantic]`), credential resolution and timeouts are not done.
- Files: `src/semantic/mod.rs`, `src/main.rs`, `docs/BACKLOG.md` item 1
- Impact: AGENTS.md policy drift is not audited semantically; fail-closed behaviour (SEC-05) is phase 03 scope.
- Fix approach: Follow Pattern 5 in `03-RESEARCH.md`; add mock-HTTP tests.

**Duplicated template trees:**
- Issue: `template/` and `templates/projects/` carry near-identical scripts and hooks (e.g. `template/scratch/new-worktree.sh` and `templates/projects/agents/scratch/new-worktree.sh`, both `pre-commit` hooks).
- Files: `template/`, `templates/projects/agents/`, `templates/projects/generic/`
- Impact: Fixes must be applied twice; drift between copies goes unnoticed.
- Fix approach: Pick one source tree (or generate one from the other) and add a test asserting equality until merged.

**Vendored gitleaks config uses deprecated syntax:**
- Issue: `# TODO: change to [[allowlists]]` on the singular `[allowlist]` table.
- Files: `src/sanitizer/rules/gitleaks.toml:21`
- Impact: Breaks when gitleaks drops the old key; also its 16 public example keys trip GitHub secret scanning (handled by `.github/secret_scanning.yml`).
- Fix approach: Track upstream gitleaks rule updates; migrate on next vendor refresh.

## Known Bugs

All below are logged in `.planning/todos/pending/`.

**Init-kept files are published as shared templates (major):**
- Symptoms: A custom `.gitignore` kept by `ude init` reads "Locally Modified"; the next `ude sync push` overwrites upstream `gitignore.repo` for every project. Same when the template is absent.
- Files: `src/main.rs`, `src/sync/mod.rs`, `src/sync/state.rs`
- Trigger: init over a custom `.gitignore`, then push.
- Workaround: `git revert` upstream.

**One symlinked managed file aborts all sync commands (major):**
- Symptoms: `scan_project` propagates the symlink refusal with `?`; status/pull/push exit 2 for all managed files. Init still reports the symlink as "kept".
- Files: `src/sync/mod.rs` (`read_if_present` in `scan_project`), `src/main.rs` (`kept_committed`)
- Trigger: committed `.agents/AGENTS.md -> ../CLAUDE.md`.
- Workaround: replace the link with a regular file.

**Symlinked project root (major):**
- Symptoms: `refuse_symlink_under` never checks the root; `ude init --path link` writes into the target and then fails to save `.ude/state.json` (now exits 2, but files are already written).
- Files: `src/main.rs`, `src/sync/mod.rs`
- Workaround: pass the canonical path.

**Init refusals after writes (minor):** unreadable `.gitignore` or committed file refusal happens after `.gitconfig`/scaffolding are written. Files: `src/main.rs`.

**Home-path placeholder leak (minor, latent):** `{{ user.home }}` followed by `, ; . ) }` is not reversed on push, publishing the pusher's absolute home path. Files: `src/sync/mod.rs`.

**push_updates renders with host home (minor):** `dummy_ctx` from `TemplateContext::detect_for_project` ignores the `user_home`/`xdg_config` arguments. Files: `src/sync/mod.rs` (`push_updates`).

**Doctor audits a fixed allowed_signers path (minor):** reads `$XDG_CONFIG_HOME/git/allowed_signers`, not `gpg.ssh.allowedSignersFile`. Files: `src/audit/mod.rs` (`audit_host`). Reasoned, not reproduced.

## Security Considerations

**TOCTOU symlink writes:**
- Risk: Init/sync check symlinks once, then write with link-following APIs; a symlink planted mid-run redirects a write outside the project (reproduced for init).
- Files: `src/main.rs` (`copy_template_file`, `render_and_write`), `src/sync/staging.rs` (`StagedTransaction`)
- Current mitigation: pre-flight `refuse_symlink_under`; committed symlinks refused.
- Recommendations: dir-handle-relative opens with `O_NOFOLLOW`/`openat2 RESOLVE_BENEATH` (cap-std or rustix), with a Windows story.

**Missing `--` before clone URL:**
- Risk: `ensure_remote_repo` runs `git clone --depth 1 -b <branch> <remote_url> <target>`; a manifest URL beginning with `-` is parsed as an option.
- Files: `src/sync/mod.rs` (`ensure_remote_repo`)
- Current mitigation: none on clone; `ls-remote`/`push` already use `--`.
- Recommendations: insert `--`; test with a `-`-prefixed URL plus a normal control.

**Generated projects' pre-commit does not scan secrets:**
- Risk: Template hooks chain to the developer's global hook for gitleaks; with none or no gitleaks on PATH, commits proceed unscanned.
- Files: `template/scripts/hooks/pre-commit`, `templates/projects/generic/hooks/pre-commit`
- Current mitigation: this repo's own `scripts/hooks/pre-commit` with pinned gitleaks in `mise.toml`.
- Recommendations: template hook runs `gitleaks git --pre-commit --staged --redact` and fails hard when absent.

**Accepted residual: global git redirect keys:**
- Risk: global `url.*.insteadOf` and other redirect keys can reroute pushes (T-02-77, accepted by operator).
- Files: `src/sync/mod.rs`; register in `.planning/phases/02-sanitizer-boundaries-security-hardening/`
- Recommendations: revisit when hermetic git config is extended.

## Performance Bottlenecks

**Shallow clone per sync operation:**
- Problem: `ensure_remote_repo` clones/fetches the template remote with external `git` subprocesses.
- Files: `src/sync/mod.rs`, `src/process.rs`
- Cause: subprocess-based git plumbing; not measured.
- Improvement path: measure first; cache checkout reuse if it shows up.

No measured bottleneck detected.

## Fragile Areas

**Path-safety and staging:**
- Files: `src/sync/staging.rs`, `src/sync/mod.rs` (`validate_safe_write_target`, `refuse_symlink_under`, unsafe-path refusal ~line 4053)
- Why fragile: Several independent guards must agree; review rounds repeatedly reproduced bypasses that green tests missed.
- Safe modification: Add a reproducing e2e test with a negative control before changing any guard; run external review.
- Test coverage: unit table at `src/sync/mod.rs` ~7586 and `tests/e2e_lifecycle.rs`.

**Sanitizer/entropy detection:**
- Files: `src/sanitizer/entropy.rs`, `src/sanitizer/gitleaks.rs`, `src/sanitizer/mod.rs`
- Why fragile: Thresholds tuned by sample; 64-char base36 tokens need recalibration (todo 2026-10-23).
- Safe modification: keep known-positive and known-negative samples in tests for every threshold change.

**Platform-conditional code:**
- Files: `src/` (~458 `cfg(unix)`/`cfg(windows)` lines)
- Why fragile: Windows paths are not exercised in CI (phase 999.1 backlog).

## Scaling Limits

Not applicable: single-user CLI; managed file set is small (11 files).

## Dependencies at Risk

**Vendored gitleaks rules:** `src/sanitizer/rules/gitleaks.toml` (with `LICENSE-gitleaks`) must be refreshed by hand; no update automation. Migration: scripted vendor refresh pinned to a gitleaks tag.

## Missing Critical Features

**Per-file refused status:** no `SyncStatus` variant for refused files, blocking partial sync (see symlink bug).
**Project-only override state class:** needed to stop init-kept files from publishing.
**CI test/lint job:** `.github/workflows/` contains only `hygiene.yml` and `supply-chain.yml`; neither runs tests or clippy (`supply-chain.yml` runs gitleaks and `mise run supply-chain`, which is cargo-deny only). No hook runs them either (`scripts/hooks/pre-push` runs cargo-deny), so tests are run by hand only.

## Test Coverage Gaps

**Generated hook behaviour:**
- What's not tested: commit-msg, pre-commit branch protection, pre-push scrubbing of generated hooks.
- Files: `template/scripts/hooks/`, `templates/projects/generic/hooks/`; planned `tests/hooks_chaining.rs` (`docs/BACKLOG.md` item 2)
- Risk: broken hooks ship silently. Priority: High

**Live GitHub remote:**
- What's not tested: `gh` auth failures, rate limits, real push/PR.
- Files: `src/sync/mod.rs` (`push_to_remote`)
- Risk: offline fixtures miss real failure modes. Priority: Medium

**Push assertions after init:**
- What's not tested: `test_init_keeps_uncommitted_gitignore_when_template_is_absent` stops at pull; two push gaps from phase 01 verification (todo 2026-10-22).
- Files: `tests/e2e_lifecycle.rs`
- Risk: template-publishing regressions. Priority: High

**Windows runtime:** no Windows execution of sync engine (`.planning/phases/999.1-windows-runtime-checks-for-phase-01-sync-engine`). Priority: Medium

---

*Concerns audit: 2026-11-21*
