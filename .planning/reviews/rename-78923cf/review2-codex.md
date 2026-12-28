## CONFIRMED

### 1. Blocking — An existing `.eidetic/.gitignore` can expose private state

**`src/sync/state.rs:144–146`**

```rust
if names::present(&path) {
    return Ok(());
}
```

The save proceeds without establishing that the existing ignore file protects `state.json`. The new test explicitly preserves an ineffective file.

**`src/sync/state.rs:974–976`**

```rust
fs::write(&ignore, "mine\n").unwrap();
state_with("new").save_to_dir(project.path()).unwrap();
assert_eq!(fs::read_to_string(&ignore).unwrap(), "mine\n");
```

**Failure scenario:** A legacy project has the original root ignore rules and an existing `.eidetic/.gitignore` containing unrelated rules. The next save migrates the state. A subsequent `git add -A` stages its contents.

I reproduced this with Git in a disposable repository. `git add -n -A` reported:

```text
add '.eidetic/.gitignore'
add '.eidetic/state.json'
add '.gitignore'
```

Replacing only the nested ignore file with the generated rules removed both `.eidetic` entries from the output.

This contradicts **`docs/SPECIFICATION.md:466–467`**, which says the nested file “keeps the state out of Git.” Round-one item 1 remains open.

### 2. Blocking — An unreadable legacy override can make a private edit publishable

**`src/sync/mod.rs:5091–5093`**

```rust
names::OVERRIDE_DIRS
    .iter()
    .any(|directory| local_root.join(directory).join(rel).exists())
```

`Path::exists()` converts inspection failures into `false`. The code explicitly accepts that behavior in **`src/sync/mod.rs:5181`**:

> Ordinary override detection continues to treat an unreadable target as absent.

**Failure scenario:** A project has an edited `scripts/hooks/pre-push` and a corresponding `.ude/overrides/scripts/hooks/pre-push`. Remove search permission from `.ude/overrides/scripts`, leaving the state and agent-rule directories accessible.

I verified that this makes the hook override return `Permission denied` while the unrelated agent-rule lookup still returns an ordinary missing-file result. Restoring permissions makes the hook override visible again.

The publication path is:

- **`src/sync/mod.rs:1449`** — `check_for_override(local_root, &rel)` returns false.
- **`src/sync/mod.rs:1265`** — unchanged upstream classifies the edit as `local_change`, which becomes `LocallyModified`.
- **`src/sync/mod.rs:2532–2533`** — the `Overridden` publication guard no longer applies.
- **`src/sync/mod.rs:2667–2673`** — an otherwise acceptable edit enters `candidates_to_write`.

A private, non-secret hook customization can therefore reach the shared template. The ordinary secret scanner does not establish whether the file is private.

This violates **`docs/SPECIFICATION.md:447`**, “An override in either directory counts.” The filesystem failure and code path are confirmed. I did not execute an end-to-end push.

### 3. Medium — The project-type reader still loses a state move

**`src/template/mod.rs:201–202`**

```rust
let state_path = crate::sync::ProjectState::path_in_use(project_dir).ok()?;
let state = std::fs::read_to_string(state_path).ok()?;
```

The main loader retries a moved state through `read_or_moved` at **`src/sync/state.rs:181`**. This reader does not.

**Failure scenario:** A Node project also contains `Cargo.toml`. A sync command selects `.ude/state.json`. Another command moves it before the type reader opens it. The reader returns `None`, and **`src/template/mod.rs:187–188`** selects Rust:

```rust
if project_dir.join("Cargo.toml").exists() {
    "rust".to_string()
```

The engine can subsequently load the migrated state successfully while rendering with the wrong project type. `sync resolve mise.toml --take-template` can consequently install the Rust configuration in the Node project.

The regression test at **`src/sync/state.rs:959`** calls:

```rust
read_or_moved(&selected, &current).unwrap(),
```

It would still pass if `load_from_dir` stopped using that helper. It also cannot detect the remaining defect in `recorded_project_type`.

### 4. Medium — Doctor reports passing backup protection when neither pattern exists

**`src/audit/mod.rs:722–725`**

```rust
(Ok(false), Ok(true)) => CheckStatus::Warning(
    ".gitignore ignores backups under their old name, but not *.eidetic-*.bak (run 'eidetic sync pull' to update .gitignore, or add the new pattern)".to_string(),
),
_ => CheckStatus::Pass,
```

The warning requires the old backup example to be ignored. If neither example is ignored, doctor passes.

The test expressly requires that result at **`src/audit/mod.rs:1342–1345`**:

```rust
assert_eq!(
    ignore(format!("{legacy}\n{SYNC_STATE_PATH}\n")),
    CheckStatus::Pass
);
```

**Failure scenario:** A legacy project has customized its root ignore file to retain the state rules but removed the backup rule. After migration, doctor passes despite both backup names being exposed.

I verified the Git results for that configuration. I also verified a second false negative: `/*.eidetic-*.bak` protects the root-level probe but leaves `scripts/hooks/pre-push.eidetic-20261228.bak` exposed.

Both contradict **`docs/SPECIFICATION.md:470`**:

> and `eidetic doctor` warns until the pattern is there.

### 5. Low — The legacy template fallback still lacks a regression test

**`src/main.rs:2872–2873`**

```rust
&format!("/p/bin/{}", names::SHARE_TEMPLATES[1]),
&format!("/d/{}", names::DATA_TEMPLATES[1]),
```

The expected legacy paths come from the same constants as the implementation.

**Failure scenario:** Change `ude/templates` to a nonexistent directory in `DATA_TEMPLATES`. The candidate-order assertion still passes because its expectation changes with the implementation. The other search tests use arbitrary temporary directory names.

Round-one item 9 remains incomplete. No test establishes that a real legacy-only installation is discoverable under the contractual spelling.

## SUSPECTED

None beyond the confirmed findings above. I found no additional demonstrated defect in the early conflict check, `names::in_use`, `require_state_file`, or the implemented template search order.

## Review evidence

**Files read**, including targeted ranges where applicable:

- `REVIEW-round1-findings.md`
- `REVIEW-round1-handwritten.diff`
- `REVIEW-round2.diff`
- `docs/SPECIFICATION.md`
- `src/main.rs`, `src/names.rs`, `src/init.rs`
- `src/sync/mod.rs`, `src/sync/state.rs`
- `src/template/mod.rs`, `src/audit/mod.rs`
- `src/manifest/mod.rs`, `src/sanitizer/mod.rs`
- `tests/naming.rs`, `tests/naming_properties.rs` through the diff
- `templates/projects/generic/gitignore.repo`
- `templates/projects/generic/hooks/pre-push`
- `templates/projects/generic/container/check-in-container.sh`
- `templates/projects/agents/mise.toml.jinja`

**Commands run:** `ls`, `find`, `wc`, `sort`, `head`, `cat`, `grep`, `rg`, `sed`, `nl`, `id -u`, `ast-grep --version`, `ast-grep outline --view expanded`, `git rev-parse HEAD`, and Python disposable fixtures using `git init -q`, `git add -n -A`, `git check-ignore --no-index`, `chmod`, and `stat`.

The snapshot did not expose a usable Git repository, so I could not independently verify the supplied commit hash. I did not build or run the Rust suite. No source files were modified.
