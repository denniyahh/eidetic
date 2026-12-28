Nothing was executed (no shell in this session), so every finding below is from code tracing; "CONFIRMED" means the path is traced end to end in source, not reproduced.

## CONFIRMED

### 1. Blocking: the state file moves out from under the project's ignore rules, and the documented remedy often cannot work
- `src/sync/state.rs:112-116`: every save calls `names::adopt` and prints only `"Moved {} to {STATE_FILE_REL}; .gitignore must cover the new name"`.
- Init, direct push, resolve, `--project-only`/`--publish`, `--take-template` and pull all save, so all of them move the state.
- `src/init.rs:366-367`: init never rewrites `.gitignore` (`"kept when committed or when it is an existing `.gitignore`"`). `eidetic init` in an old project therefore leaves `.eidetic/state.json` unignored.
- `docs/SPECIFICATION.md:458` claims "`eidetic sync pull` updates it". Pull only copies whatever the template source holds (`src/sync/mod.rs:5051-5052`, `projects/generic/gitignore.repo`). That source is the existing `central_repo`, or the old tree that `src/names.rs:28,31` deliberately still finds (`"ude/templates"`, `"../share/ude/templates"`), and neither has the new lines.
- `src/audit/mod.rs:704` then tells the user to `run 'eidetic sync pull' to update .gitignore`, which changes nothing in that case.
- **Scenario:** an old project with `central_repo` pointing at an un-updated template repo. The user runs `eidetic sync push`, the state moves, and `git add -A` commits `.eidetic/state.json`. Per spec §3.2 that file holds "ancestor fingerprint and content per managed file", so content is published. On another machine, per `templates/projects/generic/gitignore.repo:37-38`, init "treat[s] every uncommitted managed file as deleted locally".
- The push lock directory already protects itself with its own `*` ignore file (`src/sync/mod.rs:793-808`); `.eidetic/` does not.
- No test covers this: `World` in `tests/naming.rs` is never a git repository.

### 2. Medium: new backups and crash temp files are also unignored in old projects, and nothing warns
- `src/init.rs:119` writes `"{name}.eidetic-{stamp}.bak"`; an old `.gitignore` has only `*.ude-*.bak`.
- `src/sync/state.rs:241` stages in `.eidetic/`; the old rule is `.ude/.tmp*`.
- **Scenario:** `eidetic sync resolve .gitconfig --take-template` in an old project leaves `.gitconfig.eidetic-<stamp>.bak`, holding the user's local edit, as an untracked, unignored file.
- Spec lines 457-459 mention only `state.json`, and the doctor check (`src/audit/mod.rs:670-706`) looks only at the two state paths.

### 3. Medium: a reader racing the move, or the old binary afterwards, silently gets an empty state
- `src/names.rs:47-52` picks a path; `src/sync/state.rs:158-160` then reads it with `Err(e) if e.kind() == NotFound => return Ok(Self::default())`.
- **Race:** process A resolves to `.ude/state.json`, process B's commit renames it away, and A proceeds with an empty state instead of an error. If A is `init`, recorded files look unrecorded: they are backed up and replaced, and A's save overwrites B's state, losing override marks and open conflicts. The window is narrow.
- **Old binary:** the same thing happens deterministically for `ude`, which the spec keeps installable ("There is no `ude` command alias", line 461). After any `eidetic` save, `.ude/state.json` is gone and `adopt` removes `.ude/` (`src/names.rs:98-100`). `ude init` or `ude sync` starts from an empty state and writes a new `.ude/state.json`; `eidetic` then refuses with "both exist and differ".
- §3.3 says nothing about running both versions.

### 4. Low: messages and help steer old-name users into the "both exist and differ" stop
- `src/main.rs:913` and `:918` say `"…set sync.central_repo in .eidetic.toml."`; `src/cli/mod.rs:215` says `"defaults to central_repo in .eidetic.toml"`.
- **Scenario:** a project using `.ude.toml` follows the message and creates `.eidetic.toml`; the next command exits 2 (`src/names.rs:55-56`).
- `src/main.rs:1342` hard-codes `"could not read .eidetic/state.json"` even when the file in use is `.ude/state.json`. Only `src/main.rs:273-276` names the file actually in use.

