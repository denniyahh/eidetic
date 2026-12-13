# Phase 4: Templates, Archetypes & Manifest Decoupling - Pattern Map

**Mapped:** 2026-12-11
**Files analyzed:** 24 (17 modified source/template files, 1 optional new module, 6 test surfaces)
**Analogs found:** 23 / 24
**Worktree:** `/var/home/denniyahh/Github/universal-dev-env/.worktrees/universal-dev-env-phase-03` on `gsd/phase-04-templates-archetypes-manifest-decoupling`. Every path below is relative to that root and is git-tracked. `git ls-files` was checked for each analog; no gitignored mirror paths are used.

Line numbers were read at HEAD `ec5e6ff`. Plans that run in sequence shift line numbers in `src/main.rs` and `src/sync/mod.rs`, so later plans should re-anchor on the **function names** given here, not only on the line numbers.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `src/manifest/mod.rs` (all-optional structs, `[vars]`, layered loader, `EffectiveConfig`) | config / model | file-I/O + transform (parse, validate, merge) | `src/sync/state.rs` `ProjectState::load_from_dir` (L124-156) for load and errors; same file L39-83 for serde defaults | exact (load/err), self (schema) |
| `src/template/mod.rs` (`TemplateContext::build`, `vars`, Strict, `RenderFailure.variable`) | service (renderer) | transform | same file: `detect_for_project` (L39-140), `render_str_checked` (L209-224) | self-extension |
| `src/sync/state.rs` (v3, kept-override class) | model / store | file-I/O (JSON ledger) | same file: `tombstones`/`conflicts` maps (L54-59), version gate (L144-155), `migrated_from_raw_hashes` (L164-183) | self-extension, exact |
| `src/sync/mod.rs` `scan_project_capturing_rules` (no raw fallback, exclude filter) | service | batch scan + transform | `check_render_back` (L1135-1170) for failure propagation; pull's `IoFailed` (L1874-1888) | exact |
| `src/sync/mod.rs` `push_updates` (single context builder, `skipped_overrides`) | service | request-response (publish gate) | `skipped_missing_upstream` handling (L2286-2291) and `PushResult::Success` fields (L413-438) | exact |
| `src/main.rs` Sync arm (loader, `auto_pr` routing, effective config) | controller (CLI dispatch) | request-response | `missing_proposal_remote` (L59-61) + `.ude.toml` read (L756-771) | exact (replace in place) |
| `src/main.rs` Init arm (two-phase pre-flight/write, backups, D-23 type chain) | controller | file-I/O (batch write) | same block L196-738; staged writes from `src/sync/staging.rs` `StagedTransaction` (L91-262) | self + role-match |
| `src/main.rs` `register_init_git_config` (WR-03), exec-bit restore (IN-01) | utility (git subprocess) | request-response | same fn L2216-2256; `set_executable_if_written` L2299-2301 | self-extension |
| `src/main.rs` `open_sync_templates` Result variant (IN-04, D-24) | utility | request-response (remote fetch) | same fn L1912-1945 and `open_push_templates` L1952-1985 | exact |
| `src/main.rs` `describe_push_completion` (overrides make exit 1) | utility | transform | same fn L1390-1409 | self |
| `src/init.rs` (optional, Claude's discretion, if init outgrows `main.rs`) | controller helper | file-I/O | `src/sync/staging.rs` (module shape, doc comments, `Result<_, String>`) | role-match |
| `Cargo.toml` (+ `glob = "0.3.4"`) | config | n/a | existing `[dependencies]` lines 9-23 | exact |
| `templates/projects/agents/agents.md.jinja` | template | transform (render) | `templates/projects/agents/mise.toml.jinja` L1-9 (`{% if %}` branching on context) | role-match |
| `templates/projects/agents/mise.toml.jinja` | template | transform | same file L1-9 (`project_type` branch) | self |
| `templates/projects/agents/scratch/new-worktree.sh` | utility (shell) | file-I/O | `templates/projects/agents/scratch/check-publish-boundary.sh` L5 (env var with a default) | exact |
| `templates/projects/agents/scratch/sync-personal-env.sh` | utility (shell) | file-I/O | same file L11-17 (error path); `new-worktree.sh` L22-25 (fail with a message, exit 1) | self |
| `templates/projects/agents/scratch/check-publish-boundary.sh` (only if D-02 also matches `upstream/next`) | utility (shell) | file-I/O | itself L5 | self |
| `template/.agents/AGENTS.md`, `template/mise.toml.jinja`, `template/scratch/{new-worktree,sync-personal-env,check-publish-boundary,ci-mac}.sh` | legacy template | n/a | the `templates/` counterparts above | exact (mirror edit) |
| `templates/projects/generic/gitignore.repo` (+ `*.ude-*.bak`) | config template | n/a | same file L29-36 (UDE ignore blocks) | self |
| `src/sanitizer/mod.rs` L753, `src/sync/mod.rs` L8862 and L9030 (struct literals) | test fixture | n/a | `alice_render_ctx` `src/sync/mod.rs` L9014-9032 | self |
| D-02 regression test (unit, `src/template/mod.rs` or `src/sanitizer/entropy.rs` tests) | test | batch scan | `test_r11_templates_corpus_zero_hits` `src/sanitizer/entropy.rs` L1085-1110 + `template_corpus_files` L375-390 | exact |
| Manifest unit tests (`src/manifest/mod.rs` tests) | test | transform | same file L130-161 | self |
| State v3 tests (`src/sync/state.rs` tests) | test | file-I/O | `test_load_future_version_errors` L422-447 | exact |
| e2e tests (`tests/e2e_lifecycle.rs`) | test | request-response (CLI) | `sync_cli`/`sync_cli_command` L3625-3665, `project_with_local_templates`/`reinit_rust` L5664-5675, `test_init_refuses_unreadable_gitignore` L6813-6832, `test_push_refuses_symlinked_local_file` L6836-6865 | exact |
| `docs/SPECIFICATION.md` §3.1 (`[vars]`, precedence, `allow_overrides` reserved) | docs | n/a | none needed (prose) | n/a |

## Pattern Assignments

### `src/manifest/mod.rs` (config/model, file-I/O + transform)

**Analog for schema:** the file itself. **Analog for loading and errors:** `src/sync/state.rs` `load_from_dir`.

**Current schema to change** (L4-10, L39-53). `environment`/`matrix` are required, and the field-level `#[serde(default)]` on `exclude` disagrees with `impl Default` (L59-75):
```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UdeManifest {
    pub environment: EnvironmentConfig,
    pub matrix: MatrixConfig,
    #[serde(default)]
    pub sync: SyncConfig,
}
...
pub struct SyncConfig {
    #[serde(default = "default_strategy")]
    pub strategy: String,
    ...
    #[serde(default)]
    pub exclude: Vec<String>,
}
```
Target shape (RESEARCH Pattern 1, probe-verified with toml 0.8.23): put `#[serde(deny_unknown_fields, default)]` on **every** struct (Pitfall 4) and drop the per-field defaults so `impl Default` is the single source (D-19). `strategy` becomes a serde enum with `rename_all = "kebab-case"` and a single `ThreeWay` variant. Add `pub vars: BTreeMap<String, String>` at the top level (D-03).

**Missing file = default, other read errors are errors** (copy from `src/sync/state.rs` L125-137):
```rust
let content = match fs::read_to_string(&state_path) {
    Ok(content) => content,
    Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
    Err(e) => {
        return Err(format!(
            "Failed to read state file {}: {e}",
            state_path.display()
        ));
    }
};
```
For the manifest loader, `NotFound` returns `Ok(None)` for that layer (D-18). Diagnostics use `e.message()` plus a line derived from `e.span()`, never `e.to_string()` (RESEARCH Pattern 1 `load_layer`, Pitfall 6).

**Global layer path:** reuse the `directories::BaseDirs` lookup the Sync arm already does (`src/main.rs` L741-749, `b.config_dir()`), then `join("ude/config.toml")`. Take the root as a parameter so tests can pass a temp `XDG_CONFIG_HOME` (D-06 "explicit roots").

**Existing tests to keep green** (L130-161): `test_default_manifest_roundtrip` and `test_custom_manifest_parsing`. New rows (unknown key per table, wrong type, bad strategy, non-string var, `[sync]`-only, `exclude = []`) follow the same `#[test]` + `parse_str` + `assert_eq!` style.

---

### `src/template/mod.rs` (service/renderer, transform)

**Analog:** the file itself.

**Context struct to change** (L15-31). Replace the flattened `extra` with a named, always-serialized `vars` (RESEARCH F2, Pitfall 2):
```rust
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_ssh_pubkey: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, String>,
}
```
`extra` is only ever initialized empty: L138, L268, L294; `src/sanitizer/mod.rs` L753; `src/sync/mod.rs` L8862 and L9030. All six sites must change together.

**Single builder (D-06).** Base it on `detect_for_project` (L39-140), but take the roots as arguments instead of reading `BaseDirs` (L44-64). Keep these parts as they are:
- root normalization (L53, L59): `crate::sanitizer::normalize_root(&user_home).to_string()`
- bounded git identity lookup (L66-102): `crate::process::run_bounded(cmd, "git config user.name", crate::process::LOCAL_TIMEOUT)`
- the type chain (L110-125), extended to D-23 order

**Renderer construction** (L187-192). Strict goes here, once, for every caller (D-14):
```rust
pub fn new() -> Self {
    let mut env = Environment::new();
    env.set_keep_trailing_newline(true);
    Self { env }
}
```

**No-echo failure reduction** (L209-224). Extend this pattern with `variable: Option<String>`. Do not add Display text:
```rust
let reduce = |e: minijinja::Error| RenderFailure {
    category: e.kind().to_string(),
    line: e.line(),
};
let mut env = self.env.clone();
env.add_template("template", template_str).map_err(reduce)?;
let tmpl = env.get_template("template").map_err(reduce)?;
tmpl.render(ctx).map_err(reduce)
```
Gate the variable name with: identifier regex and length 64 or less, membership in `tmpl.undeclared_variables(true)`, and the secret scan (RESEARCH F3, Pattern 4). Slice with `template_str.get(range)`, never by indexing. The secret check: `Sanitizer::check_secrets` (`src/sanitizer/mod.rs` L227) is `#[cfg(test)]` only. Production code must call the non-test entry point `scan_bytes(bytes, Path)` (L237+), which `check_secrets` wraps.

**`describe()`** (L167-175) gains an optional ` (name)` suffix. Keep `"{category} at line {n}"` as the prefix so existing assertions such as `"unknown filter at line 2"` (L321) still hold.

**Test pattern** (L298-365, `test_render_str_checked_reports_category_and_line_only`): a sentinel string that must not appear in `{failure:?}` or `describe()`, plus a negative control showing the unchecked `render_str` does leak it (L348-353). Copy this structure for `render_failure_variable_name` (rows: `missing`, `vars.upstream_repo`, `{{ missing | upper }}` must not report `upper`, `.a.b`, a name over 64 characters, a secret-looking name). Use the `alice_ctx()` fixture (L278-296) with `vars` added.

---

### `src/sync/state.rs` (model/store, JSON ledger)

**Analog:** the file itself.

**Additive map pattern** (L54-59). Copy it for the kept-override class (D-13):
```rust
    /// Paths deleted while tracked, keyed like `files`. A path never has both.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tombstones: BTreeMap<String, Tombstone>,
```
Add the new field to `impl Default` (L105-115). Accessors follow `record_tombstone`/`tombstone`/`clear_tombstone` (L260-284) and use `state_key(rel_path)` (L330-332). Decide whether `has_record` (L316-321) includes the new class. Init's ownership rule depends on it: D-07 says a recorded file is never written by re-init.

**Version gate and migration** (L62-70, L144-155):
```rust
pub const CURRENT_STATE_VERSION: u32 = 2;
...
match state.version {
    0 => Err(...),
    v if v > CURRENT_STATE_VERSION => Err(format!(
        "State file {} has version {v}, written by a newer ude (this build supports up to {CURRENT_STATE_VERSION}); upgrade ude", ...)),
    RAW_HASH_STATE_VERSION => Ok(state.migrated_from_raw_hashes(project_dir)),
    _ => Ok(state),
}
```
For v3: bump the constant to 3 and add a `2 => Ok(state.with_version(CURRENT_STATE_VERSION))`-style identity arm. `migrated_from_raw_hashes` (L164-183) ends with `self.version = CURRENT_STATE_VERSION`; v1 still migrates through it. Persist via `save_to_dir`/`stage_to_dir` (L187-223); do not change the write path.

**Test analog:** `test_load_future_version_errors` (L422-447). It loops over `[CURRENT_STATE_VERSION + 1, 99]`, asserts `"newer"` is in the error and that the file bytes are unchanged, and has a negative control that the current version loads. It adapts to v3 automatically. Add a v2-loads-as-v3 row in the style of `test_migrate_v1_content_record` (L464).

---

### `src/sync/mod.rs`: `scan_project_capturing_rules` (service, batch scan)

**The fallback to remove** (L1358-1366, D-15):
```rust
let rendered = match (raw_text, upstream_path.as_deref(), ctx) {
    (Some(text), Some(path), Some(ctx))
        if crate::template::should_render(path, text) =>
    {
        renderer.render_str(text, ctx).ok()
    }
    _ => None,
};
let upstream_content = rendered.as_deref().or(raw_text);
```
**Replacement pattern.** Copy from `check_render_back` (L1145-1153): `render_str_checked` with the error mapped to a fixed message plus `failure.describe()`. Because the function already returns `Result<_, String>` (L1335), use `?`-style `return Err(format!("{}: {}", shared_template_path, failure.describe()))`. The caller in `main.rs` Status (L805-817) already maps `Err` to `EXIT_HARD_FAILURE` with `"Status failed: could not compare the project with upstream: {e}"`.
```rust
let rendered = match renderer.render_str_checked(published, ctx) {
    Ok(rendered) => rendered,
    Err(failure) => {
        return Err(format!(
            "published text does not render back to the local file: {}",
            failure.describe()
        ));
    }
};
```
**Pull** (L1874-1888) still uses `render_str` with `{e}` Display, which quotes template source (RESEARCH Anti-Patterns). Switch it to `render_str_checked` and keep the `PullResult::IoFailed { path, reason }` shape.

**Exclude filter (D-21).** The loop head is L1341: `for rel in MANAGED_FILES.iter().map(PathBuf::from) {`. Add a `.filter(...)` over compiled `glob::Pattern`s (RESEARCH Pattern 6; use `MatchOptions::new()`, not `default()`, Pitfall 9). The patterns have to reach the scan: either add a parameter to `scan_project` (L1308) or set them through a builder, as `with_deletion_history` does on `SyncEngine` (used in `main.rs` L785-790). The builder fits the existing call sites better.

**`MANAGED_FILES`** (L518-530) is the D-15 test-table source, mapped through `map_to_upstream` (L4789-4810), plus `projects/agents/mempalace.yaml.jinja`.

---

### `src/sync/mod.rs`: `push_updates` (service, publish gate)

**Host-home context to replace** (L2223-2245, D-06):
```rust
let dummy_ctx =
    crate::template::TemplateContext::detect_for_project(local_root, "project", "generic");
...
let mut render_ctx = dummy_ctx.clone();
render_ctx.user.home = user_home.to_string();
render_ctx.user_home = user_home.to_string();
render_ctx.user.xdg_config = xdg_config.to_string();
render_ctx.xdg_config = xdg_config.to_string();
```
Use one `TemplateContext::build(...)` from the normalized `user_home`/`xdg_config` arguments (L2225-2226), and pass the same context to both the scan (L2230-2235) and gate 5. To get `vars` here, add a parameter carrying the effective config's vars, or a prebuilt context.

**Skip-list pattern for kept overrides** (L2277-2291). Copy it:
```rust
match state.status {
    SyncStatus::Conflicted | SyncStatus::ConflictPending => {
        skipped_conflicts.push(state.relative_path.clone());
        continue;
    }
    ...
    SyncStatus::MissingUpstream => {
        if state.local_hash != state.ancestor_hash {
            skipped_missing_upstream.push(state.relative_path.clone());
        }
        continue;
    }
    _ => {}
}
```
Check the override set before the status match, and only skip when the file differs from its ancestor. RESEARCH needs the D-13 negative control: an ordinary edit to a non-kept file still publishes. Declare `let mut skipped_overrides = Vec::new();` next to the others (L2249-2254), and add a documented field to `PushResult::Success` (L413-438) in the same doc-comment style:
```rust
        /// Locally edited files whose template the remote never had: never published.
        skipped_missing_upstream: Vec<PathBuf>,
```
Adding a field breaks every exhaustive destructure of `PushResult::Success`: `main.rs` L1115-1127 and the unit tests that match on `PushResult::Success { .. }`. A `..` pattern is fine where the tests already use it.

**Unit test analog for the D-06 todo test:** `test_push_updates_clean_with_parameterization` (L8780-8810). It calls `engine.push_updates(local, upstream, "/home/…", "/home/…/.config", AgentRules::Withheld, true)` and matches `PushResult::Success { synced_files, .. }`. Use a `user_home` that differs from the host and a template with `{{ user.home }}`, and expect no drift.

---

### `src/main.rs` Sync arm (controller, request-response)

**Code to replace** (L755-771, defect #21):
```rust
// Check if .ude.toml exists in current directory or user config
let local_manifest = std::fs::read_to_string(".ude.toml")
    .ok()
    .and_then(|c| manifest::UdeManifest::parse_str(&c).ok());

let remote_url = sync_args.remote.or_else(|| {
    local_manifest.as_ref().and_then(|m| m.sync.central_repo.clone())
});
let branch = sync_args.branch.unwrap_or_else(|| { ... .unwrap_or_else(|| "main".to_string()) });
```
The CLI-wins merge is already the `sync_args.X.or_else(config)` idiom. Keep it for `--remote`/`--branch` (D-17, CLI layer last). A loader error prints with the established prefix style and exits 2. Copy from L221-226:
```rust
Err(e) => {
    eprintln!("  {} Initialization failed: {e}", "✗".red());
    std::process::exit(EXIT_HARD_FAILURE);
}
```
Run the loader **before** the `match sync_args.action` (L775) so every action, including `Resolve`, validates (D-20). Note: Resolve is documented as offline (L776-777). Loading a local file keeps it offline.

**Context call sites to unify** (D-06): Status L800-804 and Pull L967-971 both use `detect_for_project(&local_project, "project", "generic")`; init uses the directory name (L306-309, L321-325).

**auto_pr routing (D-21).** `SyncAction::Push { force, pr }` (L1068). Compute `let pr = pr || cfg.sync.auto_pr;` before the existing guard so the "`--pr` requires a remote" refusal (L1069-1075, helper `missing_proposal_remote` L59-61) still applies. The `pr` flag then flows to `push_to_remote(..., pr, ...)` (L1248-1253) and the ledger branch (L1256).

**Push skip reporting (D-13).** Add a loop in the style of the existing ones (L1170-1216), for example the `skipped_merged` line:
```rust
for file in &skipped_merged {
    eprintln!(
        "  {} {}: merged with upstream changes, skipped (run ude sync pull first)",
        "✗".red(),
        file.display()
    );
}
```
Then add `|| !skipped_overrides.is_empty()` to the `other_skips` argument of `describe_push_completion` (L1128-1135), which sets `exit_code: ... .then_some(EXIT_DRIFT)` (L1407).

---

### `src/main.rs` Init arm (controller, batch file write)

**Analog:** the block itself (L196-738), restructured. Use `src/sync/staging.rs` for the write phase.

**Pre-flight checks that already exist and stay before any write:**
- state load L219-227
- `committed_paths` L257-263
- symlink pre-flight loop L278-304 (D-10 says to extend it with backup targets):
```rust
for rel in &write_targets {
    if let Err(e) = sync::refuse_symlink_under(&project_path, &project_path.join(rel)) {
        eprintln!("  {} Initialization failed: {e}", "✗".red());
        std::process::exit(EXIT_HARD_FAILURE);
    }
}
```
**Writes that currently happen too early** (move after the pre-flight):
- directory creation L340-360 (`fs::create_dir_all(&hooks_dir)` and others)
- template reads and renders inside `materialize_template`/`render_and_write` (L367-534)
- `.gitignore` read L392 and append write L407
- the `kept_ancestor` render (L565-571) and committed read (L575) happen after the writes

**Type resolution to extend (D-23)** (L233-239):
```rust
let project_type = init_args
    .project_type
    .clone()
    .or_else(|| prior_state.project_type.clone())
    .unwrap_or_else(|| "rust".to_string());
```
Insert the `.ude.toml` `matrix.project.type` and file detection between the recorded type and `"rust"`. Detection already exists in `detect_for_project` L119-125. Print a notice when the manifest type differs from the recorded type. For WR-02, an explicit `--type` that differs from `prior_state.project_type` sets a flag that turns the final exit into `EXIT_DRIFT`.

**Render helpers to replace with checked, side-effect-free versions.** `materialize_template` (L2047-2090), `rendered_template` (L2114-2130) and `kept_ancestor` (L2135-2160) all format `render_str` errors with `{e}`:
```rust
renderer
    .render_str(text, ctx)
    .map_err(|e| format!("Failed to render template {}: {e}", src.display()))?,
```
Split each into "compute bytes" (pre-flight; `render_str_checked` + `shared_template_path` (L1771) + `describe()`) and "write bytes" (write phase). `kept_ancestor` already has the right pure shape: `Result<Option<Vec<u8>>, String>`, `NotFound => Ok(None)`, `should_render` branch. Model the plan's per-path "would write" computation on it.

**Staged write for backups and templates.** `StagedTransaction` (`src/sync/staging.rs` L91-262): `new(root)`, `stage_write(rel, bytes, mode)` (validates the target, refuses symlinks and directories, records the dirs it creates so a drop rolls back), and `commit()`. Get the mode from `file_mode_for(rel, target)` (L62-72): hooks and scripts get 0755, an existing file keeps its bits. Backups need `create_new` semantics (never overwrite an existing `.bak`), which `persist` does not give. Either use `NamedTempFile::persist_noclobber`, or check absence in the pre-flight and add a numeric suffix (Claude's discretion).

**Timestamp helper analog.** `now_timestamp` (`src/sync/state.rs` L334-340) uses std only (`SystemTime::now().duration_since(UNIX_EPOCH)`). The UTC `YYYYMMDDTHHMMSSZ` formatter builds on that with Hinnant's `civil_from_days` (RESEARCH Don't Hand-Roll). Put the format in a pure `fn(u64) -> String` and unit-test fixed epochs (`0`, `951782400`).

**Report lines.** Copy the existing kept/unmanaged lines (L641-662):
```rust
println!(
    "  {} Kept existing {} (not overwritten); no shared template, so sync leaves it unmanaged until one is published",
    "✓".green(),
    rel.display()
);
```
Add one line per backup, in the form `Backed up <rel> to <rel>.ude-<ts>.bak`.

**State save** (L626-639). Keep it last, after the git config, as today. Mark kept files (`kept_committed` L264-271 and `kept_gitignore` L364/L389) in the new override class before `save_to_dir`.

---

### `src/main.rs` `register_init_git_config` (WR-03) and exec-bit restore (IN-01)

**Analog:** same function, L2216-2256. The loop that stages unconditionally:
```rust
for hook in ["commit-msg", "pre-commit", "pre-push"] {
    let relative = format!("scripts/hooks/{hook}");
    let path = project.join(&relative);
    match fs::symlink_metadata(&path) {
        Ok(_) => run_git_step(
            git(&["update-index", "--add", "--chmod=+x", "--", &relative]),
            "git update-index --chmod=+x",
        )?,
        ...
```
Change the signature to take the hooks written in this run (for example `written_hooks: &[PathBuf]`) and iterate only those. Keep `run_git_step` (L2270-2277) and `run_git_values` (L2280-2296), both bounded through `process::run_bounded`.

**IN-01.** `set_executable` (L2303+) sets mode 0755 on disk. For an existing managed hook that init did *not* write, call a mode-only variant: preserve the read bits and add exec, as `staging::file_mode_for` computes it (L62-72). Never touch content or the index. Today `set_executable_if_written(wrote, path)` (L2299-2301) skips it entirely.

---

### `src/main.rs` `open_sync_templates` Result variant (IN-04, D-24)

**Analog:** L1912-1945. It exits the process on failure, so init cannot report `Initialization failed: …` (Pitfall 8):
```rust
match engine.ensure_remote_repo(r_url, branch, cache_dir) {
    Ok(cache) => {
        let tmpl_dir = cache.templates_dir.clone();
        let checkout_dir = cache.checkout_dir.clone();
        (tmpl_dir, Some(checkout_dir), Some(cache))
    }
    Err(e) => {
        eprintln!("  {} Failed to sync with remote {}: {}", "✗".red(), process::redact_userinfo(r_url), e);
        std::process::exit(EXIT_HARD_FAILURE);
    }
}
```
Extract a `try_open_sync_templates(...) -> Result<(PathBuf, Option<PathBuf>, Option<sync::RemoteCache>), String>` and make `open_sync_templates` a thin wrapper that prints and exits, so existing callers do not change. The error string must use `process::redact_userinfo(r_url)`. Init holds the returned `RemoteCache` (its lock) for the whole run. The cache dir comes from the same `BaseDirs::cache_dir().join("ude")` the Sync arm uses (L750-753).

---

### Templates: `templates/projects/agents/{agents.md.jinja, mise.toml.jinja}`

**Branching analog** (`mise.toml.jinja` L1-9). This is the only existing context branch in the shipped templates:
```jinja
[tools]
{% if project_type == 'node' %}
node = "24"
{% elif project_type == 'rust' %}
rust = "latest"
{% else %}
node = "24"
rust = "latest"
{% endif %}
```
Copy it for `[tasks.check]`, which replaces L27-29 (`run = "./scratch/ci-mac.sh"`). `run` arrays are valid mise syntax (RESEARCH Code Examples). **Correction to RESEARCH A5:** all three shipped hooks start with `#!/usr/bin/env bash` (checked with `head -1 templates/projects/generic/hooks/*`), so the generic check should use `bash -n`, not `sh -n`, or it may reject valid bash syntax.

**`agents.md.jinja`** (63 lines) is personal prose throughout: L3 fork identity, L6-8 `upstream/next` and `--repo open-gsd/gsd-core`, L12-21 Mac runner and workflow budgets, L27 `denniyahh/gsd-core`, L53-54 `file:///home/denniyahh/...`. Rewrite it with the Strict-safe guards from RESEARCH Code Examples. Guard only with `is defined` or `| default`, never with a bare `{% if vars.x %}` (F1 table). It has the `.jinja` extension, so `should_render` always renders it.

---

### Shell scripts: `templates/projects/agents/scratch/{new-worktree.sh, sync-personal-env.sh}`

**Env-var-with-default analog** (`check-publish-boundary.sh` L5):
```bash
BASE_REF="${GSD_PUBLISH_BASE_REF:-upstream/next}"
```
Use this pattern for `new-worktree.sh`'s hard-coded `upstream/next` (L42-43, L50-51) and the `gsd-core-${SLUG}` directory prefix (L16, also personal). Keep the scripts free of `{{`, or `should_render` turns them into templates (Pitfall 11, `src/template/mod.rs` L152-154).

**Fail-with-message analog** (`new-worktree.sh` L22-25):
```bash
  if [ ! -f "$source" ]; then
    echo "❌ Error: Required personal file is missing: $source" >&2
    exit 1
  fi
```
Apply it to `sync-personal-env.sh` L12 (`PERSONAL_WORKSPACE="${GSD_PERSONAL_WORKSPACE:-/var/home/denniyahh/...}"`): when `GSD_PERSONAL_WORKSPACE` is unset, print an error and exit non-zero (D-05). Note that L14-17 currently `exit 0` when the directory is missing.

**Lines to delete:** `new-worktree.sh` L55-56 (`copy_required_file ... ci-mac.sh`, `... check-workflow-budgets.sh`) and L116 (`bash "\$WORKTREE_DIR/scratch/check-workflow-budgets.sh"`).

**Scope note for the D-02 regex.** A `--hidden -uu` rg for the D-01 terms plus `upstream/next` hits 11 files: `templates/projects/agents/{agents.md.jinja, mise.toml.jinja}`, `templates/projects/agents/scratch/{new-worktree.sh, sync-personal-env.sh, check-publish-boundary.sh}`, `template/.agents/AGENTS.md`, `template/mise.toml.jinja`, and `template/scratch/{new-worktree.sh, sync-personal-env.sh, check-publish-boundary.sh, ci-mac.sh}`. Two of these may not be in the planner's list yet:
- `check-publish-boundary.sh` (both trees) hits only because of its `upstream/next` default.
- `template/scratch/ci-mac.sh` hits on content. RESEARCH treats it only as a file name.

If the D-02 test includes `upstream/next` (CONTEXT "Resolved after research" says it does), the plan must edit those files too.

---

### `templates/projects/generic/gitignore.repo` (D-09)

**Analog:** same file L29-36, the UDE block style. Comment line, then pattern:
```
# UDE sync conflict sidecars (resolve with: ude sync resolve <file>)
*.conflict
```
Add `# UDE init backups of replaced local files` and then `*.ude-*.bak`.

---

### `Cargo.toml`

Add `glob = "0.3.4"` to `[dependencies]` (L9-23). Existing style: plain version strings (`walkdir = "2.5"`), exact pins only for audited crates (`diffy = "=0.5.2"`). Run `mise run supply-chain` afterwards (RESEARCH A3).

## Test Patterns

### D-02 regression test (unit)
**Analog:** `src/sanitizer/entropy.rs` L1085-1110 `test_r11_templates_corpus_zero_hits`:
```rust
let files = template_corpus_files();
...
for file in &files {
    let bytes = std::fs::read(file).expect("read a corpus file");
    ...
        hits.push(format!("{}:{line}", file.display()));
}
...
assert!(files.len() >= MIN_FILES, "only {} corpus files read", files.len());
```
`template_corpus_files()` (L375-390) is `#[cfg(test)] pub(crate)` and walks `templates/` + `template/` with walkdir, which includes hidden files (Pitfall 1). Keep the `MIN_FILES` floor as a guard that the walk actually ran. Collect `path:line` hits and assert the list is empty. Negative control: run the same matcher on an in-memory string that holds `denniyahh` and assert it fires.

### e2e harness (`tests/e2e_lifecycle.rs`)
- **Command constructors.** `ude_command` (L33-40) drops `TYPESAFE_API_KEY` and sets `GIT_CEILING_DIRECTORIES`. `scrubbed_git` (L44-56) and `GitFixture` (L88-116) give hermetic git. Use them only: never `Command::new` directly, never print env.
- **Per-test CLI runner.** `sync_cli`/`sync_cli_with_env`/`sync_cli_command` (L3625-3665) set `HOME`, `XDG_CONFIG_HOME` (`<root>/fake_home/.config`), `GIT_CONFIG_GLOBAL` and `XDG_CACHE_HOME`. The **global config layer** for D-17 tests goes at `<root>/fake_home/.config/ude/config.toml`. No new env plumbing is needed.
- **Fixtures.** `project_with_local_templates` (L5664-5668) copies the repo templates into `<project>/templates`, which `find_templates_dir` finds first. `reinit_rust` (L5671-5675) asserts exit 0. `write_push_fixture_manifest` (L2615-2627) writes a full `.ude.toml` using `toml::Value::String(...)` for safe quoting. `seed_mise_remote_at` (L3298-3317) seeds a bare remote; generalize it for IN-04 and auto_pr.
- **"Tree untouched" assertion (D-10).** `snapshot_tree` (L2845-2858) returns a `BTreeMap<PathBuf, Option<Vec<u8>>>`. Snapshot before and after the failing init and `assert_eq!`. Extend `test_init_refuses_unreadable_gitignore` (L6813-6832), which today checks only the `.gitignore` bytes and exit 2.
- **Test-with-negative-control shape.** `test_push_refuses_symlinked_local_file` (L6836-6865): failing case asserts exit 2 and an unchanged template, then "Negative control: the same edit as a regular file is published" asserts exit 0. Copy this for D-13 (`push_skips_init_kept_override` + an ordinary edit still publishes) and WR-03 (an edited hook is not staged; with no edit, nothing is staged).
- **Existing tests to extend:** `test_init_keeps_uncommitted_gitignore_when_template_is_absent` (L8470-8487) gets a push step for D-13. `test_init_writes_template_over_uncommitted_file_when_template_exists` (L8523-8543) currently asserts a silent overwrite. Under D-08 it must also assert that a `.bak` exists with the old bytes. **This test's meaning changes; update it, do not delete it.**
- **Helpers:** `outputs(&out)` (L3668-3675) for assertion messages, and `assert_status_exit` (L3678).

### Unit tests in `src/sync/mod.rs`
- Scan test shape: `test_scan_crlf_only_difference_in_sync` (L5818-5847). It uses `tempdir()`, `ProjectState::default()` + `record_file` + `save_to_dir`, `write_upstream_gitconfig`, then `scan_status(...)`, with a negative control. Copy it for `scan_applies_exclude` and `scan_propagates_render_failure`.
- Context fixture: `alice_render_ctx` (L9014-9032) and the `render_back` wrapper (L9035-9043). Both need `vars` when the struct changes.

## Shared Patterns

### Exit-code contract and failure printing
**Source:** `src/main.rs` L17-19 (`EXIT_DRIFT = 1`, `EXIT_HARD_FAILURE = 2`) and the repeated init idiom (for example L221-226).
**Apply to:** the config loader errors (D-20), init pre-flight failures (D-10), IN-04 fetch failure, and scan render failure (D-15).
```rust
eprintln!("  {} Initialization failed: {e}", "✗".red());
std::process::exit(EXIT_HARD_FAILURE);
```
Attention outcomes (WR-02 type change, D-13 skipped override) exit `EXIT_DRIFT` through `describe_push_completion` (L1390-1409) or an explicit exit after the success lines.

### No-echo diagnostics
**Source:** `RenderFailure` + `render_str_checked` (`src/template/mod.rs` L156-175, L209-224); `check_render_back` reason text (`src/sync/mod.rs` L1130-1170, "fixed text, the engine's error category and line numbers only").
**Apply to:** every render in init, scan, pull and push (replace all `render_str(...).map_err(|e| format!("...{e}"))` at `main.rs` L2068-2069, L2126-2129, L2154-2157 and `sync/mod.rs` L1362, L1877). Also apply to toml errors: `message()` + line, never Display.

### Symlink refusal before writes
**Source:** `sync::refuse_symlink_under(root, path)`, used in the init pre-flight (`main.rs` L299-304), in template reads (L2054, L2120, L2147) and in state load (`state.rs` L127).
**Apply to:** backup targets, new template reads in the pre-flight, and the global config read.

### Staged, rollback-on-drop writes
**Source:** `src/sync/staging.rs` `StagedTransaction` (L86-262) and `ProjectState::stage_to_dir`/`StagedState::commit` (`state.rs` L79-103, L195-223).
**Apply to:** init's write phase (backups, then templates) and `state.json`.

### Bounded subprocesses
**Source:** `crate::process::run_bounded(cmd, label, process::LOCAL_TIMEOUT)` (`template/mod.rs` L70-74; `main.rs` `run_git_step` L2270-2277).
**Apply to:** git identity in the context builder, `update-index`, and any new git call in init.

### Skip-and-report on push
**Source:** `PushResult::Success { skipped_* }` (`sync/mod.rs` L413-438), push classification (L2277-2291), main's report loops (L1170-1216), and `other_skips` (L1131-1134).
**Apply to:** the D-13 kept-override skip.

### Single render rule
**Source:** `template::should_render` (`src/template/mod.rs` L148-154).
**Apply to:** every new render site and the D-15 test table. Do not add a second rule.

## No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| Layered TOML deep-merge (`merge(base: &mut toml::Table, over: toml::Table)`) inside `src/manifest/mod.rs` | utility | transform | No config layering exists in the codebase. Use RESEARCH Pattern 1 `merge`/`load_layer` (probe-verified). |
| UTC `YYYYMMDDTHHMMSSZ` formatter | utility | transform | No date crate and no calendar code in the tree. Only the epoch-seconds helper `state.rs` L334-340 is close. Use RESEARCH "Don't Hand-Roll" exception (Hinnant `civil_from_days`). |
| Glob exclude matching | utility | transform | No glob usage in the tree yet. Use RESEARCH Pattern 6 with `glob` 0.3.4. |

## Metadata

**Analog search scope:** `src/{main.rs, manifest, template, sync/{mod,state,staging}.rs, sanitizer/{mod,entropy}.rs, cli/mod.rs}`, `tests/e2e_lifecycle.rs`, `templates/projects/{agents,generic}`, `template/`, `Cargo.toml`
**Files scanned:** 20 (targeted reads in the >2,000-line files `src/main.rs`, `src/sync/mod.rs`, `tests/e2e_lifecycle.rs`)
**Tracked-source gate:** all analog paths were confirmed with `git ls-files`. No `.gsd/` or other gitignored mirror paths are cited.
**Pattern extraction date:** 2026-12-11
