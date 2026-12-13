---
phase: 04-templates-archetypes-manifest-decoupling
reviewed: 2026-12-12T18:10:00Z
depth: deep
files_reviewed: 15
files_reviewed_list:
  - docs/SPECIFICATION.md
  - src/cli/mod.rs
  - src/init.rs
  - src/main.rs
  - src/sync/mod.rs
  - src/sync/state.rs
  - src/template/mod.rs
  - template/.agents/AGENTS.md
  - template/scratch/check-publish-boundary.sh
  - template/scratch/ci-mac.sh
  - template/scratch/new-worktree.sh
  - templates/projects/agents/agents.md.jinja
  - templates/projects/agents/scratch/check-publish-boundary.sh
  - templates/projects/agents/scratch/new-worktree.sh
  - tests/e2e_lifecycle.rs
findings:
  critical: 0
  warning: 2
  info: 9
  total: 11
  necessity: 0
status: issues_found
---

# Phase 04: Code Review Report (re-review after gap plans 04-11..04-15)

**Reviewed:** 2026-12-12T18:10:00Z
**Depth:** deep
**Files Reviewed:** 15
**Status:** issues_found

## Summary

Scope: `git diff 7b3a7d84..HEAD` over the 15 listed files (plans 04-11 to 04-15). I traced init marking (`kept_differs`, the re-init clear loop), pull clearing, `ProjectState::remove_file`, the three new `ude sync resolve` flags (`set_project_override`, `take_template`, `upstream_write_bytes`), the status, pull and push hint code in `src/main.rs`, the TypeSafe early return, and the scratch-script base-ref block in both template trees.

The critical finding is fixed. I reproduced the CR-01 scenario with `target/debug/ude` built at HEAD 6dca5f6, using a bare template remote as `central_repo`. A ran init and committed, B cloned A and ran init, then B edited `scripts/check-in-container.sh` and ran `ude sync push`. B's `project_overrides` is empty, status says "ready to push", push exits 0, and the remote's HEAD template ends with the clone's edit. The failing control is the previous review's run of the same scenario at the earlier HEAD, where push exited 1. `cargo test` passes (596 unit tests, 1 ignored; 193 e2e).

These parts hold up under tracing and probes:
- `take_template` checks everything before it writes. It refuses `../x`, `scripts/../.gitconfig`, unmanaged and untracked paths, a missing `state.json`, an open conflict, a symlinked file (`read_resolve_local` runs before the backup) and a render failure. The backup uses `create_new`, and files are committed before the state.
- Pull clears a mark only for In Sync and Upstream Modified. Pull always writes an Upstream Modified file (`src/sync/mod.rs:2075-2117`), so a cleared mark never leaves a differing file behind.
- `remove_file` callers: none of them records the same path again with the file still on disk. `KeptUnmanaged` turns the file into an unmanaged tombstone, which is never published.
- In probe p3, a genuinely project-only file with no template got a shared template later. The file went to Conflicted, not overwritten, and kept its mark.
- The TypeSafe early return cannot skip the check for a file that will be published. Push publishes only `LocallyModified` and `LocalDeleted` files (`src/sync/mod.rs:2597-2604`), and the override gate (`src/sync/mod.rs:2519-2527`) skips both statuses for a marked file. Both read the same `state.json` in one process.
- The scratch-script normalisation handles `refs/remotes/origin/main`, and ci-mac.sh's later uses (`:65`, `:161`, `:207`) now get the short form.

The new defects are in the override user interface:
- An init mark on a file that has no state record can be removed but never set again. Status offers a route that refuses with advice that leads nowhere (WR-05).
- Status, push and `--publish` promise publication for marked files that push never publishes anyway, because they are local-only paths or logic templates (WR-06).
- Smaller items are listed under Info.

Necessity: `necessity-review.md` was read. One candidate was the TypeSafe "could not read .ude/state.json" branch, which classification already covered. It reads a file, which is a trust boundary under the rubric, so it is not a necessity finding. No other candidate met the evidence rule.

