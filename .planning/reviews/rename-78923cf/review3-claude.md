## Verdict

**No blocking defect found.** Nothing I traced in `REVIEW-round3.diff` or in the code it touches should stop the merge. This verdict rests on reading alone: I had no shell, so nothing was compiled or run. It covers the two fix diffs and their call paths, not the whole rename.

## CONFIRMED

### 1. Low: an interrupted first save leaves an empty `.eidetic/.gitignore` that is never repaired

`src/sync/state.rs:149-150`, introduced by round 3:

```rust
match fs::File::create_new(&path) {
    Ok(mut file) => file.write_all(b"/.gitignore\n/state.json\n/.tmp*\n"),
```

The replaced code wrote a temp file and used `persist_noclobber`, so the file appeared complete or not at all. Now it exists empty before it has content.

- **Failure scenario:** the process is killed, or `write_all` fails, between the two calls on the first save in a project whose `.gitignore` knows only `.ude/state.json`.
- **Why it sticks:** every later save hits `if names::present(&path) { return Ok(()); }` at `src/sync/state.rs:144` and skips the file.
- **Consequence:** the save succeeds, `.eidetic/state.json` is unignored, and `git add -A` stages it. That is the outcome the file exists to prevent.
- **Detection:** doctor reports it only when the old state name is ignored. A project with no rules gets no warning (already accepted).
- **Fix direction:** setting the mode on the temp file before `persist_noclobber`, as `stage_to_dir` does for the state, would have fixed readability without losing atomicity.

### 2. Low: two round-3 fixes have no test; reverting either leaves the suite green

- **`src/template/mod.rs:203`**: `let state = crate::sync::state::read_or_moved(&state_path, &current).ok()?;`. The only test of `recorded_project_type` is `test_recorded_project_type_reads_state_tolerantly`, which never moves a state between selection and read. It passes with the old `std::fs::read_to_string(state_path)`.
- **`src/sync/state.rs:283-286`**: `Err(e) if e.kind() == std::io::ErrorKind::NotFound => fs::symlink_metadata(&target),`. In `test_state_save_mode` and `test_state_move_keeps_the_mode_and_other_old_files`, `existing` never disappears, so the fallback arm is never taken.
- **Failure scenario if the second regresses:** a 0600 state moved by a concurrent command is rewritten 0644, with no test failing.

### 3. Low: `unreadable_old_state_is_not_reported_as_missing` passes without any round-3 source change

`tests/naming.rs:386-407`. The path it exercises is `require_state_file` → `names::present` → `load_from_dir`. Round 3 changes nothing on that path except the visibility of `read_or_moved`.

- It does fail against the round-1 `require_state_file` (`.all(|rel| fs::symlink_metadata(...).is_err())`), so it is a late regression test for an earlier fix, not evidence for round 3.
- As root it asserts nothing: `let hidden = fs::read(directory.join("state.json")).is_err();` is false, and every assertion sits inside `if hidden {`. A CI container running as root reports this test green with zero checks.

### 4. Low: the `.gitignore` mode assertion cannot fail under a restrictive umask

`src/sync/state.rs:987`: `assert_eq!(mode(&ignore), mode(&plain));`. With umask 077, `plain` is 0600, the same as the temp file the old code produced, so the test passes with the fix reverted. Under the usual 022 it does discriminate (0644 against 0600).

## SUSPECTED

### 5. Low: Git can read the ignore file while it is empty

Same lines as finding 1. A `git add -A` or `git status` running between `create_new` and `write_all` sees no rules and treats `state.json` as untracked. I did not reproduce this, and the window is very small.

## Checked and found sound

- **Doctor rewrite** (`src/audit/mod.rs:702-731`): every combination of the two name pairs gives the expected message. The new assertion at `src/audit/mod.rs:1355-1360` fails against the pre-round-3 early return, so it does discriminate.
- **Compilation, by reading:** `sync::state` is `pub mod`, so the `pub(crate)` call from `template` resolves; the match arms in `ignore_state_in` all have type `io::Result<()>`; `legacy` in the audit function is still used.
- **Spec §3.3:** "warns while only the old names are covered" matches the code.
- **Stale strings:** no doc or test still quotes the removed doctor messages.

## Files read

- `REVIEW-round3.diff` and `REVIEW-all-fixes.diff`, in full
- `docs/SPECIFICATION.md`, lines 410-479
- `src/names.rs`, in full
- `src/sync/state.rs`, lines 1-420 and 890-1096
- `src/sync/mod.rs`, lines 1590-1739, 4795-4914 and 5075-5119
- `src/audit/mod.rs`, lines 630-759 and 1270-1399
- `src/main.rs`, lines 528-637 and 1985-2030
- `src/template/mod.rs`, lines 125-206
- `tests/naming.rs`, lines 90-239
- `Cargo.toml` and the `.gitignore` templates, by search only

## Commands run

None. I used only file reads and searches.
