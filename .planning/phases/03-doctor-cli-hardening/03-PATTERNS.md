# Phase 3: Doctor & CLI Hardening - Pattern Map

**Mapped:** 2026-11-20
**Files analyzed:** 7 (1 new, 6 modified)
**Analogs found:** 7 / 7 (every analog below is git-tracked source; checked with `git ls-files`)

All line numbers are against branch `gsd/phase-03-doctor-cli-hardening` at the commit this file lands on.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `src/audit/ssh.rs` (NEW) | utility (pure parser) | transform | `src/sanitizer/mod.rs` (`Finding`, `check_secrets`, row tables, proptest) | role-match |
| `src/audit/mod.rs` | service (diagnostics) | request-response (git subprocess) | same file: `sync_state_tracking_status` + `git_exit_flag` (lines 356-393) | exact |
| `src/semantic/mod.rs` | service (HTTP client + gate) | request-response | `src/process.rs` `run_bounded_with_input` (137-147); same file `curl_config` (185-210) | role-match |
| `src/main.rs` | controller (CLI dispatcher) | request-response | same file: push skip → `EXIT_DRIFT` (1318-1326), pull conflicts → `EXIT_DRIFT` (1019-1021) | exact |
| `src/sync/mod.rs` | service (sync engine) | request-response | visibility change: same file `pub fn local_override_path` (4196-4205); plan 03-08: Gate 3 in `push_updates` (1805-1822) moved unchanged into `pub fn publish_bytes`, the `PushResult::Success` field pattern (161-185) for `skipped_changed`, and a new `pub enum AgentRules` replacing the agent-rules bool | exact |
| `src/cli/mod.rs` | config (clap argument definitions) | — | same file: `InitArgs.project_type` `value_parser = ["rust", "node", "polyglot", "generic"]` (66-69), copied for `DoctorArgs.format` by plan 03-09 | exact |
| `tests/e2e_lifecycle.rs` | test (e2e) | request-response (spawned binary) | `typesafe_stub_cli` (4564-4594), `test_doctor_critical_security_exit_code_2_and_negative_control` (272-326), `sync_cli_with_env` (1383-1411) | exact |
| `Cargo.toml` | config | — | existing `[dependencies]` entries; `deny.toml` licence allow list | exact |

## Pattern Assignments

### `src/audit/ssh.rs` (NEW — utility, transform)

**Analog:** `src/sanitizer/mod.rs` — a pure scanner over text whose result type never carries the matched value.

**Module wiring:** `src/audit/mod.rs` currently has no submodules; add `mod ssh;` (or `pub mod ssh;`) at the top, mirroring `src/sanitizer/mod.rs:1-2`:
```rust
pub mod entropy;
pub mod gitleaks;
```

**"Never hold the value" result type** (`src/sanitizer/mod.rs:13-21`) — copy this doc-comment contract for `SignerLineError` / the per-line error (D-09: file + 1-based line + kind, never key bytes):
```rust
/// One secret-scan hit: the rule that fired and the 1-based line it fired on.
///
/// It never holds the matched value, so a refusal built from it cannot leak the secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: String,
    pub line: usize,
}
```

**Core pattern:** the wire reader and tokenizer shapes are in RESEARCH.md Pattern 1 (`read_string` bounds-check-before-slice, `base64ct::Base64::decode_vec`, `TrailingBytes` / `TypeMismatch`). No existing wire-format reader exists in the codebase; RESEARCH.md is the source for that part.

**Unit-test table pattern** (`src/sanitizer/mod.rs:524-548`) — one row per OpenSSH ACCEPT/REJECT probe row:
```rust
let rows: &[(&str, &str)] = &[
    // Replaced: both boundaries hold.
    ("cd /home/alice now", "cd {{ user.home }} now"),
    ...
    // Untouched: a word char, `.word` or `-` neighbour blocks the match.
    ("/home/alice2", "/home/alice2"),
```