Hygiene: all probes ran under `/tmp/claude-1000/s/715179404812/scratchpad/rr`, with HOME, XDG and git config pointed there. Every probe project had its own `templates/` store. `git status --short --ignored -- templates/ template/` is empty after the probes and the full test run.

## Previous findings

| ID | Status | Evidence |
|----|--------|----------|
| CR-01 | fixed | `kept_differs` (`src/init.rs:320-324`) gates marking at `:443` and `:481`. Reproduced with the built binary (probe p1): B's `project_overrides` is null, push exits 0, and the remote HEAD template ends with `# clone edit`. Covered by e2e `test_clone_init_edit_push_publishes` with A as control and a `templates/` snapshot. |
| WR-01 | fixed, with a residual gap (WR-05) | Marks are cleared by `clear_project_override` (`src/sync/state.rs:351`), pull (`src/sync/mod.rs:2207-2215, 2320-2323`), re-init (`src/init.rs:626-644`), `remove_file` (`state.rs:362-366`), `--publish` and `--take-template`. Probe p2: a hand mark on unchanged `mise.toml` was cleared by the next pull, with the documented line. Residual: a mark on a file with no record cannot be set again (WR-05). |
| WR-02 | fixed, with a new wording defect (WR-06) | `locally_modified_hint` returns early for a marked file (`src/main.rs:1597-1600`), and the LocalDeleted hint does the same (`:641`). Probe p2 status: `.gitconfig: Locally Modified (project-only override, not published)`. The route lines it now prints are the subject of WR-06. |
| WR-03 | fixed | `typesafe_push_approval` returns before any snapshot or send when `.agents/AGENTS.md` is marked (`src/main.rs:1303-1319`). Push never publishes a marked AGENTS.md in any status (see Summary), so the early return cannot skip a file that will be published. |
| WR-04 | fixed | All five scripts normalise `refs/remotes/` once and refuse values without a slash before any fetch or diff. Unit rows run the shipped scripts in a scratch repo (`test_publish_boundary_base_ref_rows`, `test_new_worktree_fetches_remote_tracking_base_ref`). The `refs/heads/...` residual is IN-09. |
| IN-01 | still open | `templates/projects/agents/scratch/sync-personal-env.sh:12-16` is unchanged: `auto` mode still exits 1 with the error when `GSD_PERSONAL_WORKSPACE` is unset. |
| IN-02 | fixed | `docs/SPECIFICATION.md` §2.3 pull now says it "Merges upstream template changes into a project-only override ... like any recorded file: an unedited override follows the template". |
| IN-03 | still open, and grew | `detect_for_project` is still `#[cfg(test)]` in `src/template/mod.rs:135`, with 22 references in `src/sync/mod.rs`. This round added 2, in `test_resolve_take_template_rows` (`ctx_for`). |
| IN-04 | still open | `src/template/mod.rs:245-246` still reads "followed by / followed by". |
| IN-05 | still open | `src/main.rs:1782-1791` and `docs/SPECIFICATION.md:199,235` still document `~/.config` only. |

## Narrative Findings (AI reviewer)

## Warnings

### WR-05: A mark on a file with no state record cannot be set again, and status offers a route that refuses

