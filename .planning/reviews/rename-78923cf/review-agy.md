## CONFIRMED Findings

### 1. [blocking] State migration in `StagedState::commit` runs after file commits without checking legacy writability, and `names::adopt` has check-then-act races
- **Locations:**
  - [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/state.rs#L106-L127):
    ```rust
    if names::adopt(&self.target, &legacy)? {
        eprintln!(
            "  Moved {} to {STATE_FILE_REL}; .gitignore must cover the new name",
            names::LEGACY_STATE_FILE
        );
    }
    self.temp.persist(&self.target).map_err(|e| {
    ```
  - [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/state.rs#L229-L256) (`stage_to_dir` creates `.eidetic/` and checks its writability via `NamedTempFile::new_in`, never checking `.ude/`).
  - [src/names.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/names.rs#L89-L93):
    ```rust
    if resolve(current, legacy)? == legacy {
        fs::rename(legacy, current).map_err(failed)?;
    } else {
        fs::remove_file(legacy).map_err(failed)?;
    }
    ```
  - Callers committing mutations before `staged.commit()`: [src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/mod.rs#L1647-L1655) (`resolve_conflict` removes `.conflict` sidecar first), [src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/mod.rs#L1765-L1770) (`take_template` writes backup and commits file first), [src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/mod.rs#L2332-L2342) (`pull_updates` commits managed files first), [src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/mod.rs#L260-L285) (`StagedPush::apply` commits upstream templates first).
- **Failure scenarios:**
  1. **Partial migration on non-writable `.ude/`:** A pre-rename project has `.ude/state.json` inside a read-only `.ude/` directory (`chmod 0555`), while project root is writable. `load_from_dir` and `stage_to_dir` both succeed (and `stage_to_dir` creates `.eidetic/`). `pull_updates`, `take_template`, `resolve_conflict`, or local `push_updates` then commits all file writes/deletions to disk, and only afterward does `StagedState::commit` call `names::adopt`, failing `fs::rename(".ude/state.json", ".eidetic/state.json")` with `EACCES`. Working tree / upstream templates are mutated and `.eidetic/` is left created, while state stays stale at `.ude/state.json`.
  2. **Concurrency / TOCTOU in `adopt`:** Between `resolve(current, legacy)` returning `Ok(legacy)` and `fs::rename(legacy, current)`, if another process creates a different `.eidetic/state.json`, Unix `rename` silently clobbers the newer `.eidetic/state.json` instead of refusing the differing pair. Conversely, when both exist identically (`resolve` returns `Ok(current)`), if `legacy` is updated or `current` is removed before `fs::remove_file(legacy)`, `adopt` deletes the updated `legacy`. Also, two concurrent `eidetic` saves on a `.ude/state.json` project race: the second fails in `adopt` with `ENOENT` *after* committing its file changes.

---

### 2. [medium] Conflicting `.eidetic/state.json` and `.ude/state.json` writes disk artifacts and contacts remotes before stopping
- **Locations:**
  - [docs/SPECIFICATION.md](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/docs/SPECIFICATION.md#L453-L455):
    > **Both names at once.** When a configuration file, the state file or the variable exists under both names with different values, the command stops, names both and changes nothing.
  - [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/main.rs#L549-L569) (`SyncAction::Resolve { take_template: true }`), [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/main.rs#L577-L605) (`Status`), [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/main.rs#L757-L778) (`Pull`), [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/main.rs#L924-L925) and [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/main.rs#L1227) (`Push`), vs. [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/main.rs#L249) (`Init`, which loads state before opening templates).
  - [src/template/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/template/mod.rs#L200-L208):
    ```rust
    pub fn recorded_project_type(project_dir: &Path) -> Option<String> {
        let state_path = crate::names::resolve(
            &project_dir.join(crate::names::STATE_FILE),
            &project_dir.join(crate::names::LEGACY_STATE_FILE),
        )
        .ok()?;
    ```
  - [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/main.rs#L1339-L1344) (`typesafe_push_approval` catches `load_from_dir` error, prints `could not read .eidetic/state.json`, and falls through).
- **Failure scenarios:**
  1. **Local `eidetic sync push` (no `--remote`)** with differing `.eidetic/state.json` and `.ude/state.json`: `with_local_template_push` ([src/main.rs:1227](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/main.rs#L1227)) runs *before* `ProjectState::load_from_dir`, creating `<templates>/.eidetic/cache/local-push/`, `push.lock`, and `.gitignore` on disk before `push_updates` stops with exit 2.
  2. **Read-only `eidetic sync status --remote <url>`** (and `pull`, `push`, `resolve --take-template` with `--remote` or `sync.central_repo`) with differing state files: `open_sync_templates` / `open_push_templates` runs before `ProjectState::load_from_dir`, creating `~/.cache/eidetic/`, writing lockfiles, and executing `git clone`/`git fetch`/`git reset --hard`/`git clean -fd` (plus `git ls-remote` for push) before stopping.
  3. **`recorded_project_type` bypasses symlink checks:** Unlike `ProjectState::load_from_dir`, `recorded_project_type` does not call `refuse_symlink_under` before `names::resolve` and `fs::read_to_string`, so `sync_context` follows a symlinked `.ude/state.json` or `.eidetic/state.json` before `scan_project` rejects it.

---

### 3. [medium] Pre-rename ignore protection breaks on state move/conflict, and `eidetic doctor` hides an already-committed `.eidetic/state.json`
- **Locations:**
  - [src/audit/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/audit/mod.rs#L670-L709):
    ```rust
        match (tracked, ignored) {
            (Ok(true), Ok(true)) => {
                return CheckStatus::Warning(format!(
                    "{path} is tracked by git but is per-machine sync state that .gitignore ignores; ..."
                ));
            }
            ...
            (_, Ok(ignored)) => *ignored_name = ignored,
        }
    }
    if ignored_names == [false, true] {
        return CheckStatus::Warning(format!(
            ".gitignore ignores {legacy}, the old name of the per-machine sync state, but not {SYNC_STATE_PATH} ..."
        ));
    }
    ```
  - [templates/projects/generic/gitignore.repo](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/templates/projects/generic/gitignore.repo#L29-L44) (edits at the very tail of the file, lines 29–44).
  - [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/state.rs#L112-L117) (`Moved .ude/state.json to .eidetic/state.json; .gitignore must cover the new name`).
- **Failure scenarios:**
  1. A pre-rename project has `.gitignore` ignoring `.ude/state.json` (not `.eidetic/state.json`). Running `eidetic init`, `eidetic sync push`, `eidetic sync resolve`, or `eidetic sync pull` where local additions at the bottom of `.gitignore` conflict with the renamed tail of `gitignore.repo` saves state and moves `.ude/state.json` -> `.eidetic/state.json` while `.gitignore` still does not cover `.eidetic/state.json`.
  2. If the user runs `git add -A && git commit`, `.eidetic/state.json` is now tracked in git. Running `eidetic doctor` sees `(tracked = Ok(true), ignored = Ok(false))` for `.eidetic/state.json`, which skips the tracked-state warning and only emits the missing-ignore-rule warning — never telling the user that `.eidetic/state.json` is already committed and needs `git rm --cached .eidetic/state.json`.
  3. Similarly, before `.gitignore` is updated, `eidetic init` and `eidetic sync resolve --take-template` write `*.eidetic-*.bak` and `.eidetic/.tmp*`, neither of which is ignored. Adding only `.eidetic/state.json` (per the `StagedState::commit` reminder) makes `eidetic doctor` return `Pass` while `*.eidetic-*.bak` and `.eidetic/.tmp*` remain unignored.

---

### 4. [medium] Legacy `../share/ude/templates` shadows new `<data_dir>/eidetic/templates`
- **Locations:**
  - [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/main.rs#L2112-L2126):
    ```rust
    if let Ok(exe_path) = std::env::current_exe()
        && let Some(parent) = exe_path.parent()
    {
        for rel in ["../../templates", "../templates"]
            .into_iter()
            .chain(names::SHARE_TEMPLATES)
        {
            candidates.push(parent.join(rel));
        }
    }
    if let Some(base_dirs) = directories::BaseDirs::new() {
        candidates.extend(names::DATA_TEMPLATES.map(|rel| base_dirs.data_dir().join(rel)));
    }
    ```
  - [docs/SPECIFICATION.md](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/docs/SPECIFICATION.md#L447):
    `| ude/templates in the data and share directories | eidetic/templates | Searched after the new directory. |`
- **Failure scenario:** `eidetic` is installed under a prefix where an older `ude` install left `../share/ude/templates` (e.g., `/usr/local/share/ude/templates`, or `~/.local/share/ude/templates` when `$XDG_DATA_HOME` points elsewhere) and the user installs new templates in `<data_dir>/eidetic/templates`. Because `SHARE_TEMPLATES[1]` (`../share/ude/templates`) is appended before `DATA_TEMPLATES[0]` (`eidetic/templates`), `first_eidetic_templates` picks the legacy `ude` share tree over the new `eidetic` data tree, silently serving pre-rename templates (`gitignore.repo` without `.eidetic/state.json`, `check-in-container.sh` without `EIDETIC_CONTAINER_IMAGE`).

---

### 5. [medium] Callers disagree on unreadable and dangling-symlink legacy state paths
- **Locations:**
  - [src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/mod.rs#L4895-L4906):
    ```rust
    fn require_state_file(local_root: &Path) -> Result<(), String> {
        if [STATE_FILE_REL, names::LEGACY_STATE_FILE]
            .iter()
            .all(|rel| fs::symlink_metadata(local_root.join(rel)).is_err())
        {
            return Err(format!(
                "No {STATE_FILE_REL} in {}; run eidetic init first",
                local_root.display()
            ));
        }
        Ok(())
    }
    ```
  - Compare [src/names.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/names.rs#L34-L39):
    ```rust
    fn present(path: &Path) -> bool {
        match fs::symlink_metadata(path) {
            Ok(_) => true,
            Err(e) => !matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory),
        }
    }
    ```
  - [src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/mod.rs#L4868-L4885) (`validate_safe_write_target` checks `if dir.exists()`) vs. [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/state.rs#L155-L156) (`load_from_dir` calls `refuse_symlink_under`).
- **Failure scenarios:**
  1. If `.ude/` has mode `0000` (permission denied) and `.eidetic/state.json` does not exist, `require_state_file` collapses `ErrorKind::PermissionDenied` into `"No .eidetic/state.json in ...; run eidetic init first"` for `sync resolve --project-only` / `--publish` / `--take-template`, disagreeing with `names::present` and `ProjectState::load_from_dir` (which report the real permission error).
  2. If `.ude` is a dangling symlink (`ln -s /nonexistent .ude`), `ProjectState::load_from_dir` refuses it via `refuse_symlink_under`, while `ProjectState::stage_to_dir` / `save_to_dir` silently accepts it because `validate_safe_write_target` uses `dir.exists()` (false for dangling symlinks) and `names::present` gets `NotFound`.
  3. Also, dropping an uncommitted `StagedState` from `stage_to_dir` ([src/sync/state.rs:234-236](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/state.rs#L234-L236)) leaves a newly created empty `.eidetic/` directory on disk.

---

### 6. [medium] Naming tests pass without exercising several claims and omit key negative controls
- **Locations & gaps:**
  1. **Default-value no-op check in [tests/naming.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/tests/naming.rs#L290-L303):**
     ```rust
     for path in [&new, &old] {
         fs::create_dir_all(path.parent().unwrap()).unwrap();
         fs::write(path, "[sync]\nauto_pr = false\n").unwrap();
     }
     let same = world.run(&["sync", "status"]);
     assert_eq!(same.status.code(), Some(0), "{}", text(&same));
     ```
     `auto_pr = false` is the built-in default and `sync status` does not read `auto_pr`, so `same` passes even if identical config files are ignored. Moreover, neither [tests/naming.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/tests/naming.rs) nor [src/manifest/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/manifest/mod.rs) ever tests `~/.config/ude/config.toml` alone with a non-default setting.
  2. **Legacy `recorded_project_type` never exercised:** [tests/naming.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/tests/naming.rs#L152) initializes `--type rust` (the same fallback when `recorded_project_type` returns `None`), and [src/template/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/template/mod.rs#L465-L478) only tests `.eidetic/state.json`.
  3. **Agent-rule legacy override path untested:** [tests/naming.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/tests/naming.rs#L268-L282) tests only `mise.toml` (`check_for_override`), not `.agents/AGENTS.md` (`checked_agent_override` / `AgentWriteGuard::still_applies`), and [src/sync/staging.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/staging.rs#L323) tests only `.eidetic/overrides/.agents/AGENTS.md`.
  4. **Property test masks missing dirs and skips cleanup/error paths in [tests/naming_properties.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/tests/naming_properties.rs#L14-L19):**
     ```rust
     fn put(path: &Path, content: Option<&Vec<u8>>) {
         fs::create_dir_all(path.parent().unwrap()).unwrap();
         if let Some(bytes) = content {
             fs::write(path, bytes).unwrap();
         }
     }
     ```
     `put` unconditionally creates both `.eidetic/` and `.ude/` even when `content` is `None`; the property never asserts `!legacy.parent().unwrap().exists()` when `old.is_some() && !sibling`; and neither `tests/naming_properties.rs` nor `src/names.rs` (zero unit tests) tests dangling symlinks, directories at file paths, or the unreadable-file error branches in [src/names.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/names.rs#L58-L69).
  5. **Untested §3.3 items & weak guard regex:** `DATA_TEMPLATES[1]`, `SHARE_TEMPLATES[1]`, `sync push`/`sync resolve`/remote commands under conflicting state, and `gitignore.repo` ignoring `*.ude-*.bak`/`.ude/.tmp*` have zero tests. Also, `old_name()` in [tests/naming.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/tests/naming.rs#L12-L14) (`(?i)(^|[^a-z])ude([^a-z]|$)`) misses camelCase/compound tokens such as `UdeManifest` or `udetest`.

---

### 7. [low] Section 3.3 omissions, doc/code contradictions, and hardcoded diagnostics
- **Omissions in [docs/SPECIFICATION.md §3.3](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/docs/SPECIFICATION.md#L434-L462):**
  1. **`ude-sync-*` -> `eidetic-sync-*` PR branch prefix** ([src/sync/mod.rs:3028](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/mod.rs#L3028)): Central template repos with branch protection, CI triggers, or cleanup matching `ude-sync-*` will silently miss PR branches pushed by `eidetic`.
  2. **`.ude/cache/local-push` -> `.eidetic/cache/local-push`** ([src/sync/mod.rs:684](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/mod.rs#L684)): Omitted from §3.3 (unlike `~/.cache/ude`).
  3. **`.ude/.tmp*` -> `.eidetic/.tmp*`** ([templates/projects/generic/gitignore.repo:41,44](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/templates/projects/generic/gitignore.repo#L41-L44)): Covered in `gitignore.repo`, omitted from §3.3.
  4. **Pre-rename `scripts/check-in-container.sh`:** Existing projects' checked-in copy only reads `UDE_CONTAINER_IMAGE` and silently ignores `EIDETIC_CONTAINER_IMAGE` (falling back to `rust:1.98-bookworm`) until `eidetic sync pull` updates it; §3.3 only notes that `.gitignore` needs `eidetic sync pull`.
- **Contradictions & hardcoded diagnostics:**
  1. [docs/SPECIFICATION.md:453](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/docs/SPECIFICATION.md#L453) says `"exists under both names with different values"`, whereas [src/names.rs:52](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/names.rs#L52) checks raw byte equality (`new == old`), so semantically identical TOML/JSON with different whitespace or comments is refused.
  2. [src/names.rs:5-6](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/names.rs#L5-L6) claims `"This module and the sanitizer's entropy marker are the only code that knows the old names"`, omitting [templates/projects/generic/container/check-in-container.sh](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/templates/projects/generic/container/check-in-container.sh#L7-L13) and [templates/projects/generic/gitignore.repo](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/templates/projects/generic/gitignore.repo#L34-L44).
  3. [src/main.rs:1342](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/main.rs#L1342) hardcodes `"could not read .eidetic/state.json: {e}"` and [src/sync/mod.rs:4794,4802](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/mod.rs#L4791-L4805) hardcode `path: PathBuf::from(STATE_FILE_REL)` even when `.ude/state.json` is the file that failed.
  4. Non-user-visible old name left in test fixture: [src/sanitizer/entropy.rs:898](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sanitizer/entropy.rs#L898) (`"/var/home/user/Github/universal-dev-env/src/sanitizer/mod.rs"`). No user-visible `ude` was found outside the intentional compatibility paths/docs.

---

## Judgment on Question 6: `.ude/cache/local-push` -> `.eidetic/cache/local-push`

- **Location:** [src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/mod.rs#L657-L685) (`with_local_template_push` / `local_push_lock_directory`), called from [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/main.rs#L1227) when `remote_url.is_none()`. Note this lock lives inside the **local template root** (`<templates>/.eidetic/cache/local-push/push.lock`), not inside an arbitrary project's `.eidetic/`.
- **Severity: `medium` (real mixed-version concurrency hazard + §3.3 omission; not a git-tracking or publication-leak bug):**
  1. **Two versions running at once — YES, real problem:** Old `ude sync push` locks `<templates>/.ude/cache/local-push/push.lock`; `eidetic sync push` locks `<templates>/.eidetic/cache/local-push/push.lock`. Because `find_templates_dir()` explicitly falls back to `ude/templates` ([src/main.rs:2116-2125](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/main.rs#L2116-L2125)), an un-migrated `ude` invocation and an `eidetic` invocation pushing to the same local templates tree take **different lock files** and run without mutual exclusion. Unlike remote pushes (which fail on non-fast-forward), local template pushes have no CAS, so concurrent pushes can overwrite each other's template updates or race on `StagedTransaction` commits.
  2. **Leftover tracked or unignored files — NO in normal git usage, minor leftover clutter:** `ensure_local_push_lock_ignored` ([src/sync/mod.rs:793-818](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/mod.rs#L793-L818)) creates `<templates>/.eidetic/cache/local-push/.gitignore` containing `*\n`, which self-ignores `push.lock` and itself (and old `ude` wrote the same inside `.ude/cache/local-push/.gitignore`; this repo's [.gitignore](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/.gitignore#L9-L11) also lists both `.eidetic/cache/` and `.ude/cache/`). However, `<templates>/.ude/cache/local-push/` remains on disk indefinitely, and unlike `~/.cache/ude`, §3.3 fails to tell users it exists or can be deleted.
  3. **Wrongly published files — NO:** `SyncEngine` only accesses `MANAGED_FILES` via `map_to_upstream` (`projects/generic/...`, `projects/agents/...`), remote pushes stage only explicit `staged_files`, and `with_local_template_push` only runs for local pushes (`remote_url.is_none()`). Neither `.ude/cache/local-push` nor `.eidetic/cache/local-push` is published.

---

## SUSPECTED / Speculative Items

1. **[low, speculative] Cross-filesystem `EXDEV` in `names::adopt` ([src/names.rs:90](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/names.rs#L90)):** If `.ude` and `.eidetic` sit on different mounts/subvolumes (e.g., container bind-mount), `fs::rename` fails with `EXDEV` after `transaction.commit()` has already mutated managed files, because `adopt` assumes same-filesystem rename and `stage_to_dir` does not pre-check it.
2. **[low, edge case] Explicitly empty `EIDETIC_CONTAINER_IMAGE=""` with non-empty `UDE_CONTAINER_IMAGE` ([templates/projects/generic/container/check-in-container.sh:8-13](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/templates/projects/generic/container/check-in-container.sh#L8-L13)):** Because the script checks `[ -n "${EIDETIC_CONTAINER_IMAGE:-}" ]` and uses `:-`, setting `EIDETIC_CONTAINER_IMAGE=""` alongside `UDE_CONTAINER_IMAGE="custom:1"` silently uses `UDE_CONTAINER_IMAGE` rather than erroring or using the default.
3. **[unverified runtime] Test execution:** `cargo test --locked --offline --test naming --test naming_properties` was cancelled mid-compile to keep the review bounded; runtime test outcomes in this snapshot were not observed (note also the snapshot has no `.git` directory, so `git ls-files -z` in `tests/naming.rs:67` would fail in this non-git snapshot).

---

## Files Read & Commands Run

### Files Read
- [REVIEW-handwritten.diff](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/REVIEW-handwritten.diff) (lines 1–2136)
- [REVIEW-full.diff](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/REVIEW-full.diff) (lines 2020–2320, 4820–4890)
- [docs/SPECIFICATION.md](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/docs/SPECIFICATION.md) (lines 1–475)
- [docs/ARCHITECTURE.md](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/docs/ARCHITECTURE.md) (lines 1–172)
- [docs/PORTABLE_PROJECT_BASELINE.md](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/docs/PORTABLE_PROJECT_BASELINE.md) (lines 1–96)
- [docs/GLOBAL_MACHINE_BASELINE.md](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/docs/GLOBAL_MACHINE_BASELINE.md) (lines 1–105)
- [README.md](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/README.md) (lines 1–210)
- [src/names.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/names.rs) (lines 1–103)
- [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/main.rs) (lines 1–200, 200–450, 500–650, 750–1380, 1450–2200)
- [src/cli/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/cli/mod.rs) (lines 1–262)
- [src/init.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/init.rs) (lines 1–130, 340–800)
- [src/manifest/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/manifest/mod.rs) (lines 1–350, 530–605)
- [src/audit/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/audit/mod.rs) (lines 1–740, 1300–1345)
- [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/state.rs) (lines 1–300, 869–960)
- [src/sync/staging.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/staging.rs) (lines 1–350)
- [src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sync/mod.rs) (lines 220–350, 500–850, 1364–1510, 1580–1965, 2030–2850, 3000–3045, 4770–5150, 10520–10670)
- [src/template/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/template/mod.rs) (lines 1–260, 460–485, 1200–1280)
- [src/sanitizer/entropy.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sanitizer/entropy.rs) (lines 1–140, 1300–1355)
- [src/sanitizer/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/src/sanitizer/mod.rs) (lines 300–400)
- [tests/naming.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/tests/naming.rs) (lines 1–367)
- [tests/naming_properties.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/tests/naming_properties.rs) (lines 1–62)
- [tests/e2e_lifecycle.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/tests/e2e_lifecycle.rs) (lines 5295–5360)
- [templates/projects/generic/gitignore.repo](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/templates/projects/generic/gitignore.repo) (lines 1–44)
- [templates/projects/generic/container/check-in-container.sh](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/templates/projects/generic/container/check-in-container.sh) (lines 1–30)
- [templates/projects/agents/scratch/check-publish-boundary.sh](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/templates/projects/agents/scratch/check-publish-boundary.sh) (lines 1–53)
- [template/.gitignore](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/template/.gitignore) (lines 1–27)
- [.gitignore](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/.gitignore) (lines 1–37)
- [.github/workflows/property-tests.yml](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/.github/workflows/property-tests.yml) (lines 1–105)
- [copier.yaml](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/copier.yaml) (lines 1–45)
- [scripts/check-personal-artifacts.sh](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/scripts/check-personal-artifacts.sh) (lines 1–44)
- [mise.toml](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snapshot/mise.toml) (lines 1–16)

### Commands Run
- `wc -l REVIEW-handwritten.diff REVIEW-full.diff src/names.rs tests/naming.rs tests/naming_properties.rs; find src tests templates docs -maxdepth 4 -type f | sort`
- `rg -n '\.eidetic|eidetic\.toml|eidetic/|EIDETIC_|local-push|overrides|state\.json|config\.toml|allow-entropy|templates|cache|UDE|ude' src/ templates/ .github/`
- `rg -n 'check-publish-boundary|sync-personal-env|new-worktree|gitleaks|commit-msg|pre-commit|pre-push|mise\.toml|settings\.json|hooks\.json|mempalace' templates/ src/`
- `rg -n --glob '!src/**/tests/**' '\.eidetic|eidetic\.toml|eidetic/|EIDETIC_|local-push|overrides|state\.json|config\.toml|allow-entropy|cache|UDE|ude|names::' src/ templates/`
- `rg -n '(\.eidetic|eidetic\.toml|eidetic/|EIDETIC_|local-push|overrides|state\.json|config\.toml|allow-entropy|names::|\bude\b|\bUDE\b|UDE_|\.ude)' src/main.rs src/init.rs src/audit/ src/manifest/ src/sanitizer/ src/sync/state.rs src/sync/staging.rs src/template/ src/cli/ src/semantic/ templates/`
- `rg -n '(\.eidetic|eidetic\.toml|eidetic/|EIDETIC_|local-push|overrides|state\.json|config\.toml|allow-entropy|names::|\bude\b|\bUDE\b|UDE_|\.ude)' src/sync/mod.rs | awk -F: '$1 < 5500'`
- `rg -n '(\.eidetic|eidetic\.toml|eidetic/|EIDETIC_|local-push|overrides|state\.json|config\.toml|allow-entropy|names::|\bude\b|\bUDE\b|UDE_|\.ude|cache|BaseDirs|ProjectDirs|data_dir|cache_dir|config_dir)' src/main.rs src/sanitizer/mod.rs src/sync/staging.rs src/audit/mod.rs src/init.rs src/profiles/ src/records/ src/scan/`
- `rg -n 'check-publish-boundary|is_local_only|local_override|local-push|cache_dir|STATE_FILE|OVERRIDE_DIRS' src/ templates/`
- `rg -n '^(diff --git|rename from|rename to)' REVIEW-full.diff`
- `rg -n 'struct StagedPush|fn scan_project|fn scan_agent_rule|fn ensure_remote_repo|fn open_sync_templates|fn find_templates_dir' src/sync/mod.rs src/main.rs`
- `rg -n 'EIDETIC_|UDE_|eidetic-sync|ude-sync|eidetic\.toml|ude\.toml|\.eidetic|\.ude|eidetic/|ude/' docs/ templates/ src/ .github/ .config/ deny.toml Cargo.toml README.md | head -n 120`
- `rg -ni '(^|[^a-z])ude([^a-z]|$)' --hidden --glob '!.git' --glob '!REVIEW-*.diff' --glob '!target' .`
- `ls -la; ls -la .github/workflows/ scripts/ 2>/dev/null || true`
- `find template scripts .config -type f | sort`
- `rg -n 'with_local_template_push|local_push_lock|local-push' src/ tests/ templates/ docs/`
- `rg -n 'walkdir|WalkDir|read_dir|STATE_FILE|PROJECT_CONFIG|GLOBAL_CONFIG|OVERRIDE_DIRS|DATA_TEMPLATES|SHARE_TEMPLATES' src/`
- Two inline `python3` scripts scanning `REVIEW-full.diff` for all removed `ude`/`UDE` tokens (all files, and non-test files)
- `rg -ni 'universal-dev-env|universal development environment|eidetic-sync-' src/ docs/ templates/ README.md Cargo.toml`
- `rg -n '(Ude|[a-z]Ude|ude[A-Z])' --glob '!REVIEW-*.diff' --glob '!docs/REMEDIATION_PLAN.md' src/ tests/ templates/ docs/ README.md`
- `rg -n 'recorded_project_type|LEGACY_GLOBAL_CONFIG|LEGACY_PROJECT_CONFIG|DATA_TEMPLATES|SHARE_TEMPLATES' src/ tests/`
- `rg -n 'load_effective_config|load_layer|global_config_path|project_config_path|load_from_dir|stage_to_dir|save_to_dir|names::resolve|names::adopt|find_templates_dir|eidetic_cache_dir|require_state_file|create_backup' src/ | grep -v 'mod tests'`
- `rg -ni 'eidetic|ude|override|state\.json|config\.toml|cache|bak|container' templates/`
- `rg -ni 'ude|universal-dev-env|\.eidetic\.toml|\.eidetic/state' docs/BACKLOG.md docs/ENVIRONMENT_HISTORY.md docs/EIDETIC_ORIGINAL.md SPECIFICATION.md DECISIONS.md`
- `rg -n 'eidetic|STATE_FILE|\.bak|toml|override|names::' src/sync/mod.rs | awk -F: '$1 < 5150'`
- `git status --short` (confirmed snapshot is not a `.git` repository)
- `CARGO_TARGET_DIR=/tmp/eidetic-review-target cargo test --locked --offline --test naming --test naming_properties && rm -rf /tmp/eidetic-review-target` (cancelled during crate compile; cleaned up with `rm -rf /tmp/eidetic-review-target`)