**proptest pattern** (`src/sync/merge.rs:479-509`, fully-qualified macro, no `use proptest::prelude::*`), with a negative control inside the property:
```rust
proptest::proptest! {
    #[test]
    fn test_relabel_prop(
        lines in proptest::collection::vec(
            proptest::strategy::Strategy::prop_filter(r"[^\n]{0,24}", "exact diffy marker line",
                |line: &String| !DIFFY_MARKERS.contains(&line.as_str())),
            0..=12,
        ),
        index in proptest::prelude::any::<proptest::sample::Index>(),
    ) {
        let text = format!("{}\n", lines.join("\n"));
        proptest::prop_assert_eq!(relabel_conflict_markers(&text), text.clone());
        // Negative control: an exact diffy marker line inserted anywhere is relabeled, ...
```
For D-10 "arbitrary input never panics": a property over `any::<String>()` / `proptest::collection::vec(any::<u8>(), ..)` that calls the parser and only asserts it returns; pair it with a property that a well-formed line built from random 32 bytes always parses (the positive control).

**Runtime-built fixtures, not pasted keys (D-10):** build the ed25519 blob as bytes `00 00 00 0b "ssh-ed25519" 00 00 00 20 <32 bytes>` and base64-encode with `base64ct::Base64::encode_string`. The repo's existing rule for runtime-built secret fixtures is `FixtureChars` (`tests/e2e_lifecycle.rs:5808-5832`, deterministic `TestRunner`); in a unit test a fixed byte array (e.g. `[7u8; 32]`) is enough.

---

### `src/audit/mod.rs` (service, request-response via git subprocess)

**Analog:** same file — the newest check in it already maps git exit codes correctly; the older checks are the anti-pattern this phase removes.

**Correct exit-code mapping to copy** (`src/audit/mod.rs:379-393`) — use for `rev-parse` (D-13), `config --get-all include.path` (exit 1 = unset, Pitfall 6) and `ls-files --stage` (D-12):
```rust
/// Runs `git <args>` in `repo_path` through the bounded runner and maps exit 0 to
/// `true` and exit 1 to `false`. Any other outcome is an error naming `label`.
fn git_exit_flag(repo_path: &Path, args: &[&str], label: &str) -> Result<bool, String> {
    let mut cmd = std::process::Command::new("git");
    cmd.current_dir(repo_path).args(args);
    let out = crate::process::run_bounded(cmd, label, crate::process::LOCAL_TIMEOUT)?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        code => Err(format!(
            "{label} exited with {code:?}: {}",
            crate::process::stderr_excerpt(&out)
        )),
    }
}
```
A sibling helper returning `Result<Option<String>, String>` (stdout on 0, `None` on 1, `Err` otherwise) fits include.path; `ls-files --stage` should treat any non-zero as `Err` → `CheckStatus::Fail` (D-12).