**File:** `src/init.rs:480-487`, `src/sync/mod.rs:1673-1678` (`set_project_override`), `src/sync/mod.rs:1717-1722` (`take_template`), `src/main.rs:603-606, 2047-2066`
**Issue:** Init marks a kept `.gitignore` that has no shared template, but records nothing for it (`if let Some(bytes) = template { records.push(..) }`). A committed file with no template is likewise recorded only as a kept-unmanaged tombstone. Both flags that act on such a mark require a `files` record (`get_ancestor_hash(rel)`). In probe p4 (a store without `gitignore.repo` and a project `.gitignore` of `secrets/`), the result was:
- `ude sync status` prints `.gitignore: Locally Modified (project-only override, not published)` with the route `to take the shared template: ude sync resolve .gitignore --take-template`.
- That command exits 2 with `.gitignore is not tracked; run ude init or ude sync pull first`. Neither command creates a record for this file: re-init takes the `KeepGitignore` path again, and pull sees Locally Modified and does nothing. The advice leads nowhere.
- `ude sync resolve .gitignore --publish` succeeds, and the next `ude sync push` synchronizes 1 file and creates `templates/projects/generic/gitignore.repo` from the project's own `.gitignore`.
- After `--publish`, `ude sync resolve .gitignore --project-only` refuses with "is not tracked". The init mark is gone for good, which goes against D-27's "a way to mark and to unmark".

**Fix:** Let `--project-only` accept a managed path that exists locally and has a kept tombstone or no record, as init itself does. Pass to `override_route_lines` whether a shared template exists, so status and push do not offer `--take-template` when there is nothing to take. Also change the "is not tracked" advice for a path that has a local file and no template:
```rust
// set_project_override, project_only branch
let tracked = state.get_ancestor_hash(rel).is_some();
let local = read_resolve_local(local_root, rel)?;
if !tracked && local.is_none() {
    return Err(format!("{} is not tracked and does not exist", rel.display()));
}
```

### WR-06: Route lines and the `--publish` confirmation promise publication for files push never publishes

**File:** `src/main.rs:1597-1600` (`locally_modified_hint`), `src/main.rs:603-606, 664-667, 1031-1033, 2047-2066` (`override_route_lines`), `src/main.rs:1957-1961` (`run_sync_mark`, `Unmarked`)
**Issue:** The hint returns "project-only override, not published" before the boundary and template-logic checks. Every marked file then gets the route `to publish your version over it: ude sync resolve <file> --publish`. After `--publish`, `run_sync_mark` prints "the next ude sync push publishes your local version over the shared template", with no checks. That is false for local-only paths (`.agents/**`, `scratch/**`, `mise.toml`) and for logic templates (the shipped `agents.md.jinja`, which D-29 keeps unpushable). Init marks exactly these files in a clone whenever a team commits an edit to them.

Probe p5: a clone of A with a committed AGENTS.md rule and a `scratch/new-worktree.sh` edit. Status shows both files with the `--publish` route. `--publish` confirms that the next push publishes each one. Push then skips both: "contains template logic" and "local-only path that push never publishes". This is the status/push disagreement that WR-02 was about, now in the routes.
**Fix:** Build the routes from the same gates push applies. Compute `push_boundary(file)` and `logic_template(template_root, file)` once. When the file is `PushBoundary::Never` or its template has logic, leave out the `--publish` route, and print in `run_sync_mark` a line saying that push does not publish this path even unmarked. For example, give `override_route_lines` a `publishable: bool` parameter and return only the `--take-template` line when it is false.

## Info

### IN-01: `sync-personal-env.sh auto` prints an error on every push when `GSD_PERSONAL_WORKSPACE` is unset (carried over, still open)

**File:** `templates/projects/agents/scratch/sync-personal-env.sh:12-16`
**Issue:** Unchanged since the previous review.
**Fix:** In `auto` mode, exit 0 quietly when the variable is unset.

### IN-03: Test-only `detect_for_project` keeps the old type chain and reads the host home (carried over, still open)

**File:** `src/template/mod.rs:132-160`, `src/sync/mod.rs` (22 references, 2 new in `test_resolve_take_template_rows`)
**Issue:** The new take-template unit rows build their context with the legacy helper instead of `TemplateContext::build` with fixture `ContextRoots`. So they render with host HOME and XDG values, not the context production uses (`sync_context`, `src/main.rs:1267`).
**Fix:** Use `push_ctx`-style fixture roots in the new rows, then move the remaining callers and delete the helper.

### IN-04: Duplicated words in the `RenderFailure::describe` doc comment (carried over, still open)

