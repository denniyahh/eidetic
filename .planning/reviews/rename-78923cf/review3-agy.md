**Merge verdict:** No — there is no blocking defect that should block merging this branch.

---

### CONFIRMED

#### 1. Non-atomic creation of `.eidetic/.gitignore` leaves a permanent empty file on write failure
- **Severity:** medium
- **Location:** [state.rs:142-155](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/sync/state.rs#L142-L155)
- **Quoted text:**
  ```rust
  fn ignore_state_in(eidetic_dir: &Path) -> Result<(), String> {
      let path = eidetic_dir.join(".gitignore");
      if names::present(&path) {
          return Ok(());
      }
      // Not a temp file: that would be private to this user, and Git under another one could
      // then not read the rules.
      match fs::File::create_new(&path) {
          Ok(mut file) => file.write_all(b"/.gitignore\n/state.json\n/.tmp*\n"),
          Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
          Err(e) => Err(e),
      }
      .map_err(|e| format!("Failed to write {}: {e}", path.display()))
  }
  ```
- **Failure scenario:** Replacing round 2's `NamedTempFile` + `persist_noclobber` with `File::create_new` + `write_all` removes atomicity and leaves no cleanup on write error. On a pre-rename repo whose root `.gitignore` only covers `.ude/state.json` (and has local edits so `eidetic sync pull` does not overwrite it), if `File::create_new(&path)` allocates an empty inode and `file.write_all(...)` fails (e.g., `ENOSPC`/`EDQUOT` when data blocks are exhausted, or `SIGKILL` between the two calls), a 0-byte `.eidetic/.gitignore` remains on disk. Once space is freed and the user re-runs `eidetic init` or `eidetic sync pull`/`resolve`, line 144 (`if names::present(&path) { return Ok(()); }`) sees the 0-byte file, treats it as an existing user-written file, and never writes the ignore rules. `.eidetic/state.json` is then written unignored by Git and staged by `git add -A`.

#### 2. `test_saving_keeps_an_ignore_file_that_exists` passes without the fix under `umask 0077`
- **Severity:** medium
- **Location:** [state.rs:980-988](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/sync/state.rs#L980-L988)
- **Quoted text:**
  ```rust
          #[cfg(unix)]
          {
              use std::os::unix::fs::PermissionsExt;
              // As readable as any new file here, unlike a temp file.
              let plain = project.path().join("plain");
              fs::write(&plain, "").unwrap();
              let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode();
              assert_eq!(mode(&ignore), mode(&plain));
          }
  ```
- **Failure scenario:** Under `umask 0077` (the active umask in this review environment, verified via `umask` -> `0077`) or any umask masking `0o066`, `fs::write(&plain, "")` creates `plain` with mode `0o600` (`0o666 & !0o077`), which is identical to the `0o600` mode produced by round 2's `tempfile::NamedTempFile::new_in`. Reverting `ignore_state_in` to `NamedTempFile` makes `assert_eq!(mode(&ignore), mode(&plain))` evaluate `0o100600 == 0o100600` and pass. The test neither asserts that `mode(&plain) & 0o044 != 0` nor runs under a permissive umask (e.g., `0022`).

#### 3. `unreadable_old_state_is_not_reported_as_missing` passes without the fix when run as `root`
- **Severity:** low
- **Location:** [naming.rs:394-406](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/tests/naming.rs#L394-L406)
- **Quoted text:**
  ```rust
      // Root can read it anyway.
      let hidden = fs::read(directory.join("state.json")).is_err();
      let marked = world.run(&["sync", "resolve", "mise.toml", "--project-only"]);
      fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).unwrap();
      if hidden {
          assert_eq!(marked.status.code(), Some(2), "{}", text(&marked));
          assert!(!text(&marked).contains("init first"), "{}", text(&marked));
          assert!(
              text(&marked).contains(".ude/state.json"),
              "{}",
              text(&marked)
          );
      }
  ```
- **Failure scenario:** When the test suite runs as UID 0 — including under the repository's own container verification script [check-in-container.sh:21-26](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/templates/projects/generic/container/check-in-container.sh#L21-L26) (`rust:1.98-bookworm` without `--user`) — `fs::read(directory.join("state.json"))` succeeds, `hidden` is `false`, every assertion is skipped, and the test passes even if `require_state_file` is reverted to its broken pre-fix form.

#### 4. Two round-3 code changes are untested and pass the entire test suite if reverted
- **Severity:** low
- **Locations:**
  - [state.rs:282-286](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/sync/state.rs#L282-L286):
    ```rust
                // The state can move to its new name after `existing` was chosen.
                let metadata = match fs::symlink_metadata(&existing) {
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => fs::symlink_metadata(&target),
                    metadata => metadata,
                };
    ```
  - [template/mod.rs:200-206](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/template/mod.rs#L200-L206):
    ```rust
    pub fn recorded_project_type(project_dir: &Path) -> Option<String> {
        let state_path = crate::sync::ProjectState::path_in_use(project_dir).ok()?;
        let current = project_dir.join(crate::names::STATE_FILE);
        let state = crate::sync::state::read_or_moved(&state_path, &current).ok()?;
        let json = serde_json::from_str::<serde_json::Value>(&state).ok()?;
        json.get("project_type")?.as_str().map(str::to_string)
    }
    ```
- **Failure scenario:** Neither `stage_to_dir`'s `NotFound` fallback to `fs::symlink_metadata(&target)` nor `recorded_project_type`'s call to `read_or_moved` has any test exercising the fallback path (`test_recorded_project_type_reads_state_tolerantly` in [template/mod.rs:462-485](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/template/mod.rs#L462-L485) only writes `.eidetic/state.json`, and `old_names_are_read_when_they_are_the_only_ones` in [naming.rs:377-383](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/tests/naming.rs#L377-L383) only reads a static `.ude/state.json`). Reverting either change leaves all tests green.

---

### SUSPECTED

None.

---

### Files Read

- [REVIEW-round3.diff](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/REVIEW-round3.diff)
- [REVIEW-all-fixes.diff](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/REVIEW-all-fixes.diff)
- [docs/SPECIFICATION.md](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/docs/SPECIFICATION.md)
- [src/names.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/names.rs)
- [src/audit/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/audit/mod.rs) (lines 170-235, 660-755, 1305-1390)
- [src/sync/state.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/sync/state.rs) (lines 80-330, 885-1060)
- [src/template/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/template/mod.rs) (lines 165-225, 455-495)
- [src/sync/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/sync/mod.rs) (lines 1580-1760, 4805-4920, 5070-5140)
- [src/main.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/main.rs) (lines 215-585, 805-860, 895-950, 1120-1175, 1310-1380, 1830-2170)
- [src/init.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/init.rs) (lines 695-785)
- [src/manifest/mod.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/manifest/mod.rs) (lines 1-360)
- [src/sanitizer/entropy.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/src/sanitizer/entropy.rs) (lines 1-800)
- [templates/projects/generic/gitignore.repo](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/templates/projects/generic/gitignore.repo)
- [templates/projects/generic/container/check-in-container.sh](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/templates/projects/generic/container/check-in-container.sh)
- [tests/naming.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/tests/naming.rs)
- [tests/naming_properties.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/tests/naming_properties.rs)
- [tests/e2e_lifecycle.rs](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/tests/e2e_lifecycle.rs) (lines 410-435, 13755-13780)
- [.config/nextest.toml](file:///tmp/claude-1000/s/619943917384/scratchpad/rename-review/snap3/.config/nextest.toml)

### Commands Run

- `ls -la && git status -s && git log -n 5 --oneline`
- `wc -l src/audit/mod.rs src/sync/state.rs src/template/mod.rs tests/naming.rs src/names.rs src/sync/mod.rs src/main.rs tests/naming_properties.rs; ast-grep --version 2>&1 || true`
- `ast-grep outline --view expanded src/audit/mod.rs && echo "=== state.rs ===" && ast-grep outline --view expanded src/sync/state.rs && echo "=== template/mod.rs ===" && ast-grep outline --view expanded src/template/mod.rs`
- `rg -n "names::|LEGACY_|read_or_moved|ignore_state_in|path_in_use|recorded_project_type|refuse_symlink_under|require_state_file" src/ tests/`
- `wc -l src/init.rs src/manifest/mod.rs && ast-grep outline --view expanded src/main.rs | head -n 100`
- `rg -n -i "(^|[^a-z])ude([^a-z]|$)" src/ templates/ docs/SPECIFICATION.md .gitignore && echo "=== backups/locks/branches ===" && rg -n "eidetic-sync|local-push|\.eidetic|\.bak" src/ templates/`
- `ast-grep outline --view expanded src/init.rs`
- `umask && CARGO_TARGET_DIR=/tmp/review-snap3-target cargo nextest run --no-tests=fail -E 'test(sync_state_check) | test(saving_keeps_an_ignore_file) | test(state_moved_while_it_is_read) | test(recorded_project_type) | test(template_candidates) | test(unreadable_old_state) | test(moving_to_the_new_name)'`
- `rg -n "load_from_dir|stage_to_dir|save_to_dir|resolve_conflict|require_state_file|project_config_path|global_config_path" src/`
- `rg -n "eidetic|overrides|state\.json|UDE_|check-in-container" template/ src/sync/staging.rs src/cli/ src/scan/`
- `rg -n "from_mode\(0o000\)|0o000" src/ tests/`
- `tail -n 30 ...task-52.log && (umask 0022 && CARGO_TARGET_DIR=/tmp/review-snap3-target cargo nextest run --no-tests=fail -E 'test(=sync::state::tests::test_saving_keeps_an_ignore_file_that_exists)') && CARGO_TARGET_DIR=/tmp/review-snap3-target cargo nextest run --test naming --no-tests=fail -E 'not test(=old_name_appears_only_where_documented)'`
- `CARGO_TARGET_DIR=/tmp/review-snap3-target cargo nextest run --status-level=all --no-tests=fail -E 'test(sync_state_check) | ...' && CARGO_TARGET_DIR=/tmp/review-snap3-target cargo nextest run --status-level=all --test naming --no-tests=fail -E 'not test(=old_name_appears_only_where_documented)'`
- `CARGO_TARGET_DIR=/tmp/review-snap3-target cargo nextest run --no-tests=fail --test naming -E 'test(=unreadable_old_state_is_not_reported_as_missing)' --no-capture --status-level=all --final-status-level=all; cat .config/nextest.toml 2>/dev/null || true`
- `CARGO_TARGET_DIR=/tmp/review-snap3-target cargo nextest run --no-tests=fail --no-capture -E 'test(sync_state_check_covers_the_old_name) | test(=sync::state::tests::test_saving_keeps_an_ignore_file_that_exists) | test(=sync::state::tests::test_state_moved_while_it_is_read_is_not_a_missing_one) | test(=template::tests::test_recorded_project_type_reads_state_tolerantly) | test(=tests::test_template_candidates_put_every_new_name_before_an_old_one) | test(=moving_to_the_new_name_never_loses_content)' && rm -rf /tmp/review-snap3-target`
- `nl -ba src/sync/state.rs | sed -n '141,156p;280,290p;974,992p' && echo "===" && nl -ba src/template/mod.rs | sed -n '199,207p' && echo "===" && nl -ba tests/naming.rs | sed -n '386,408p'`
