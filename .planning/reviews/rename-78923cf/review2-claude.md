**No blocking defect found.** Nothing was compiled or run: this session had only file-reading tools, so every item below comes from tracing the code. "CONFIRMED" means confirmed by trace, not reproduced.

## CONFIRMED

### 1. Medium: a state that reaches `.eidetic/` without a save stays unignored (publishes file contents)
- **Where:** `src/sync/state.rs:275`, `ignore_state_in(&eidetic_dir)?;`. This call in `stage_to_dir` is the only place the ignore file is created.
- **Why it matters:** `sync status`, `doctor` and a pull with nothing to apply never stage a state. The pull returns early at `src/sync/mod.rs:2227`, `return PullResult::Success(report);`.
- **Scenario:** an old project with the old `.gitignore`. The user migrates by hand with `mv .ude .eidetic`. `eidetic sync status` reports clean and nothing saves. `git add -A` then stages `.eidetic/state.json`, including its `ancestor_content`.
- **Second route:** the conflict message tells the user to place the file by hand (`src/names.rs:71`, "keep the one you want as {} and remove the other"). This only leaks if `.eidetic/.gitignore` is absent or lacks the state rule.
- **What still protects:** only the `doctor` warning at `src/audit/mod.rs:704`, if the user runs it.
- **Doc mismatch:** §3.3 says "Each save therefore creates `.eidetic/.gitignore` … which keeps the state out of Git" (`docs/SPECIFICATION.md:466`). That holds per save, not per project.
- **Test gap:** `state_stays_ignored_under_ignore_rules_from_before_the_rename` only covers a path that saves (`tests/naming.rs:317`).

### 2. Low: item 2 is fixed for one of two readers
- **Where:** `src/template/mod.rs:201-202`:
  `let state_path = crate::sync::ProjectState::path_in_use(project_dir).ok()?;`
  `let state = std::fs::read_to_string(state_path).ok()?;`
- **Problem:** round 2 edited this function but did not use `read_or_moved`. A state moved between the two lines reads as "no recorded type".
- **Scenario:** recorded type `node`, no `package.json`, state under `.ude/`. Command A (`sync pull`) reaches `sync_context` (`src/main.rs:1322`) while command B commits a save. A gets `None`, falls to `"rust"` (`src/template/mod.rs:194`), and loads the real state through the fixed path. A then renders `mise.toml` for the wrong type and pull rewrites it.
- **Why not accepted:** this is a read during a move, not a concurrent save. The window is narrow and the result is recoverable.

### 3. Low: the item 2 test passes without the fix being wired in
- **Where:** `src/sync/state.rs:949-966`, `test_state_moved_while_it_is_read_is_not_a_missing_one`.
- **Problem:** it asserts on `read_or_moved(&selected, &current)` directly. If `load_from_dir` (line 181) went back to `fs::read_to_string(&state_path)`, the test would still pass.
- **Related cosmetics:** after the fallback read, errors still name the vanished old path (`state.rs:193`, `"State file {} is corrupt"` with `state_path`). `names::resolve` can also fail spuriously during a move: old name seen at `names.rs:62`, new name seen at `:65`, then "both exist, and … could not be read: No such file". That exits 2 with no data loss.

### 4. Low: item 7 has a fix and no test; item 9 is partly open
- **Item 7:** `src/sync/mod.rs:4897-4899`, `.any(|rel| names::present(&local_root.join(rel)))`. Nothing exercises an unreadable `.ude`; the only `require_state_file` assertion is the old one at `sync/mod.rs:9339`.
- **Item 9, "an old template directory":** covered only by string order in `test_template_candidates_put_every_new_name_before_an_old_one` (`src/main.rs:2858`). No test shows a tree under `ude/templates` being found and used. The naming tests cannot do this, because `CARGO_MANIFEST_DIR/templates` always wins.

### 5. Low: a dropped stage now leaves a file behind, against the code's own comments
- **Where:** `ignore_state_in` runs at stage time, not at commit.
- **Contradicted text:** `src/sync/mod.rs:2231-2232`, "dropping `transaction` deletes the temps and the directories staging created, so nothing in the project changes". Also the spec's "Each save".
- **Scenario:** a pull on an old project fails in its rename phase (`sync/mod.rs:2333-2340`). It leaves `.eidetic/.gitignore` while the state stays in `.ude/`.
- **Side effect:** push stages two variants (`sync/mod.rs:324-335`), so the ignore file appears even if neither is committed. Harmless, but an undocumented write on failure paths.