**Pure-verdict helper returning `CheckStatus`** (`src/audit/mod.rs:353-377`) — the shape for the hook-mode matrix (D-11, RESEARCH Pattern 4) and include comparison (D-14):
```rust
fn sync_state_tracking_status(repo_path: &Path) -> CheckStatus {
    let tracked = git_exit_flag(repo_path, &["ls-files", "--error-unmatch", "--", SYNC_STATE_PATH], "git ls-files --error-unmatch");
    ...
    match (tracked, ignored) {
        (Ok(true), Ok(true)) => CheckStatus::Warning(format!(
            "{SYNC_STATE_PATH} is tracked by git but ... (run 'git rm --cached {SYNC_STATE_PATH}', then commit)"
        )),
        (Err(e), _) | (_, Err(e)) => CheckStatus::Warning(format!(...)),
        _ => CheckStatus::Pass,
    }
}
```
Note: under D-12 the `Err` arm for a hook `ls-files` failure must be `CheckStatus::Fail`, not `Warning`. Make the hook verdict a pure `fn hook_mode_status(hook: &str, disk_exec: Option<bool>, index: Result<Option<&str>, String>) -> CheckStatus` (name is Claude's discretion) so the 8 rows of RESEARCH Pattern 4 are unit tests without git.

**Anti-pattern to replace** (`src/audit/mod.rs:134-142`, also 158-166, 222-233, 255-263, 290-301):
```rust
let gpg_format = crate::process::run_bounded(gpg_format_cmd, "git config gpg.format", crate::process::LOCAL_TIMEOUT)
.ok()
.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
.unwrap_or_default();
```
CONTEXT scopes the fix to the hook (D-12) and include/repo-detection (D-13, D-14) calls; the host gpg calls (134-166) and `core.hooksPath` (255-263) are not named by a decision — planner decides whether to touch them.

**`CheckStatus` enum to extend with `Info`** (`src/audit/mod.rs:5-12`); the serde attribute makes `Info(String)` serialise as `{"status":"Info","message":…}`:
```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", content = "message")]
pub enum CheckStatus {
    Pass,
    Warning(String),
    Fail(String),
    Critical(String),
}
```
Integration points:
- Optional tools → `Info`: `src/audit/mod.rs:71-94` (the `else { CheckStatus::Warning(format!("Optional tool '{tool}' not found")) }` arm at 91).
- allowed_signers: replace `contains("ssh-ed25519")` loop at `src/audit/mod.rs:96-130` with a call into `ssh.rs`; keep the `Critical` for missing/unreadable file (98, 124-127).
- Repo detection: `src/audit/mod.rs:199-209` (`repo_path.join(".git").exists()`) → `rev-parse --show-toplevel`, keep the `Fail(format!("{} is not a git repository", ...))` message and early return.
- Include: `src/audit/mod.rs:211-249`, drop the string match at 234-236.
- Hooks: `src/audit/mod.rs:278-340`; `hooks_dir = repo_path.join("scripts/hooks")` (279) must become toplevel-relative (Pitfall 7). Reuse the existing `#[cfg(unix)] use std::os::unix::fs::PermissionsExt; ... perms & 0o111 != 0` block (317-327) for the disk side of every hook, not just untracked ones.

**Test pattern** (`src/audit/mod.rs:395-430`) — construct `Auditor` directly with a temp `xdg_config` (fields are private, so in-module tests can):
```rust
let temp = tempdir().unwrap();
let auditor = Auditor {
    user_home: temp.path().to_path_buf(),
    xdg_config: temp.path().join(".config"),
};
let reports = auditor.audit_host();
let signers_report = reports.iter().find(|r| r.name == "Allowed SSH Signers file").expect("must check allowed signers");
```

---

### `src/semantic/mod.rs` (service, request-response)

**Analog:** `src/process.rs:131-147` (`run_bounded_with_input`) for the transport; same file for config/key handling.

**Transport to switch to** (`src/process.rs:131-147`):
```rust
/// [`run_bounded`] with `input` fed to the child's stdin, which is a pipe instead of the
/// null device; nothing else differs. ...
pub fn run_bounded_with_input(
    cmd: Command,
    label: &str,
    timeout: Duration,
    input: Vec<u8>,
) -> Result<RunOutput, String> {
```
Replace `src/semantic/mod.rs:134-162` (raw `Command::new("curl")…spawn()` + `stdin.write_all` + `wait_with_output`) with:
```rust
let mut cmd = Command::new("curl");
cmd.args(["-s", "--connect-timeout", "5", "--max-time", "15", "-X", "POST",
           "https://api.typesafe.ai/v1/systemone", "-H", "Content-Type: application/json",
           "--config", "-"]);
let output = crate::process::run_bounded_with_input(
    cmd, "curl TypeSafe", crate::process::NETWORK_TIMEOUT,
    curl_config(api_key, &req_json).into_bytes(),
)?;
```
Keep `--max-time 15` (CONTEXT discretion bullet). The label must not contain the key (process.rs:120-121: "Error messages name only the label, never the argv"). `prepare_command` (process.rs:98-108) scrubs only git-local vars, so `TYPESAFE_API_KEY` still reaches curl's environment as today; the key itself goes only on stdin via `curl_config` (`src/semantic/mod.rs:185-210`, keep unchanged).

**Error text must not echo the body** — current line `src/semantic/mod.rs:170`:
```rust
.map_err(|e| format!("Failed to parse TypeSafe response: {e}; body: {resp_str}"))?;
```
Replace with a message carrying only the parse error kind and body length.

**Verdict extraction to extend** (`src/semantic/mod.rs:172-182`) — today only `choice` is read; `probabilities` and `confidence` already exist on `Answer::Choice` (44-53):
```rust
if let Some(Answer::Choice { choice, .. }) = resp.answers.get("drift_classification") {
    match choice.as_str() {
        "benign_rephrase" => Ok(SemanticDriftVerdict::BenignRephrase),
        ...
```
Add the pure gate (`MIN_CONFIDENCE = 0.85`, `MIN_MARGIN = 0.20`, `authorize_benign(...)`) as in RESEARCH Pattern 5. Either carry confidence/probabilities on `SemanticDriftVerdict::BenignRephrase` or apply the gate inside `evaluate_drift` and return `Uncertain(reason)`/an `Err` — planner's call; the main.rs match (1100-1146) must change with it.

**Test pattern** (`src/semantic/mod.rs:310-335`) — inline JSON deserialised then asserted; extend with one row per gate branch (benign 0.90 / margin 0.30 → Ok; 0.84 → Err; margin 0.19 → Err; non-finite; missing runner-up; non-benign choice):
```rust
let json = r#"{ "model": "jev-1.13.0", "answers": { "drift_classification": {
    "type": "choice", "choice": "benign_rephrase",
    "probabilities": { "benign_rephrase": 0.92, "policy_shift": 0.08 },
    "confidence": 0.89 } } }"#;
let resp: SystemOneResponse = serde_json::from_str(json).expect("deserialize");
```
The existing `test_curl_config_round_trips_through_curl` (`src/semantic/mod.rs:216-275`, loopback `TcpListener`) is the analog if a unit-level transport test is wanted.

---

### `src/main.rs` (controller, request-response)

**Analog:** same file.

**Exit constants** (`src/main.rs:16-19`) — the only allowed exit values (D-01):
```rust
/// Exit code for drift, conflicts or skipped files.
const EXIT_DRIFT: i32 = 1;
/// Exit code for hard failures (I/O, state, remote).
const EXIT_HARD_FAILURE: i32 = 2;
```
Bare literals to replace: `src/main.rs:63`, `65`, `133`, `141` (doctor), `1097`, `1110` (TypeSafe), `1335` (`PushResult::SecretBlocked`). Verified with `rg -n "exit\(" src/main.rs`; no `process::exit` exists outside `src/main.rs`.

**Doctor exit mapping** — today duplicated in the JSON branch (`src/main.rs:36-46`, `62-67`) and text branch (`126-147`):
```rust
let has_critical = host_reports.iter().any(|r| r.is_critical()) || repo_reports.as_ref().map(|(_, reps)| reps.iter().any(|r| r.is_critical())).unwrap_or(false);
let has_failures = host_reports.iter().any(|r| r.is_fail()) || ...;
...
if has_critical { std::process::exit(2); } else if has_failures { std::process::exit(1); }
```
Replace both with one pure `fn doctor_exit_code(reports) -> Option<i32>` (RESEARCH Pattern 2) called from both branches, unit-tested in the existing `#[cfg(test)] mod tests` at `src/main.rs:1889-1928` (which already tests the pure helper `first_ude_templates` with temp dirs — the in-file analog). Also: `serde_json::to_string_pretty(&json_data).unwrap()` at line 61 panics with exit 101 (Pitfall 9). The two `match &r.status` printers (76-98, 104-122) each need an `Info` arm (exhaustive match).

**Skip-and-exit-1 pattern to reuse for TypeSafe fail-closed** (`src/main.rs:1318-1326`):
```rust
// Published what was eligible; skipped files still need the
// developer (D-10, D-17).
if !skipped_conflicts.is_empty()
    || !skipped_merged.is_empty()
    || !skipped_boundary.is_empty()
    || !skipped_templates.is_empty()
{
    std::process::exit(EXIT_DRIFT);
}
```
Per RESEARCH F1 the fail-closed result flows through this: `allow_agent_rules` stays `false` → `push_updates` puts `.agents/AGENTS.md` in `skipped_boundary` → exit 1. Print the TypeSafe reason with `eprintln!` (today `println!` at 1140-1144).

**TypeSafe call site to rework** (`src/main.rs:1052-1148`): gate at 1079-1084 (`linked.is_ok() && candidate_rules.exists() && ... && local_txt != up_txt`) changes to a publish-candidate check (F1, D-20); local pre-scan at 1085-1098 is the template for the upstream scan (D-19):
```rust
let pre_sanitizer = sanitizer::Sanitizer::new();
if let sanitizer::SanitizationResult::SecretDetected { reason, .. } = pre_sanitizer.check_secrets(&local_txt) {
    eprintln!("  {} Security Gate: Secret detected in {} before API transmission: {}", "✗".red(), candidate_rules.display(), reason);
    std::process::exit(1);   // -> EXIT_DRIFT
}
```
`reason` comes from `Finding::reason()` and never holds the value (sanitizer/mod.rs:13-21, 210-217). Local-only check: `sanitizer::Sanitizer::is_local_only_path(path, true)` (sanitizer/mod.rs:300-340; must pass `true`, F4) or the main.rs `push_boundary(path)` (`src/main.rs:1370-1388`) returning `PushBoundary::Never` (equivalent; note `.agents/AGENTS.md` itself classifies as `ForceOnly`, so this check only bites for other paths or a future rule change — the Overridden check via `check_for_override` is the one that fires for AGENTS.md).

**`ude sync status` exit (D-05):** the per-file `match s.status` loop runs `src/main.rs:801-915` and ends with no exit call. Copy the pull pattern (`src/main.rs:1019-1021`):
```rust
if !report.conflicts.is_empty() {
    std::process::exit(EXIT_DRIFT);
}
```
i.e. collect a `needs_attention` flag over the loop using a pure `fn status_needs_attention(&sync::SyncStatus) -> bool` (variant list in RESEARCH Pattern 2) and exit `EXIT_DRIFT` after it. Note: `for s in states` consumes `states`; compute the flag before or inside the loop.

---

### `src/sync/mod.rs` (visibility change; plan 03-08 adds AgentRules and moves Gate 3 into publish_bytes)

**Plan 03-08 (review round 1):** add `pub enum AgentRules { Withheld, Forced, Authorised { sha256 } }` with `authorise`, `allows_edit`, `allows_deletion`, `permits_bytes` (digest via the existing `sha2` dependency); move the Gate 3 block of `push_updates` (`src/sync/mod.rs:1805-1822`, parameterize_paths plus the existing template's line endings) unchanged into `pub fn publish_bytes`, called by `push_updates` and by the main.rs TypeSafe block; add `skipped_changed: Vec<PathBuf>` to `PushResult::Success` beside the other skip lists (161-185).

The original visibility change:

**Analog:** `pub fn local_override_path` directly above it (`src/sync/mod.rs:4194-4205`).

Target (`src/sync/mod.rs:4207-4216`):
```rust
fn check_for_override(local_root: &Path, rel: &Path) -> bool {
    // Check .local extension (e.g. mise.local.toml, AGENTS.local.md)
    if local_root.join(local_override_path(rel)).exists() {
        return true;
    }
    // Check .ude/overrides/ folder
    let override_dir_variant = local_root.join(".ude/overrides").join(rel);
    override_dir_variant.exists()
}
```
Make it `pub` with a `///` doc line (Rust rule: `///` on public items), as `local_override_path` has. Existing internal caller at `src/sync/mod.rs:931` is unaffected. `refuse_symlink_under` (`src/sync/mod.rs:3964`) is already `pub` and stays as the guard.

---

### `src/cli/mod.rs` (config, plan 03-09)

**Analog:** `InitArgs.project_type` (`src/cli/mod.rs:66-69`), which restricts its values with `value_parser = ["rust", "node", "polyglot", "generic"]`. Plan 03-09 gives `DoctorArgs.format` (`src/cli/mod.rs:51-53`) `value_parser = ["text", "json"]` beside its `default_value = "text"`; clap then rejects any other value with exit 2.

---

### `tests/e2e_lifecycle.rs` (test, e2e)

**Analogs:** `typesafe_stub_cli` (4560-4594), the doctor host test (272-326), `sync_cli_with_env` (1383-1411), `outputs` (1414-1421).

**Fake TypeSafe endpoint to extend** (`tests/e2e_lifecycle.rs:4560-4594`):
```rust
/// A `ude` runner whose TypeSafe check is on, with a fake key, and whose `curl` is a
/// stub that saves the request body to the returned log and fails, so nothing leaves
/// the machine.
#[cfg(unix)]
fn typesafe_stub_cli(root: &Path) -> (impl Fn(&Path, &[&str]) -> Output, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let stub_dir = root.join("stub_bin");
    fs::create_dir_all(&stub_dir).unwrap();
    let log = root.join("curl_request.json");
    let argv = root.join("curl_argv.txt");
    let curl = stub_dir.join("curl");
    fs::write(&curl, format!(
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\ncat > '{}'\nexit 1\n",
        argv.display(), log.display()
    )).unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", stub_dir.display(), std::env::var("PATH").unwrap_or_default());
    let ude = sync_cli_with_env(root, vec![
        ("PATH".to_string(), path),
        ("TYPESAFE_API_KEY".to_string(), "stub-key".to_string()),
    ]);
    (ude, log)
}
```
For D-21: add a variant that takes a canned response (or an exit code such as 28 for the timeout row), appends one line per invocation to a counter file (`echo x >> '<count>'`), and `cat`s the response file instead of `exit 1`. "Zero requests" = counter file absent; the benign 0.90/0.30 row (counter = 1, AGENTS.md published) is the positive control. Keep the existing two callers (4598, 4627) working: either keep `typesafe_stub_cli` as-is and add a sibling, or default the new parameters to today's behaviour.

**Negative-control style to copy** (`tests/e2e_lifecycle.rs:4615-4621`, `4635-4640`):
```rust
// Negative control: the same text as a regular file reaches the stub.
fs::remove_file(&agents).unwrap();
fs::write(&agents, "PRIVATE_PROSE_MARKER\n").unwrap();
let push = ude(&project, &["sync", "push"]);
let sent = fs::read_to_string(&log).unwrap_or_default();
assert!(sent.contains("PRIVATE_PROSE_MARKER"), "{}", outputs(&push));
```
```rust
// Negative control: the stub really ran, so an empty argv cannot pass by accident.
let argv = fs::read_to_string(&argv_log).expect("curl stub was not invoked");
```
Push fixture setup to reuse: `project_with_local_templates(temp.path(), "project")` (3382), `reinit_rust(&ude, &project)` (3389), `append_to(&project.join(".agents/AGENTS.md"), "...")` (3631).

**Doctor e2e isolation pattern** (`tests/e2e_lifecycle.rs:272-326`) — `HOME`, `XDG_CONFIG_HOME`, `GIT_CONFIG_GLOBAL` on the spawned command, git config via `run_checked(scrubbed_git(...))`:
```rust
let doctor_fixed = ude_command(bin)
    .args(["doctor", "--host"])
    .env("HOME", fake_home.path())
    .env("XDG_CONFIG_HOME", &config_dir)
    .env("GIT_CONFIG_GLOBAL", &home_gitconfig)
    .output()
    .expect("ude doctor execution");
```
Must change (RESEARCH F5): the "valid" fixture at line 297 `"alice@example.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI...\n"` is truncated and becomes Critical under CLI-01; build it from bytes. The e2e crate cannot import the binary's modules (see comment at lines 5-6), so a small base64 encode helper or a dev-dependency on `base64ct` is needed in the test file. Also review `test_doctor_reports_tracked_per_machine_state_with_remedy` (4249) and `test_cli_project_init_and_doctor_host_flags` (240-269), whose exit assertions encode the old contract (Pitfall 10), and any `sync status` test asserting exit 0 on drift (D-05).

**Hermetic runner** (`tests/e2e_lifecycle.rs:31-39`, `1383-1411`): every new run goes through `ude_command` / `sync_cli_with_env`, which already drop `TYPESAFE_API_KEY`, set `GIT_CEILING_DIRECTORIES`, scrub `FIXTURE_GIT_LOCAL_ENV_VARS`, and point `HOME`/`XDG_*`/`GIT_CONFIG_GLOBAL` at the temp root. For worktree/subdirectory doctor tests (D-15) create repos with `scrubbed_git(dir, &global)` (44-57) + `run_checked` (71-83).

**Table-driven e2e loop** (`tests/e2e_lifecycle.rs:5182-5197`) — the shape for the D-06 exit-contract table; assert code and stderr text with the row label in the message:
```rust
for (flags, created) in [
    (vec!["--mempalace=false", "--graphify=false"], false),
    (vec![], true),
] {
    let project = project_with_local_templates(temp.path(), &format!("p{created}"));
    ...
    let init = ude(&project, &args);
    assert_eq!(init.status.code(), Some(0), "{args:?}: {}", outputs(&init));
```

---

### `Cargo.toml` (config)

**Analog:** the existing `[dependencies]` block (`Cargo.toml:9-23`), e.g. `process-wrap = { version = "=10.0.1", default-features = false, features = [...] }`.

Add `base64ct = { version = "1.8", features = ["alloc"] }` (RESEARCH Standard Stack). `Cargo.lock` and `deny.toml` are tracked; run `mise run supply-chain` (cargo-deny) after adding. If the e2e test needs it for fixtures, it is already reachable from `tests/` as a normal dependency.

## Shared Patterns

### Bounded subprocess calls
**Source:** `src/process.rs:110-147` (`run_bounded`, `run_bounded_with_input`), constants `LOCAL_TIMEOUT` / `NETWORK_TIMEOUT` (`src/process.rs:11-15`)
**Apply to:** every git call in `src/audit/mod.rs`, the curl call in `src/semantic/mod.rs`
```rust
let out = crate::process::run_bounded(cmd, label, crate::process::LOCAL_TIMEOUT)?;
match out.status.code() { Some(0) => ..., Some(1) => ..., code => Err(format!("{label} exited with {code:?}: {}", crate::process::stderr_excerpt(&out))) }
```

### Messages that never carry the sensitive value
**Source:** `src/sanitizer/mod.rs:13-21` (`Finding`), `src/main.rs:1088-1096` (rule + file in refusal)
**Apply to:** signer-line errors (file + line + kind, D-09), upstream-secret skip (template path, D-19), TypeSafe errors (no response body, no key)

### Exit-code contract
**Source:** `src/main.rs:16-19` constants; skip collection `src/main.rs:1318-1326`
**Apply to:** doctor, sync status, sync push TypeSafe path, `SecretBlocked` arm

### Negative controls in tests
**Source:** `tests/e2e_lifecycle.rs:4615-4621`, `4635-4640`; `src/sync/merge.rs:487-500` (inside proptest)
**Apply to:** every new guard test (CONTEXT "Specific Ideas"): a known-positive row that must still trip, asserting on the failure text.

### Unit tests live in-module
**Source:** `#[cfg(test)] mod tests { use super::*; ... }` at `src/audit/mod.rs:395`, `src/semantic/mod.rs:212`, `src/main.rs:1889`
**Apply to:** `src/audit/ssh.rs` gets its own `mod tests`; pure helpers added to `audit`, `semantic`, `main` are tested in those modules.

## No Analog Found

| File / part | Role | Data Flow | Reason |
|------|------|-----------|--------|
| `src/audit/ssh.rs` wire reader + quote-aware tokenizer | utility | transform | No length-prefixed binary reader or quoted-field tokenizer exists in the codebase; use RESEARCH.md Pattern 1 and its OpenSSH probe table |
| git include resolution (`--show-origin -z --type=path`, worktree main-checkout rule) | service | request-response | No existing code parses `--show-origin` or NUL-separated git output; use RESEARCH.md Pattern 3 and Finding F2 |

## Metadata

**Analog search scope:** `src/` (all modules), `tests/e2e_lifecycle.rs`, `Cargo.toml`
**Files scanned:** 9 (`src/audit/mod.rs`, `src/semantic/mod.rs`, `src/main.rs`, `src/process.rs`, `src/sanitizer/mod.rs`, `src/sync/mod.rs`, `src/sync/merge.rs`, `tests/e2e_lifecycle.rs`, `Cargo.toml`), read in bounded ranges
**Graph:** `graphify-out/graph.json` is absent in this worktree, so search used `rg`
**Pattern extraction date:** 2026-11-20
