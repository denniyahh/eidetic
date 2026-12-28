## CONFIRMED

### 1. Blocking — Migration can silently turn an existing project into an empty state

**`src/sync/state.rs:157–160`**
```rust
let state_path = names::resolve(&current, &legacy)?;
let content = match fs::read_to_string(&state_path) {
    Ok(content) => content,
    Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
```

**`src/names.rs:93–94`**
```rust
if resolve(current, legacy)? == legacy {
    fs::rename(legacy, current).map_err(failed)?;
```

A concrete interleaving:

1. Process A resolves the state path to `.ude/state.json`.
2. Process B saves state, renaming it to `.eidetic/state.json`.
3. Process A opens the previously resolved path, gets `NotFound`, and returns an empty state.
4. Process A can subsequently save that empty or partially reconstructed state over B's valid state.

This loses ancestor records, tombstones, conflicts and project-only overrides. The state still exists throughout the operation.

There is also a publishing consequence. **`src/sync/mod.rs:1268–1269`** distinguishes an unmanaged recreation from a publishable local file using the tombstone:

```rust
(None, Some(_), None) if tombstoned => SyncStatus::Unmanaged,
(None, Some(_), None) => local_change,
```

An empty state removes that distinction.

**Verification:** Reproduced the underlying stale-path read with and without an intervening rename in a temporary directory. The complete CLI interleaving was not executed.

**Required fix:** Coordinate state readers and writers across both names. At minimum, re-resolve a disappearing selected path before accepting an empty state.

### 2. Blocking — Existing ignore rules expose backups containing the original local file

**`src/init.rs:119`**
```rust
format!("{name}.eidetic-{stamp}.bak")
```

**`src/sync/mod.rs:1752–1757`**
```rust
taken.backup = Some(crate::init::create_backup(
    local_root,
    rel,
    local,
    backup_stamp,
)?);
```

**`REVIEW-full.diff:4854–4857`** shows the previous generated ignore rule and the addition of the new pattern:

```gitignore
*.eidetic-*.bak
# The same backups from before the command was renamed from ude
*.ude-*.bak
```

An existing project has only `*.ude-*.bak`. Run `eidetic sync resolve mise.toml --take-template` against a locally modified file. The original local bytes are copied into a new, unignored backup. A subsequent `git add -A` can stage those bytes.

This also affects reinitialization. **`src/init.rs:430–432`** explicitly skips files that already have state records:

```rust
if prior_state.has_record(rel) {
    actions.push((rel.clone(), InitAction::Skip));
    continue;
```

Reinitialization therefore cannot be assumed to upgrade an existing managed `.gitignore`.

Section 3.3 warns about exposed state, but omits this backup exposure. The migration reminder at **`src/sync/state.rs:114`** mentions only state.

**Verification:** A disposable Git repository using the old rules reported:

```text
?? .eidetic/state.json
?? mise.toml.eidetic-1.bak
```

The corresponding old names were ignored. Replacing the rules with the current template hid both files.

**Additional gap:** Neither override directory is ignored by the generated `templates/projects/generic/gitignore.repo`. Both appeared in Git status with the current template. The repository's own `.gitignore` covers both, which can conceal this difference during development. This override exposure predates the rename.

### 3. Blocking — The renamed push lock breaks mutual exclusion between versions

**`REVIEW-full.diff:2364`**
```rust
for component in [".ude", "cache", "local-push"] {
```

**`src/sync/mod.rs:684`**
```rust
for component in [".eidetic", "cache", "local-push"] {
```

**`src/sync/mod.rs:673–679`**
```rust
let directory = local_push_lock_directory(&root, true)?;
let path = directory.join("push.lock");
let file = open_local_push_lock(&path)?;
let _guard = RemoteLockGuard::lock_file(file, &path, 10, "local template push")?;
```

The lock belongs to the **canonical template root**, so this affects different projects sharing a template installation.

Two developers or processes can run `ude sync push` and `eidetic sync push` simultaneously against that installation. Both acquire their respective locks, scan the same upstream version, and prepare different replacements for the same ordinary template.

**`src/sync/mod.rs:2714`** stages ordinary writes without the agent-specific guard:

```rust
_ => transaction.stage_write(upstream_rel, &parameterized_bytes, mode),
```

**`src/sync/staging.rs:232`** then replaces the target:

```rust
temp.persist(&target).map_err(|e| {
```

The later replacement can silently overwrite the earlier push. Both projects can record successful publication.

**Verification:** In a temporary repository, I acquired exclusive locks on both paths simultaneously. A second acquisition on each individual path failed, establishing the control.

#### Judgment on the other lock concerns

| Concern | Verdict |
|---|---|
| Mixed-version concurrent pushes | **Real.** Separate lock files permit concurrent writers. |
| Old lock files become unignored after migration | **Generally no.** Each successfully initialized lock directory supplies its own ignore file. |
| Interrupted lock creation leaves unignored files | **Real.** The lock is opened before its ignore file is installed. |
| Existing tracked lock files become untracked | **No.** Ignore rules do not remove tracked files. |
| Lock metadata automatically published by sync | **No path found.** `MANAGED_FILES` at `src/sync/mod.rs:532–544` excludes both lock directories. |
| Remote cache contention | Separate concern. The renamed remote cache uses separate checkouts. |