### 6. Low: doctor shows one warning at a time, with a remedy the spec no longer gives
- **Where:** `src/audit/mod.rs:702-706` returns early with "(run 'eidetic sync pull' to update .gitignore, or add the new name)".
- **Problem:** on an old project before its first save, this hides the backup warning at `:722`. The remedy also contradicts §3.3, which now says the next save handles the state.
- **Consequence:** after the first save the state warning disappears on its own, and only then does the backup warning appear.
- **Test gap:** the `(Ok(false), Ok(false))` arm (neither backup pattern present, result Pass, `:725`) is untested.

### 7. Low: the command's backup reminder is tied to the move, not to making a backup
- **Where:** `src/sync/state.rs:112-116`, `if names::adopt(&self.target, &legacy)? { eprintln!("  Moved {} to {STATE_FILE_REL}; add *.eidetic-*.bak to .gitignore if it is missing"`.
- **Scenario:** old rules, state already moved (or no state). A later `sync resolve <file> --take-template` or `init` writes `<file>.eidetic-<stamp>.bak` (`src/init.rs:119`) with no reminder.
- **Why I raise it:** the accepted note says "the command and doctor say so". For every backup after the first save, only doctor does.

## SUSPECTED

### 8. Low: the item 3 test's cache assertion may be empty off Linux
- **Where:** `tests/naming.rs:360`, `assert!(!world.root.path().join("cache").exists(), …)`.
- **Problem:** it relies on `XDG_CACHE_HOME`. If the `directories` crate ignores XDG variables on macOS (my recollection, not checked), the assertion is vacuous there. The exit-code and message assertions still discriminate for the `--remote` rows.
- **Related:** `old_names_are_read_when_they_are_the_only_ones` (`tests/naming.rs:370`) has the same XDG assumption, as did round 1's test.

### 9. Low: existing tests that fabricate `.eidetic/state.json` by hand
- **Problem:** such a test that then compares a whole tree would see the new `.eidetic/.gitignore`.
- **Status:** there are 45 `snapshot_tree(` uses in `tests/e2e_lifecycle.rs`. I did not audit them and could not run the suite.

## Traced and found sound
- **Early state check** (`src/main.rs:539`): runs after config load and before any store, cache or lock access. Exit 2 matches §2.
- **`read_or_moved`:** falls back only when the selected path is the old one and the error is NotFound.
- **Template order:** matches the §3.3 row.
- **`names::in_use`:** gives the old name only when it alone exists.
- **`require_state_file`:** an unreadable path now reaches `load_from_dir`, which reports the reason.
- **Sync scope:** sync works from a fixed managed-file list, so `.eidetic/.gitignore` is never a push candidate.
- **Local push lock:** its directory has its own `*` ignore file (`src/sync/mod.rs:793`).
- **Item 5 test** (`src/template/mod.rs:475-482`): fails without the fix.
- **§3.3 exceptions:** the new `ALLOWED` strings in `tests/naming.rs:44-47` each match the spec text at lines 452, 453, 461 and 462.

## Files read
- `REVIEW-round1-findings.md`, `REVIEW-round2.diff`, `REVIEW-round1-handwritten.diff`
- `src/names.rs`, `tests/naming.rs`, `templates/projects/generic/gitignore.repo` (whole)
- `docs/SPECIFICATION.md` (lines 425-479)
- `src/sync/state.rs` (1-330, 700-950)
- `src/sync/mod.rs` (290-338, 655-830, 1596-1845, 2225-2349, 4800-4915, 6940-6978)
- `src/main.rs` (225-294, 490-640, 896-970, 1828-1917)
- `src/audit/mod.rs` (655-754)
- `src/template/mod.rs` (150-209)
- `src/init.rs` (96-145, 440-499)
- Grep hits only: `tests/e2e_lifecycle.rs`, and across `src/`, `templates/`, `template/`, `scripts/`, `.gitignore`

## Commands run
None. No shell was available, so there was no `cargo build`, `cargo test` or `git`.
