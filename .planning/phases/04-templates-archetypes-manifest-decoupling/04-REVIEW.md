---
phase: 04-templates-archetypes-manifest-decoupling
reviewed: 2026-12-12T14:05:00Z
depth: deep
files_reviewed: 23
files_reviewed_list:
  - Cargo.toml
  - docs/SPECIFICATION.md
  - src/init.rs
  - src/main.rs
  - src/manifest/mod.rs
  - src/sanitizer/entropy.rs
  - src/sanitizer/mod.rs
  - src/sync/mod.rs
  - src/sync/state.rs
  - src/template/mod.rs
  - template/.agents/AGENTS.md
  - template/mise.toml.jinja
  - template/scratch/check-publish-boundary.sh
  - template/scratch/ci-mac.sh
  - template/scratch/new-worktree.sh
  - template/scratch/sync-personal-env.sh
  - templates/projects/agents/agents.md.jinja
  - templates/projects/agents/mise.toml.jinja
  - templates/projects/agents/scratch/check-publish-boundary.sh
  - templates/projects/agents/scratch/new-worktree.sh
  - templates/projects/agents/scratch/sync-personal-env.sh
  - templates/projects/generic/gitignore.repo
  - tests/e2e_lifecycle.rs
findings:
  critical: 1
  warning: 4
  info: 5
  total: 10
  necessity: 0
status: issues_found
---

# Phase 04: Code Review Report

**Reviewed:** 2026-12-12T14:05:00Z
**Depth:** deep
**Files Reviewed:** 23
**Status:** issues_found

## Summary

Scope: the phase-04 diff (`git diff a19ee134..HEAD`, Cargo.lock excluded) over the 23 listed files. I traced the call chains across `src/init.rs`, `src/main.rs` (Init and Sync arms, TypeSafe approval, status hints), `src/sync/mod.rs` (scan, pull, push pass 1), `src/sync/state.rs`, `src/manifest/mod.rs` and `src/template/mod.rs`, and read the shipped template and script changes.

These parts hold up under tracing: the config loader (layering, `deny_unknown_fields`, value redaction, glob compile errors), strict rendering with the gated variable name, the two-phase init (plan with no writes, backups with `create_new`, rollback when staging fails), the WR-03 hook registration, and the D-02 corpus check. `rg` over `templates/` and `template/` for the D-02 needles finds nothing (exit 1).

The main problem is the D-13 project-override marker. Init marks every committed managed file it keeps, whether or not its content differs from the template. `.ude/state.json` is per machine and git-ignored, so a fresh clone marks all 11 managed files, and push from that clone can never publish anything. I reproduced this with the built binary (CR-01). The markers are also never cleared. Status and the TypeSafe gate do not know about them, so status says "ready to push" for files push will skip, and the content of a project-only AGENTS.md can still be sent to the external API.

How the probe was run (outside the repo, in `/tmp/claude-1000/s/715179404812/scratchpad/probe1`, with HOME, XDG and git config pointed at the scratch dir): a bare template remote seeded from `templates/`; project A ran `ude init` with `central_repo` set and committed the result; B is a clone of A and ran `ude init`. Result: B's `state.json` `project_overrides` listed all 11 managed files. An edit to `scripts/check-in-container.sh` in B made status report "Locally Modified (ready to push)", and push reported "kept by init as a project-only override, never published" and exited 1. The same edit in A was published.

The necessity rubric (`necessity-review.md`) was read. No candidate met its evidence rule: the remaining extra guards are deliberate defence in depth or test seams.

## Narrative Findings (AI reviewer)

## Critical Issues

### CR-01: Init marks every committed managed file as a project-only override, so push from any fresh clone never publishes anything

**File:** `src/init.rs:584-593` (also `src/init.rs:374-381`, `src/sync/mod.rs:2337-2345`)
**Issue:** `plan_init` calls `mark_project_override` for every `KeepCommitted` and `KeepGitignore` action. `kept_committed` is every managed file that has no state record, is tracked by git and exists on disk. Whether its bytes differ from the rendered template is never checked. `.ude/state.json` is per machine and git-ignored (`templates/projects/generic/gitignore.repo`, ".ude/state.json is per machine"). So in every fresh clone of a ude project, on a new machine, for every teammate, and in CI, the first `ude init` marks all committed managed files as overrides, even when they are byte-identical to the template. Push then skips every `LocallyModified`/`LocalDeleted` change to them. Because markers are never cleared (WR-01), publishing is disabled for good on every machine except the one that ran the first init. The same thing happens to an uncommitted `.gitignore` that equals the template: `KeepGitignore` is chosen on existence alone (`src/init.rs:435`).