**File:** `src/template/mod.rs:245-246`
**Issue:** The comment says "followed by" twice.
**Fix:** Drop one of them.

### IN-05: The global config location is documented as `~/.config`, but macOS reads `~/Library/Application Support` (carried over, still open)

**File:** `src/main.rs:1782-1791`, `docs/SPECIFICATION.md:199,235`
**Issue:** Unchanged.
**Fix:** Document the path for each platform, or resolve the XDG path on every Unix.

### IN-06: `--take-template` and `--project-only` ignore `sync.exclude`

**File:** `src/sync/mod.rs:1663-1767`
**Issue:** `sync.exclude` (D-21) keeps a path out of scan (`src/sync/mod.rs:1400`) and out of the TypeSafe gate (`src/main.rs:1297`). The new engine entry points never call `self.excludes(rel)`. Probe p2(e): with `exclude = ["scripts/check-in-container.sh"]`, status does not list the file, but `ude sync resolve scripts/check-in-container.sh --take-template` replaced it, wrote a `.bak` and wrote a state record for the excluded path. The command is explicit and the backup keeps the data, which is why this is Info.
**Fix:** Refuse excluded paths in `set_project_override` and `take_template` with "<file> is excluded by sync.exclude", or document that resolve works on excluded paths.

### IN-07: A take-template failure after the backup does not say what is already on disk

**File:** `src/sync/mod.rs:1751-1767`
**Issue:** The backup is written outside the transaction. A later failure (`stage_write`, `stage_to_dir`, `transaction.commit`) returns only the error, so the user is not told that `<file>.ude-<stamp>.bak` was created. If `staged_state.commit()` fails after the file commit, the file already holds the render while `state.json` still has the old ancestor and the mark. The error does not say the file was replaced. This is safe, because the mark stays and push skips the file, but it is confusing.
**Fix:** Map later errors to include the backup path. On a failed state commit, say "<file> was replaced (backup at ...); state.json was not updated, run the command again".

### IN-08: A genuine project-only override keeps both `ude sync status` and `ude sync push` at exit 1 for good

**File:** `src/main.rs:51` (`status_needs_attention`), `src/main.rs:1025-1034`, `docs/SPECIFICATION.md:117, 282`
**Issue:** Probe p6: a clone whose only difference is a team-edited `.gitconfig` (marked) gets push exit 1 ("synchronized 0 file(s)", then ".gitconfig: project-only override, not published") and status exit 1, on every run. The 04-15 summary records the status exit code as an open operator question, but not the push one. While a project keeps any intended override, neither command can serve as a CI gate.
**Fix:** Add the push exit code to the open operator question. If overrides are meant to be permanent, report them as information (exit 0) with a separate line.

### IN-09: The base-ref shape check still accepts `refs/heads/<branch>` and prints a misleading fetch hint

**File:** `templates/projects/agents/scratch/check-publish-boundary.sh:6-13, 27-31`, `templates/projects/agents/scratch/new-worktree.sh:19-26, 49` (mirrored under `template/scratch/`)
**Issue:** `?*/?*` matches `refs/heads/main`. The boundary hook then prints `git fetch refs heads/main`, and `new-worktree.sh` runs it and aborts under `set -e`. This fails closed, and 04-12 records it as a known limitation.
**Fix:** Add a `refs/*)` arm before `?*/?*` that refuses with the same shape message.

### IN-10: The doc comment for `open_sync_templates` is attached to `user_config_dir`

**File:** `src/main.rs:1777-1785`
**Issue:** Lines 1777-1781 ("Template root for a sync action ... Exits with EXIT_HARD_FAILURE ...") are an older comment. Commit ef6a772 inserted `user_config_dir` between that comment and the function it described, so rustdoc for `user_config_dir` now opens with an unrelated paragraph.
**Fix:** Move lines 1777-1781 to `open_sync_templates` (`src/main.rs:1844`), or delete them.

---

_Reviewed: 2026-12-12T18:10:00Z_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: deep_