The ignore implementation at **`src/sync/mod.rs:804`** writes:

```rust
staged.write_all(b"*\n").map_err(report)?;
```

I verified that this hides both lock files and the nested ignore files after successful setup.

Section 3.3 needs an explicit local-lock compatibility decision. A single shared lock identity is necessary if mixed-version operation is supported.

### 4. Medium — Conflicting state files do not guarantee a command changes nothing

**`docs/SPECIFICATION.md:453–454`**
> When a configuration file, the state file or the variable exists under both names with different values, the command stops, names both and changes nothing.

**`src/main.rs:576–578`**
```rust
cli::SyncAction::Status => {
    let (root_template_dir, _remote_checkout_root, remote_cache) =
        open_sync_templates(&engine, remote_url.as_deref(), &branch, &cache_dir);
```

The authoritative state check happens later, during scanning at **`src/sync/mod.rs:1394`**:

```rust
let project_state = ProjectState::load_from_dir(local_root)?;
```

For remote-backed status, the intervening operations include:

- `src/sync/mod.rs:1830` — `fs::create_dir_all(cache_dir)`
- `src/sync/mod.rs:1850` — `.args(["clone", "--depth", "1", "-b", branch, remote_url])`
- `src/sync/mod.rs:1885` — `reset.args(["reset", "--hard", &format!("origin/{branch}")]);`
- `src/sync/mod.rs:1895` — `clean.args(["clean", "-fd"]);`

A project with conflicting state files and a configured remote can therefore create or modify its cache before reporting the conflict. An inaccessible remote can mask the conflict entirely.

Local push has a similar problem. **`src/main.rs:1227`** enters `with_local_template_push` before the push scan, allowing creation of lock directories, `push.lock`, and `.gitignore`.

**Test gap:** `tests/naming.rs:312–318` checks init, status and pull exits, then compares only the two state files. It does not inspect cache or template-tree changes and omits push.

I found no explicit dry-run flag in the inspected CLI paths. Remote-backed `sync status` is the relevant read-only case.

### 5. Medium — The state reader follows symlinks that the authoritative loader rejects

**`src/template/mod.rs:201–206`**
```rust
let state_path = crate::names::resolve(
    &project_dir.join(crate::names::STATE_FILE),
    &project_dir.join(crate::names::LEGACY_STATE_FILE),
)
.ok()?;
let state = std::fs::read_to_string(state_path).ok()?;
```

Compare **`src/sync/state.rs:155–157`**:

```rust
crate::sync::refuse_symlink_under(project_dir, &current)?;
crate::sync::refuse_symlink_under(project_dir, &legacy)?;
let state_path = names::resolve(&current, &legacy)?;
```

`sync_context` calls the tolerant reader at **`src/main.rs:1310`**, before the authoritative scan.

With `.ude/state.json` pointing outside the project, the template reader opens that target before the engine rejects the symlink. If the target is a FIFO with no writer, the command can block before reaching the rejection.

When both files differ, `.ok()?` also discards the conflict and allows project-type fallback during context construction.

The later engine check prevents treating this as a demonstrated publication bypass. The inconsistent read and potential blocking are independently actionable.

**Test gap:** `src/sync/state.rs:941–949` tests symlink rejection through `ProjectState`, leaving the template reader untested.

### 6. Medium — An explicitly empty container variable bypasses conflict detection

**`templates/projects/generic/container/check-in-container.sh:8–9`**
```bash
if [ -n "${EIDETIC_CONTAINER_IMAGE:-}" ] && [ -n "${UDE_CONTAINER_IMAGE:-}" ] &&
    [ "$EIDETIC_CONTAINER_IMAGE" != "$UDE_CONTAINER_IMAGE" ]; then
```

**Line 13**
```bash
IMAGE="${EIDETIC_CONTAINER_IMAGE:-${UDE_CONTAINER_IMAGE:-rust:1.98-bookworm}}"
```

Section 3.3 specifies fallback when the new variable is **not set**, and refusal when both exist with different values. The implementation treats empty and unset as equivalent.

**Verified with a stubbed Podman function:**

| New variable | Old variable | Actual result |
|---|---|---|
| `new-image` | `old-image` | Exit 1, conflict |
| Explicitly empty | `old-image` | Exit 0, runs `old-image` |

`tests/naming.rs:335–341` covers absence, equality and unequal nonempty values. It omits explicitly empty values.

## SUSPECTED — additional migration hazards

These follow from the implementation, but I did not reproduce the complete failing CLI executions.

### Blocking — A concurrent writer can defeat `adopt`'s conflict check

**`src/names.rs:93–96`**
```rust
if resolve(current, legacy)? == legacy {
    fs::rename(legacy, current).map_err(failed)?;
} else {
    fs::remove_file(legacy).map_err(failed)?;
}
```

