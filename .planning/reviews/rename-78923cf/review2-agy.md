**No blocking defect found.** Every finding below is **medium** or **low** severity.

---

## CONFIRMED

### 1. Defects introduced by the Round 2 fixes

#### 1.1. `.eidetic/.gitignore` is created with mode `0600` while `.eidetic/state.json` is `0644` — **medium**
- [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs#L142-L154):
  ```rust
  fn ignore_state_in(eidetic_dir: &Path) -> Result<(), String> {
      ...
      let mut temp = tempfile::NamedTempFile::new_in(eidetic_dir).map_err(failed)?;
      temp.write_all(b"/.gitignore\n/state.json\n/.tmp*\n")
          .map_err(failed)?;
      match temp.persist_noclobber(&path) {
  ```
- Compare [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs#L280-L291), which explicitly applies `STATE_FILE_MODE` (`0o644`) to `state.json`. `NamedTempFile::new_in` leaves `.eidetic/.gitignore` at `0600` (reproduced with `stat`: `600 .eidetic/.gitignore` vs `644 .eidetic/state.json`).
- **Failure scenario (also answers #4):** In a project whose root `.gitignore` only ignores `.ude/state.json`, another UID running `git` against the checkout (e.g., a bind-mounted container user or shared host workspace) cannot read the `0600` `.eidetic/.gitignore` but can read the `0644` `.eidetic/state.json`. Reproduced with `git ls-files --others --exclude-standard -- .eidetic` against an unreadable `.eidetic/.gitignore`: Git prints `warning: unable to access '.eidetic/.gitignore': Permission denied` and lists `.eidetic/state.json` as untracked/unignored, so `git add -A` stages the state file and its stored file contents.

#### 1.2. `eidetic doctor` hides the `*.eidetic-*.bak` warning until `.eidetic/state.json` is ignored — **medium**
- [src/audit/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/audit/mod.rs#L702-L725):
  ```rust
  if ignored_names == [false, true] {
      return CheckStatus::Warning(format!(
          ".gitignore ignores {legacy}, the old name of the per-machine sync state, but not {SYNC_STATE_PATH} (run 'eidetic sync pull' to update .gitignore, or add the new name)"
      ));
  }
  ...
  match (
      ignored(crate::names::BACKUP_EXAMPLE),
      ignored(crate::names::LEGACY_BACKUP_EXAMPLE),
  ) { ... }
  ```
- **Failure scenario:** In an existing `ude` checkout before its first save (no `.eidetic/.gitignore` yet) or a fresh clone before `eidetic init`, `.gitignore` ignores `.ude/state.json` and `*.ude-*.bak` only. Running `eidetic doctor` returns early at line 703 with only `.gitignore ignores .ude/state.json ... but not .eidetic/state.json (run 'eidetic sync pull' to update .gitignore, or add the new name)` and never runs the backup check (reproduced live). An operator following "or add the new name" adds `.eidetic/state.json` to `.gitignore` and still has no `*.eidetic-*.bak` rule unless they re-run `doctor`.

#### 1.3. `ignore_state_in` runs during `stage_to_dir` before `StagedState::commit`, leaking `.eidetic/.gitignore` on aborted operations — **low**
- [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs#L275):
  ```rust
  ignore_state_in(&eidetic_dir)?;
  ```
- Compare [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs#L93-L95) (`dropping it without a commit deletes the temp file and leaves the existing state.json untouched`).
- **Failure scenario:** Reproduced live with `eidetic sync resolve mise.toml` on an existing `ude` project where `mise.toml.conflict` is a directory: `resolve_conflict` ([src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/mod.rs#L1647-L1648)) calls `state.stage_to_dir(local_root)?` before `remove_conflict_sidecar(local_root, rel)?` fails. `.ude/state.json` is not moved and `.eidetic/state.json` is not created, yet `.eidetic/.gitignore` remains on disk and flips `eidetic doctor`'s `git check-ignore --no-index -- .eidetic/state.json` from unignored to ignored. The same happens whenever `pull_updates`, `take_template`, or `StagedPush::apply` fails during `transaction.commit()`.

#### 1.4. `read_or_moved` drops which path was actually read, so errors after a concurrent move name the deleted `.ude/state.json` — **low**
- [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs#L131-L138):
  ```rust
  fn read_or_moved(selected: &Path, current: &Path) -> std::io::Result<String> {
      match fs::read_to_string(selected) {
          Err(e) if e.kind() == std::io::ErrorKind::NotFound && selected != current => {
              fs::read_to_string(current)
          }
          read => read,
      }
  }
  ```
- [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs#L180-L206) always formats `state_path.display()` on read failure, corrupt JSON, version `0`, or version `> 3`.
- **Failure scenario:** Command A selects `./.ude/state.json`; command B moves it to `./.eidetic/state.json` (which is unreadable, corrupt, or a newer schema version). `read_or_moved` reads `./.eidetic/state.json` and fails, but `load_from_dir` reports `State file ./.ude/state.json is corrupt` (pointing at a path that no longer exists). In `typesafe_push_approval` ([src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/main.rs#L1354-L1356)), `names::in_use` then names `.eidetic/state.json` in the outer prefix while `{e}` names `./.ude/state.json` on the same line.

#### 1.5. `names::in_use` tells the user to edit `.eidetic.toml` when identical `.eidetic.toml` and `.ude.toml` both exist, creating a conflict that stops every command — **low**
- [src/names.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/names.rs#L49-L55):
  ```rust
  pub fn in_use<'a>(root: &Path, current: &'a str, legacy: &'a str) -> &'a str {
      if !present(&root.join(current)) && present(&root.join(legacy)) {
          legacy
      } else {
          current
      }
  }
  ```
- [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/main.rs#L918-L932): `sync push` prints `Pass --remote or set sync.central_repo in {config}.`
- **Failure scenario:** Section 3.3 explicitly accepts identical `.eidetic.toml` and `.ude.toml`. Reproduced live: when both contain `[sync]\nauto_pr = true\n`, `eidetic sync push` loads config and tells the user `set sync.central_repo in .eidetic.toml`. Following that instruction makes `.eidetic.toml` differ from `.ude.toml`, so every subsequent command exits 2 with `both exist and differ`.

#### 1.6. `doctor`'s backup check tests only a root-level filename (`x.eidetic-0.bak`), missing anchored patterns that leave nested backups unignored — **low**
- [src/names.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/names.rs#L29-L30):
  ```rust
  pub const BACKUP_EXAMPLE: &str = "x.eidetic-0.bak";
  pub const LEGACY_BACKUP_EXAMPLE: &str = "x.ude-0.bak";
  ```
- [src/audit/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/audit/mod.rs#L715-L718) runs `git check-ignore` on `x.eidetic-0.bak` alone.
- **Failure scenario:** Reproduced live: a project whose `.gitignore` contains `*.ude-*.bak` and `/*.eidetic-*.bak` (anchored to root) passes `eidetic doctor` (`Pass`), while backups of nested managed files such as `scripts/hooks/pre-commit.eidetic-20261228T000000Z.bak` or `.agents/AGENTS.md.eidetic-20261228T000000Z.bak` remain unignored by Git.

#### 1.7. `require_state_file` masks symlinked `.ude`/`.eidetic` directories as missing state for direct `SyncEngine` callers — **low**
- [src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/mod.rs#L4895-L4906):
  ```rust
  fn require_state_file(local_root: &Path) -> Result<(), String> {
      if ![STATE_FILE_REL, names::LEGACY_STATE_FILE]
          .iter()
          .any(|rel| names::present(&local_root.join(rel)))
      {
          return Err(format!(
              "No {STATE_FILE_REL} in {}; run eidetic init first",
              local_root.display()
          ));
      }
      Ok(())
  }
  ```
- **Failure scenario:** Both `pub fn SyncEngine::set_project_override` ([src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/mod.rs#L1671)) and `pub fn SyncEngine::take_template` ([src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/mod.rs#L1716)) call `require_state_file` before `ProjectState::load_from_dir`. If `.ude` (or `.eidetic`) is a symlink to a nonexistent target or to a directory without `state.json`, `symlink_metadata(local_root.join(".ude/state.json"))` returns `ErrorKind::NotFound`, `names::present` returns `false`, and `require_state_file` returns `No .eidetic/state.json` instead of refusing the symlink. (Through the CLI binary, the early check at [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/main.rs#L539) catches the symlink first.)

---

### 2. First-round items not really fixed, or whose test would pass without the fix

#### 2.1. Round 1 item 3 test: the `resolve --take-template` case passes without the Round 2 fix — **medium**
- [tests/naming.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/tests/naming.rs#L334-L361):
  ```rust
  for action in [
      &["push"][..],
      &["push", "--remote", "file:///nonexistent"],
      &["status", "--remote", "file:///nonexistent"],
      &["pull", "--remote", "file:///nonexistent"],
      &["resolve", "mise.toml", "--take-template"],
  ] {
  ```
- **Failure scenario:** Unlike `push`, `status`, and `pull`, the `resolve` case passes no `--remote`. Without `--remote`, `open_sync_templates` returns the local `templates/` directory without creating `cache/` or `templates/.eidetic/`, and `take_template` then calls `ProjectState::load_from_dir` which returns `"both exist and differ"` with exit code 2. Removing the Round 2 early check at [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/main.rs#L539-L542) still leaves the `resolve --take-template` subcase green. Passing `--remote file:///nonexistent` to `resolve` is required to exercise the fix.

#### 2.2. Round 1 item 9 still unfixed for an old template directory (`ude/templates`), and the new unit test asserts against the constants themselves — **medium**
- Round 1 item 9 asked for a test that uses *"an old template directory"*.
- [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/main.rs#L2858-L2876):
  ```rust
  assert_eq!(
      installed,
      [
          "/p/bin/../share/eidetic/templates",
          "/d/eidetic/templates",
          &format!("/p/bin/{}", names::SHARE_TEMPLATES[1]),
          &format!("/d/{}", names::DATA_TEMPLATES[1]),
      ]
  );
  ```
- **Failure scenario:** No test anywhere creates or reads a `ude/templates` directory (neither via `first_eidetic_templates` nor via the binary). Moreover, because the expected values reuse `names::SHARE_TEMPLATES[1]` and `names::DATA_TEMPLATES[1]`, breaking those constants (e.g., typo or duplicating the `eidetic` strings) still passes this test.

#### 2.3. Round 1 item 2 still unfixed in `recorded_project_type` and `stage_to_dir` — **medium**
- [src/template/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/template/mod.rs#L200-L205):
  ```rust
  pub fn recorded_project_type(project_dir: &Path) -> Option<String> {
      let state_path = crate::sync::ProjectState::path_in_use(project_dir).ok()?;
      let state = std::fs::read_to_string(state_path).ok()?;
      ...
  ```
- [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs#L267-L291):
  ```rust
  let existing = names::resolve(&target, &legacy)?;
  ...
  let mode = match fs::symlink_metadata(&existing) {
      Ok(meta) => meta.permissions().mode() & 0o7777,
      Err(e) if e.kind() == std::io::ErrorKind::NotFound => STATE_FILE_MODE,
  ```
- **Failure scenario (also answers #4):**
  1. In a `node` project (without root `package.json`, or a `polyglot` project with `Cargo.toml`) still using `.ude/state.json`, command A runs `eidetic sync pull` or `eidetic sync resolve mise.toml --take-template` and chooses `.ude/state.json` in `recorded_project_type` just before command B moves `.ude/state.json` to `.eidetic/state.json`. `fs::read_to_string` gets `NotFound`, `recorded_project_type` returns `None`, `resolve_project_type` falls back to `"rust"`, and command A renders and writes the `rust` `mise.toml` over the `node` file.
  2. In `stage_to_dir`, if a `0600` `.ude/state.json` is moved to `.eidetic/state.json` between `names::resolve` and `fs::symlink_metadata(&existing)`, `symlink_metadata` returns `NotFound` and silently falls back to `STATE_FILE_MODE` (`0644`), widening a restricted state file (containing managed file contents) to world-readable.

#### 2.4. Round 1 item 6 still unfixed in `state_pull_failure` / `state_push_failure`, and `typesafe_push_approval`'s fix has no test — **low**
- [src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/mod.rs#L4792-L4804):
  ```rust
  fn state_pull_failure(reason: String) -> PullResult {
      PullResult::IoFailed {
          path: PathBuf::from(STATE_FILE_REL),
          reason,
      }
  }
  fn state_push_failure(reason: String) -> PushResult {
      PushResult::IoFailed {
          path: PathBuf::from(STATE_FILE_REL),
          reason,
      }
  }
  ```
- **Failure scenario:** When a project uses `.ude/state.json` and `ProjectState::load_from_dir` fails in `pull_updates` ([src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/mod.rs#L2235)) or `StagedPush::stage_ledger_variants` ([src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/mod.rs#L305), [L2762](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/mod.rs#L2762)), the CLI prints `Pull failed due to I/O error on .eidetic/state.json: Failed to read state file ./.ude/state.json: ...`. Additionally, `messages_name_the_configuration_file_in_use` ([tests/naming.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/tests/naming.rs#L387-L397)) tests only `.ude.toml`, leaving [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/main.rs#L1354-L1356) (`typesafe_push_approval` naming `.ude/state.json`) completely untested.

#### 2.5. Round 1 item 7 (`require_state_file` on an unreadable `.ude` directory) has no regression test — **low**
- [src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/mod.rs#L4895-L4906) is fixed (reproduced live: `chmod 000 .ude` now reports `Failed to read state file ./.ude/state.json: Permission denied (os error 13)`), but `REVIEW-round2.diff` adds no test for it in either `src/sync/mod.rs` or `tests/naming.rs`.

---

### 3. Contradictions between documentation, code, and tests

#### 3.1. `docs/SPECIFICATION.md` §3.3 vs `src/audit/mod.rs` on when `eidetic doctor` warns about `*.eidetic-*.bak` — **medium**
- [docs/SPECIFICATION.md](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/docs/SPECIFICATION.md#L467-L470):
  > Backups lie beside the files they copy and need `*.eidetic-*.bak` in the project's `.gitignore`. `eidetic sync pull` adds it when the template store is up to date and the file has no local edits; otherwise add it by hand. Moving the state prints a reminder, and `eidetic doctor` warns until the pattern is there.
- [src/audit/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/audit/mod.rs#L702-L725): `eidetic doctor` does **not** warn until `*.eidetic-*.bak` is there in two cases:
  1. Before the first save creates `.eidetic/.gitignore`, `ignored_names == [false, true]` returns early and warns only about `.eidetic/state.json`.
  2. When a project's pre-rename `.gitignore` did not contain `*.ude-*.bak` (e.g., an existing repo whose own `.gitignore` was kept by `ude init`), `(Ok(false), Ok(false))` returns `CheckStatus::Pass`.

#### 3.2. `docs/SPECIFICATION.md` §3.3 "Both names at once" vs `check-in-container.sh` when `UDE_CONTAINER_IMAGE` is set to empty — **low**
- [docs/SPECIFICATION.md](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/docs/SPECIFICATION.md#L450): `Read when the new variable is not set or is empty.`
- [docs/SPECIFICATION.md](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/docs/SPECIFICATION.md#L456-L458): `When a configuration file, the state file or the variable exists under both names with different content, the command stops, names both and changes nothing.`
- [templates/projects/generic/container/check-in-container.sh](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/templates/projects/generic/container/check-in-container.sh#L8-L13):
  ```bash
  if [ -n "${EIDETIC_CONTAINER_IMAGE:-}" ] && [ -n "${UDE_CONTAINER_IMAGE:-}" ] &&
      [ "$EIDETIC_CONTAINER_IMAGE" != "$UDE_CONTAINER_IMAGE" ]; then
  ```
- Setting `EIDETIC_CONTAINER_IMAGE="new-image"` and `UDE_CONTAINER_IMAGE=""` (or `EIDETIC_CONTAINER_IMAGE=""` and `UDE_CONTAINER_IMAGE="old-image"`) means both variables exist with different values, yet the script treats empty as unset on **both** variables rather than stopping.

#### 3.3. `src/audit/mod.rs` backup unit test writes `*.ude-0.bak` instead of `*.ude-*.bak` — **low**
- [src/audit/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/audit/mod.rs#L1346-L1358):
  ```rust
  let old_backups = crate::names::LEGACY_BACKUP_EXAMPLE.replace("x.", "*.");
  ```
- Because `LEGACY_BACKUP_EXAMPLE` is `"x.ude-0.bak"` ([src/names.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/names.rs#L30)), `old_backups` evaluates to `"*.ude-0.bak"`, not `"*.ude-*.bak"`. It matches only the synthetic `-0.bak` probe rather than the real `.gitignore` pattern from [templates/projects/generic/gitignore.repo](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/templates/projects/generic/gitignore.repo#L35).

#### 3.4. `StagedState` / `stage_to_dir` doc comments vs `ignore_state_in` side effect — **low**
- [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs#L93-L95) and [L260-L261](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs#L260-L261) describe `stage_to_dir` as staging only a temp file deleted on drop, while [L275](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs#L275) persists `.eidetic/.gitignore` immediately (see 1.3).

---

### 4. Remaining ways an existing project using old names loses data or publishes a private file

1. **Private state file staged by Git under another UID (see 1.1, medium):** `.eidetic/.gitignore` is `0600` while `.eidetic/state.json` is `0644`. Any second UID running `git add -A` in a pre-rename repo whose root `.gitignore` covers only `.ude/state.json` cannot read `.eidetic/.gitignore` and stages `.eidetic/state.json` (which contains managed file contents).
2. **Wrong archetype rendered and written over a local file during a concurrent move (see 2.3, medium):** `recorded_project_type` ([src/template/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/template/mod.rs#L200-L205)) lacks `read_or_moved`; a concurrent `.ude/state.json` → `.eidetic/state.json` move drops the recorded project type to `None` (defaulting to `rust`), causing `sync pull` or `sync resolve --take-template` to render and write the wrong template over local files.
3. **Silent permission widening of a `0600` state file during a concurrent move (see 2.3, low):** `stage_to_dir` ([src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs#L284-L291)) checks `symlink_metadata(&existing)` on `.ude/state.json` without falling back to `.eidetic/state.json` on `NotFound`, silently resetting mode `0600` to `0644`.
4. **Backup-rule reminder is omitted on fresh clones and on any backup created after the state was already moved (low):** [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs#L112-L117) prints `add *.eidetic-*.bak to .gitignore if it is missing` only inside `if names::adopt(&self.target, &legacy)?`. On a fresh clone of a pre-rename repo (no `.ude/state.json`), `eidetic init` can write an unignored `<file>.eidetic-<stamp>.bak` with no reminder; similarly, if an earlier command already moved the state (e.g., `sync pull` on a locally edited `.gitignore`), a later `sync resolve <file> --take-template` writes an unignored backup with no reminder. Combined with 1.2 (early return in `doctor` before first save) and 1.6 (anchored `/*.eidetic-*.bak` passing `doctor`), the warning/reminder safeguards for unignored backups have concrete gaps.

---

## SUSPECTED

- **`persist_noclobber` in `ignore_state_in` on filesystems without hard-link support — low:** [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs#L151) uses `tempfile::NamedTempFile::persist_noclobber`, which relies on `link(2)` on Unix (unlike `StagedState::commit`'s `persist`, which uses `rename(2)`). On filesystems that disallow hard links (e.g., FAT/VFAT, some FUSE/9p/SMB mounts), `ignore_state_in` may fail every state save with `EPERM`/`EOPNOTSUPP` even when `rename(2)` works. Not reproduced on this host's tmpfs/ext4.

---

## Files Read and Commands Run

### Files read
- [REVIEW-round1-findings.md](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/REVIEW-round1-findings.md)
- [REVIEW-round2.diff](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/REVIEW-round2.diff)
- [REVIEW-round1-handwritten.diff](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/REVIEW-round1-handwritten.diff)
- [docs/SPECIFICATION.md](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/docs/SPECIFICATION.md)
- [src/names.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/names.rs)
- [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/state.rs) (lines 75–310, 900–1081)
- [src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/mod.rs) (lines 245–345, 650–825, 1380–1450, 1600–1780, 2225–2360, 2400–2600, 2700–2780, 4770–5140)
- [src/sync/staging.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/sync/staging.rs) (lines 295–366)
- [src/audit/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/audit/mod.rs) (lines 230–310, 650–760, 1290–1390)
- [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/main.rs) (lines 65–650, 800–1060, 1090–1255, 1310–1410, 1830–2180)
- [src/manifest/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/manifest/mod.rs) (lines 210–355)
- [src/template/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/template/mod.rs) (lines 170–250, 455–495)
- [src/init.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/init.rs) (lines 370–500, 655–785)
- [src/cli/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/src/cli/mod.rs) (lines 175–262)
- [tests/naming.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/tests/naming.rs)
- [tests/naming_properties.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/tests/naming_properties.rs)
- [tests/e2e_lifecycle.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/tests/e2e_lifecycle.rs) (lines 11350–11630, 13670–13720)
- [templates/projects/generic/gitignore.repo](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/templates/projects/generic/gitignore.repo)
- [templates/projects/generic/container/check-in-container.sh](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/templates/projects/generic/container/check-in-container.sh)
- [template/.gitignore](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/template/.gitignore)
- [.gitignore](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap2/.gitignore)

### Commands run
- `ls -la && wc -l REVIEW-*.diff REVIEW-*.md docs/SPECIFICATION.md && find src tests -type f | xargs wc -l`
- `ast-grep --version; rg -n -i '\bude\b|\.ude|ude-' src/ templates/ template/ docs/ README.md SPECIFICATION.md`
- `ast-grep outline --view expanded` on `src/sync/state.rs`, `src/audit/mod.rs`, `src/template/mod.rs`, `src/init.rs`, `src/main.rs`
- `rg -n` searches across `src/`, `tests/`, `templates/`, `template/`, `scripts/` for state/config/override/names/symlink/gitignore references
- `CARGO_TARGET_DIR=.../cargo-target cargo test --offline --test naming --test naming_properties` (11/12 passed in `naming`, with `old_name_appears_only_where_documented` failing only because `snap2` is not a git repo; 1/1 passed in `naming_properties`)
- `CARGO_TARGET_DIR=.../cargo-target cargo test --offline --bin eidetic --quiet` (790 passed, 0 failed, 1 ignored)
- Live reproduction scripts in a temporary directory (`/tmp/tmp.*`) using the built `eidetic` binary and `git` to verify `.eidetic/.gitignore` mode (`0600` vs `0644`), `git ls-files` on unreadable `.eidetic/.gitignore`, `eidetic doctor` before first save and with anchored `/*.eidetic-*.bak`, identical `.eidetic.toml`/`.ude.toml` with `auto_pr = true`, unreadable `.ude` with `sync resolve --project-only`, and leftover `.eidetic/.gitignore` on failed `sync resolve`
- `rm -rf .../cargo-target && ls -la .../snap2` (cleanup of isolated cargo target directory; `snap2` untouched)