This goes well beyond the folded todo ("never publish files that init kept **over** the shared template"): a file whose content equals the template has not been kept over anything. Reproduced with `target/debug/ude` (see Summary): after `ude init` in a clone, `project_overrides` holds all 11 `MANAGED_RELS`, and pushing an ordinary edit exits 1 with "kept by init as a project-only override, never published". The control in the original checkout publishes the same edit. No e2e test covers push after a fresh-clone init (`test_first_init_on_fresh_clone_keeps_committed_edits` checks only init).
**Fix:** Mark a kept file only when what init keeps differs from what it would have written. Also add an e2e test for clone → init → edit → push, with the original checkout as the control.
```rust
// in the KeepCommitted branch, after reading the template bytes:
let kept_differs = match &template {
    Some(bytes) => fs::read(&target).map_err(|e| format!("Cannot read committed {}: {e}", rel.display()))? != *bytes,
    None => true, // no template: the file is the project's own
};
// carry kept_differs on the action (e.g. KeepCommitted { override_: bool })
// and mark only when it is true; same for KeepGitignore (existing != template bytes).
```

## Warnings

### WR-01: Project-override markers can never be cleared

**File:** `src/sync/state.rs:343-350`, `src/init.rs:580`
**Issue:** `project_overrides` has an insert (`mark_project_override`) and nothing that removes from it. `grep -rn project_overrides src` shows no removal site. `plan_init` starts from `prior_state.clone()`, so markers survive re-init. `remove_file`, pull's `BothDeleted` record drop and `ude sync resolve` all leave them. A file that has converged with the template, was deleted and re-created from the template by a later init, or that the user now wants to publish stays unpublishable, and no command, flag or documented procedure undoes it short of hand-editing `.ude/state.json`. Together with CR-01 this makes the wrong markers permanent.
**Fix:** Drop the marker when the file stops being an override. For example, in pull, call `state.project_overrides.remove(&key)` when the scan reads `InSync` (local == upstream) or the record is dropped (`BothDeleted`), and in `remove_file`. Document the behaviour, or provide `ude sync resolve --publish <file>` to clear a marker explicitly.

### WR-02: `ude sync status` says "ready to push" for a project-only override that push always skips

**File:** `src/main.rs:1486-1507` (`locally_modified_hint`)
**Issue:** The status hint repeats push's gates (boundary, template logic, `--force`) but not the D-13 override gate that push checks first (`src/sync/mod.rs:2337`). `FileSyncState::project_override` is set by the scan, but no code in `src/main.rs` reads it. Observed in the probe: status printed `scripts/check-in-container.sh: Locally Modified (ready to push)`, then push skipped the file and exited 1. Status and push disagree on the same file, which is the drift the shared hint function exists to prevent.
**Fix:** Pass the scanned state (or `project_override`) to the hint and return early:
```rust
if state.project_override {
    return "kept by init as a project-only override; push never publishes it".to_string();
}
```

### WR-03: The TypeSafe gate sends a project-only `.agents/AGENTS.md` to the external API and can stop the whole push over a file push would skip

**File:** `src/main.rs:1193-1253` (`typesafe_push_approval`), `src/sync/mod.rs:2296-2345`
**Issue:** `typesafe_push_approval` runs before `push_updates` and returns early only for an excluded path (`src/main.rs:1208`). It never checks `project_override`, and `AgentRuleSnapshot` does not carry it. With a logic-free agent template (the e2e rows install one, and any central repo can ship one) and a kept, edited AGENTS.md, the local content is sent to the TypeSafe API (`evaluate_drift`) even though D-13 says the file is never published. A `policy_shift` verdict without `--force`, or a local secret finding, then calls `std::process::exit(EXIT_DRIFT)` and blocks the other files the push would have published.
**Fix:** Mirror the exclude early return: load the state and skip the approval for an override.
```rust
if sync::ProjectState::load_from_dir(local_project)
    .is_ok_and(|state| state.is_project_override(rel))
{
    return fallback;
}
```