The comparison and mutation are separate filesystem operations.

- Another writer can create a differing current file after resolution but before rename. On Unix, rename can replace it.
- Another writer can update the legacy file after an equality comparison but before removal. The updated file is deleted without another comparison.

The same check/use gap applies to parent-directory symlink replacement after validation at `src/sync/state.rs:107–112`.

`tests/naming_properties.rs:45–56` performs resolution and adoption consecutively against stationary regular files. Its property named `moving_to_the_new_name_never_loses_content` does not establish safety under concurrent writers or changing directory entries.

### Medium — An interrupted migration can leave updated project files with stale state

**`src/sync/state.rs:112,118`**
```rust
if names::adopt(&self.target, &legacy)? {
```
```rust
self.temp.persist(&self.target).map_err(|e| {
```

The legacy move itself is one rename. The complete state save involves a subsequent replacement.

Meanwhile, **`src/sync/mod.rs:2332–2343`** commits managed files before committing state:

```rust
// Commit phase: files first, state.json last.
let applied = match transaction.commit() {
```

An interruption after adoption and before persistence leaves the old state under the new name, potentially alongside already-updated project files. A cross-filesystem rename can also fail after managed-file changes.

This does not establish loss of the old state itself. It establishes an untested recovery window in which the migration appears complete by filename while the ledger remains stale.

## Other contract and test discrepancies

- **Low — Resolve documentation contradicts fallback.** `docs/SPECIFICATION.md:188–189` says the three resolve modes refuse a project without `.eidetic/state.json`. `src/sync/mod.rs:4896` explicitly accepts either name with `[STATE_FILE_REL, names::LEGACY_STATE_FILE]`.
- **Low — Diagnostics can identify the wrong file.** `src/main.rs:1342` says `"TypeSafe check skipped: could not read .eidetic/state.json: {e}"` even when the selected and corrupt file is `.ude/state.json`. The underlying error may identify the actual file.
- **Low — Additional compatibility names are undocumented.** `src/sanitizer/gitleaks.rs:1085–1086` requires `EIDETIC_PARITY_DIR`, replacing `UDE_PARITY_DIR` without fallback. This breaks existing parity-test automation. `src/sync/mod.rs:3028` changes the PR branch format to `"eidetic-sync-{}-{}"`, affecting automation matching `ude-sync-*`.
- **Medium — The main migration fixture does not recreate the old installation.** `tests/naming.rs:237–244` initializes using the new binary and then runs `fs::rename(world.path(".eidetic"), world.path(".ude")).unwrap();`. Its generated ignore rules and container script are already upgraded. This fixture cannot catch finding 2.
- **Medium — Override coverage stops at status.** `tests/naming.rs:269–283` checks an edited `mise.toml` and status exit codes. It does not exercise push, TypeSafe evaluation, agent-rule overrides, unreadable override directories or deletion behavior. In particular, `src/sync/mod.rs:1257` classifies an absent local file as `LocalDeleted` regardless of a directory override. This appears to be inherited behavior, so I would clarify the intended deletion semantics before calling it a rename regression.

I found no additional unintended user-facing `ude` references in the inspected production Rust source outside compatibility handling. The entropy implementation checks both spellings at `src/sanitizer/entropy.rs:112–114`, and its legacy-marker test includes negative controls at lines 1321–1328. I found no evidence that the rename disables the other sanitizer checks.

## Files read and commands run

**Files inspected**, in full or targeted ranges:

- `REVIEW-handwritten.diff`, `REVIEW-full.diff`
- `docs/SPECIFICATION.md`, `.gitignore`
- `src/names.rs`, `src/main.rs`, `src/init.rs`, `src/cli/mod.rs`
- `src/sync/mod.rs`, `src/sync/state.rs`, `src/sync/staging.rs`
- `src/manifest/mod.rs`, `src/audit/mod.rs`, `src/template/mod.rs`
- `src/sanitizer/mod.rs`, `src/sanitizer/entropy.rs`, `src/sanitizer/gitleaks.rs`
- `tests/naming.rs`, `tests/naming_properties.rs`
- `templates/projects/generic/gitignore.repo`
- `templates/projects/generic/container/check-in-container.sh`
- Repository-wide name searches, including documentation, templates and tracked-source candidates.

**Commands run**, grouping repeated searches and range selections:

- `wc -l`, `ls -a`, `ls -la .git`, `head`, `grep`, `rg -n`, `sed -n`, `nl -ba`, `cat -n`, `awk`, `paste`
- `command -v ast-grep`, `ast-grep --version`, `ast-grep outline --view expanded <file>`
- `git status --short`
- `bash` with an exported stub `podman` function to exercise container-variable conflict handling.
- `python3` temporary-directory fixtures using `fcntl.flock`, filesystem rename operations, `git init -q`, and `git status --porcelain -uall`.

The snapshot's `.git` directory is empty. Git could not independently confirm commit `78923cf`. I did not run Cargo tests or execute the compiled CLI. The concurrency findings distinguish source-traced interleavings from the filesystem controls actually run. No repository files were modified.