### 5. Tests that do not exercise their claim
- **Entropy near-miss (`src/sanitizer/entropy.rs:1326`):** `"{tok} rude-allow-entropy\n"` is rejected because of the hyphen, not the `r`. Matching is by substring (`:114`, `line.windows(...)`), so `rude:allow-entropy`, `include:allow-entropy` and `exclude:allow-entropy` all silence the scanner. The substring semantics come from the old marker; the new test gives no boundary control, and the short marker is now kept indefinitely.
- **Old global config read alone:** untested. `tests/naming.rs` `files_that_differ_under_both_names_stop_the_command` writes identical or differing pairs only; the identical case passes even if the old file is never read.
- **Old template directories:** `DATA_TEMPLATES` and `SHARE_TEMPLATES` are used only at `src/main.rs:2118,2124`, with no test.
- **Agent-rule override in the old directory:** `checked_agent_override` (`src/sync/mod.rs:5100`) is the one that withholds publishing. The unit test at `:5185-5207` uses only `.eidetic/overrides`, and `override_under_either_name_counts` uses `mise.toml`.
- **"Changes nothing":** the same test asserts only that the two state files are unchanged; it takes no snapshot of the project tree.
- **Property test (`tests/naming_properties.rs`):** it calls `resolve` and `adopt` on plain files only. It does not cover `StagedState::commit`, symlinks, a directory at either name, or interruption, though `src/names.rs:79-80` claims interruption safety.
- **Name scan (`tests/naming.rs` `old_name`):** `(?i)(^|[^a-z])ude([^a-z]|$)` cannot see CamelCase such as `UdeManifest`, and `old_name_pattern_finds_the_forms_it_must` has no such case. I found none remaining today.
- **State fallback e2e:** `project_with_the_old_names_keeps_its_state_and_configuration` compares status text before and after the rename but never shows the output differs with no state. The repo's own `templates/universal/generic/rules/RULE_ZERO.md:27` requires an opposite-result case.

### 6. Push lock verdict: low; one real gap, no publication or tracking problem
- `src/sync/mod.rs:684` (`[".eidetic", "cache", "local-push"]`) puts the lock in the local template root, not the project.
- **Real gap:** `ude` locks `<root>/.ude/cache/local-push/push.lock` and `eidetic` locks a different file, so the two versions pushing to one local template root do not exclude each other. That root can be the shared `~/.local/share/ude/templates` that `src/names.rs:28` still resolves. The guarantee at `src/sync/mod.rs:655-656` ("The guard lasts through the caller's scan, template changes and state commit") is void across versions.
- **Leftovers are harmless:** the old directory carries its own `*` ignore file, so it stays untracked. Templates are addressed by fixed paths in `map_to_upstream` (`:5047-5068`) and never walked, so it cannot be published. The repo's `.gitignore:10-11` keeps the `.ude/` lines.
- **Documentation:** §3.3 should have a "not read" row for it. `src/names.rs:6` ("the only code that knows the old names") is accurate, but `.eidetic` is hard-coded at `src/sync/mod.rs:684` and `src/sync/state.rs:234` instead of coming from `names`.

### 7. Low: doc and code mismatches
- `src/names.rs:79` says "The move is one rename", but `src/sync/state.rs:112-118` does two (adopt, then persist). Between them the old content sits under the new name with `.ude/` already removed. This loses nothing, but a failed persist still leaves the project migrated, against "changes nothing".
- `src/template/mod.rs:201-205` swallows the both-differ error with `.ok()?`. The command still stops because the later `load_from_dir` fails.
- `stage_to_dir` creates `.eidetic/` (`src/sync/state.rs:234-235`) before a later failure, so a failed pull or push leaves an empty `.eidetic/` in an old project.
- §3.3 omits: the `.ude/.tmp*` rule, the `ude-sync-*` to `eidetic-sync-*` PR branch prefix (`src/sync/mod.rs:3028`), and the doctor check name change.

## SUSPECTED (speculation)
- **Template merge conflict:** the template adds its new ignore lines at the end of the file (`gitignore.repo:42-44`). A user who appended their own ignores there likely gets a three-way conflict on pull, leaving `.gitignore` unfixed. I did not trace the merge code.
- **Mixed-version teams:** renaming a committed `.ude.toml` as the spec advises (line 455) makes teammates still on `ude` fall back to defaults, dropping `central_repo` and `exclude`.
- **Symlink shim:** `ln -s .eidetic .ude` to serve both binaries makes every command fail at `src/sync/state.rs:156`, with no hint about the cause.

## Checked and found sound
- There is no dry-run flag, and `sync status` and `doctor` never save state.
- The `~/.cache/ude` claim holds: `ensure_remote_repo` (`src/sync/mod.rs:1824-1926`) only clones and resets.
- No `ude-sync` prefix matching exists outside tests.
- CI runs `naming_properties` through `--test '*_properties'`.

## Files read
- `REVIEW-handwritten.diff` (full); `REVIEW-full.diff` (grep only)
- `docs/SPECIFICATION.md` (335-463)
- `src/names.rs`
- `src/sync/state.rs` (80-310)
- `src/sync/mod.rs` (250-340, 600-830, 1800-1940, 2300-2360, 4800-4920, 5040-5220, 10515-10665)
- `src/main.rs` (225-405, 500-550, 900-925, 1300-1380, 1815-1875, 1925-2025)
- `src/init.rs` (90-140, 330-370, 735-825)
- `src/sanitizer/entropy.rs` (96-117, 1312-1330)
- `templates/projects/generic/gitignore.repo`
- `.github/workflows/property-tests.yml`
- Repo-wide greps over `src/`, `templates/`, `scripts/`, `tests/` and `docs/`

## Commands run
None. Only the Read and Grep tools were used; no builds or tests.