### WR-04: The scratch scripts mishandle a `refs/remotes/...` base ref that the boundary check accepts

**File:** `templates/projects/agents/scratch/new-worktree.sh:45`, `templates/projects/agents/scratch/check-publish-boundary.sh:19-21` (mirrored under `template/scratch/`)
**Issue:** `check-publish-boundary.sh` accepts `GSD_PUBLISH_BASE_REF` with or without a `refs/remotes/` prefix (`refs/remotes/${BASE_REF#refs/remotes/}`). The new splitting `git fetch "${BASE_REF%%/*}" "${BASE_REF#*/}"` assumes `<remote>/<branch>`. With `GSD_PUBLISH_BASE_REF=refs/remotes/origin/main`, `new-worktree.sh` runs `git fetch refs remotes/origin/main` and aborts under `set -e`, and the boundary hook prints the same wrong fetch hint. A value without a slash (`main`) gives `git fetch main main`.
**Fix:** Normalize once in both scripts and refuse other shapes:
```bash
BASE_REF="${BASE_REF#refs/remotes/}"
case "$BASE_REF" in */*) ;; *) echo "GSD_PUBLISH_BASE_REF must be <remote>/<branch>" >&2; exit 1 ;; esac
```

## Info

### IN-01: `sync-personal-env.sh auto` prints an error on every push when `GSD_PERSONAL_WORKSPACE` is unset

**File:** `templates/projects/agents/scratch/sync-personal-env.sh:12-16`, `templates/projects/agents/scratch/new-worktree.sh:120`
**Issue:** The worktree pre-push hook runs `sync-personal-env.sh auto || true`. Hook mode now prints the `❌ GSD_PERSONAL_WORKSPACE is not set` error and exits 1 on every push. It does not block the push, but it is noise for every user without a personal workspace. The missing-directory path just below exits 0.
**Fix:** In `auto` mode, exit 0 quietly when the variable is unset. Keep the error for `pull` and `push`.

### IN-02: SPEC claims pull "never replaces the override with the template"

**File:** `docs/SPECIFICATION.md:109-110`
**Issue:** Pull has no override-specific code. For an override whose local copy equals its ancestor (every CR-01 file), `UpstreamModified` replaces it with the new template, and `UpstreamDeleted` deletes it. The sentence overstates the guarantee.
**Fix:** Say what the code does: pull 3-way merges into an override like any recorded file, so an unedited override follows the template.

### IN-03: Test-only `detect_for_project` keeps the old type chain and reads the host home

**File:** `src/template/mod.rs:135-160` (about 19 callers in `src/sync/mod.rs` tests)
**Issue:** Production builds every context with `TemplateContext::build` + `resolve_project_type` (D-06, D-23). The `#[cfg(test)]` helper keeps the old generic fallback and `ContextRoots::from_host()`, so those unit tests use a type chain production no longer uses and depend on the host's home and XDG directories, which D-06 removed from production.
**Fix:** Move the remaining callers to `build` with fixture `ContextRoots` (as `push_ctx` already does), then delete the helper.

### IN-04: Duplicated words in the `RenderFailure::describe` doc comment

**File:** `src/template/mod.rs:245-246`
**Issue:** "followed by / followed by".
**Fix:** Drop one of them.

### IN-05: The global config location is documented as `~/.config`, but macOS reads `~/Library/Application Support`

**File:** `src/main.rs:1669-1680` (`user_config_dir`), `docs/SPECIFICATION.md:129,165`
**Issue:** `directories::BaseDirs::config_dir()` is `$HOME/Library/Application Support` on macOS. The spec and the doc comment say `~/.config/ude/config.toml` / "XDG_CONFIG_HOME when absolute, else $HOME/.config", which is true only on Linux. A macOS user following the spec writes a global layer that ude never reads.
**Fix:** Document the per-platform path, or resolve `$XDG_CONFIG_HOME`, then `$HOME/.config`, on every Unix.

---

_Reviewed: 2026-12-12T14:05:00Z_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: deep_
