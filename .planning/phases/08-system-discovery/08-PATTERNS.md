# Phase 08: System discovery - Pattern Map

**Mapped:** 2026-12-24
**Files analyzed:** 19 (18 new or modified, 1 expected to stay unchanged)
**Analogs found:** 18 / 18 (11 exact or in-place, 7 role-match or partial)

Excerpts were copied from live source on `workspace/denniyahh` at `f58dc0c`. Module layout and new names follow the 08-RESEARCH.md proposal and are suggestions. `src/scan/`, `src/records/live.rs` and `tests/phase08_properties.rs` do not exist yet.

## Constraints the Planner Must Resolve

These come from the live source and affect how the patterns below can be copied.

1. **`records` is private to itself.** Every item in `model.rs` and `report.rs` is `pub(super)`, so `src/scan/` cannot name them. `src/records/mod.rs` needs a `pub(crate)` facade, or the live types need wider visibility.
2. **There is no single-capture entry point.** `project_capture` and `canonicalize` are private to `model.rs` (lines 256 and 336). The only caller-visible path is `compare_captures`, which takes two captures. A scan has one, so `model.rs` needs a small function that checks the contract, projects and canonicalizes one `RawCapture`.
3. **Projected records are not readable.** `CheckedRecord` and `ProjectedCapture` (lines 228-240) are private. The scan report must render from the projection, so expose safe rows from it and do not render parser output.
4. **Path-included files cannot use `crate::`.** The property test compiles `model.rs` and `report.rs` by path. The same applies to `live.rs`, `scan/parse.rs` and `scan/report.rs` if phase 08 properties include them. `super::` is the test crate root there, so each `super::name` must exist in both parents. Pass the sanitizer in as a closure.
5. **`src/records/mod.rs` compiles only under `#[cfg(test)]` today.** Removing that from `src/main.rs` line 7 also compiles `mod fixtures;` and `inspect_fixture`. Move the gate onto those items.
6. **The proposed end-to-end filter already matches a test.** `test(scan_)` matches `test_scan_failure_is_not_reported_as_a_state_file_error` (`tests/e2e_lifecycle.rs` line 10541), a sync test. `--no-tests=fail` would pass with no phase 08 tests. Use a unique prefix such as `test_scan_cli_` and filter `test(scan_cli_)`.
7. **No workflow runs the end-to-end tests.** The only cargo test steps in `.github/workflows/` are the two in `property-tests.yml`. New `scan::` and `scan_cli_` tests need their own steps to run in CI.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `src/process.rs` (modify) | utility | streaming | itself: `run_bounded_with_input`, `spawn_reader` | exact (in place) |
| `src/records/model.rs` (modify) | model | transform | itself | exact (in place) |
| `src/records/live.rs` (new) | model | transform | `src/taxonomy/identity.rs`, `src/records/model.rs` | role-match |
| `src/records/mod.rs` (modify) | service | transform | itself: `inspect_fixture` | exact (in place) |
| `src/records/report.rs` (expected unchanged) | component | transform | — | — |
| `src/scan/mod.rs` (new) | service | batch | `src/profiles/mod.rs`, `src/taxonomy/mod.rs` | role-match |
| `src/scan/env.rs` (new) | config | request-response | `src/template/mod.rs` `ContextRoots` | role-match |
| `src/scan/parse.rs` (new) | utility | transform | `src/audit/ssh.rs`, `src/profiles/input.rs` | role-match |
| `src/scan/process_collectors.rs` (new) | service | batch | `src/semantic/mod.rs` lines 257-297 | partial |
| `src/scan/fs_collectors.rs` (new) | service | file-I/O | `src/profiles/input.rs` `read_declaration` | partial |
| `src/scan/report.rs` (new) | component | transform | `src/taxonomy/mod.rs` `render`, `src/records/report.rs` | exact |
| `src/scan/isolation.rs` (new, test only) | test | batch | `src/process.rs` tests, `tests/e2e_lifecycle.rs` stubs | role-match |
| `src/cli/mod.rs` (modify) | route | request-response | itself: `TaxonomyAction`, `ProfilesAction` | exact (in place) |
| `src/main.rs` (modify) | route | request-response | itself: `Profiles` and `Taxonomy` arms | exact (in place) |
| `tests/phase08_properties.rs` (new) | test | transform | `tests/phase07_properties.rs` | exact |
| `tests/e2e_lifecycle.rs` (modify) | test | request-response | itself: `taxonomy_command`, stub helpers | exact (in place) |
| `.github/workflows/property-tests.yml` (modify) | config | batch | itself: the Phase 7 fixture step | exact (in place) |
| `docs/host-probes.md` (modify) | config (docs) | — | itself | exact (in place) |
| `docs/SPECIFICATION.md` (modify) | config (docs) | — | itself: section 2.1 | exact (in place) |

No dependency change is needed in `Cargo.toml`.

## Pattern Assignments

### `src/process.rs` (utility, streaming)

**Analog:** the existing entry points in the same file.

**Entry point pattern** (lines 137-147). Each public runner prepares the command, then calls the shared `spawn_prepared`. Add the capped runner the same way and leave the three existing signatures alone.
```rust
pub fn run_bounded_with_input(
    cmd: Command,
    label: &str,
    timeout: Duration,
    input: Vec<u8>,
) -> Result<RunOutput, String> {
    let mut cmd = cmd;
    prepare_command(&mut cmd);
    cmd.stdin(Stdio::piped());
    spawn_prepared(cmd, label, timeout, Some(input))
}
```

**Reader to cap** (lines 247-256). This is unbounded today. Take `limit + 1` bytes for the new path only and return whether the cap was passed.
```rust
/// Reads `pipe` to EOF on a new thread and returns everything it read.
fn spawn_reader<R: Read + Send + 'static>(pipe: Option<R>) -> JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    })
}
```

**Untyped timeout error** (lines 201-207). The text names git and gh, and existing tests assert on its wording. Give the new path a typed error and do not reword this.
```rust
Ok(None) if Instant::now() >= deadline => {
    terminate(child.as_mut(), readers);
    return Err(format!(
        "{label} timed out after {secs:.1}s and was terminated (UDE runs git/gh non-interactively: cache your credentials or load your SSH key into ssh-agent)",
        secs = timeout.as_secs_f64()
    ));
}
```

**Things to preserve:**
- `finish_after_exit` and `terminate` (lines 258-293) handle descendants that hold the pipes open. Reuse them.
- `prepare_command` (lines 100-110) sets three variables after the caller's `env_clear()`. They are harmless, but the child environment is not literally only what the collector passed.
- Do not use `stderr_excerpt` for scan output (D-06).

**Test pattern:** `test_drains_large_output` (lines 596-615) for the cap and `test_timeout_kills_group` (lines 558-594) for the timeout. Both end with a negative control. Copy that shape, with the over-limit case also exiting 0.
```rust
#[test]
#[cfg(unix)]
fn test_drains_large_output() {
    const MIB: usize = 1_048_576;
    let cmd = sh(
        "head -c 1048576 /dev/zero; head -c 1048576 /dev/zero >&2",
        &[],
    );
    let out = run_bounded(cmd, LABEL, Duration::from_secs(10)).expect("large output drains");
    assert!(out.status.success());
    assert_eq!(out.stdout.len(), MIB, "stdout length");
    assert_eq!(out.stderr.len(), MIB, "stderr length");

    // Negative control: a silent child returns empty buffers and its real status.
    let out = run_bounded(sh("true", &[]), LABEL, Duration::from_secs(10))
        .expect("silent child runs");
    assert!(out.status.success());
    assert!(out.stdout.is_empty(), "stdout not empty: {:?}", out.stdout);
    assert!(out.stderr.is_empty(), "stderr not empty: {:?}", out.stderr);
}
```

---

### `src/records/model.rs` (model, transform)

**Analog:** itself. Research prototyped a `Schema` type parameter that defaults to the fixture vocabulary, and the Phase 07 tests passed unchanged.

**Contract check to generalize** (lines 219-226). It compares with the global constant. The live path must compare with its own contract.
```rust
impl Contract {
    fn incompatible_axes(self) -> ContractAxes {
        ContractAxes {
            representation: self.representation_version != CURRENT_CONTRACT.representation_version,
            normalization: self.normalization_version != CURRENT_CONTRACT.normalization_version,
        }
    }
}
```

**Coverage downgrade to reuse** (lines 272-281). Unsafe names become `Unresolved` and lower `Complete` to `Partial`.
```rust
IdentityEvidence::Unresolved { scope, .. } => {
    let status = coverage
        .entry(*scope)
        .or_insert(CoverageStatus::Unavailable);
    if *status == CoverageStatus::Complete {
        *status = CoverageStatus::Partial;
    }
    diagnostics.push(DiagnosticCode::UnresolvedIdentity(*scope));
    None
}
```

**Duplicate and unknown handling** (lines 298-315). One duplicate key rejects the whole capture, and an unknown revision leaves the record out.
```rust
    if !approved_keys.insert(key) {
        return Err(RecordError::DuplicateInstallation);
    }
    let revision = match installation.revision {
        RevisionEvidence::Observed(revision) => Some(revision),
        RevisionEvidence::KnownAbsent => None,
        RevisionEvidence::Unknown => {
            unknown_revisions.insert(key);
            diagnostics.push(DiagnosticCode::UnknownRevision(key));
            continue;
        }
    };
    records.push(CheckedRecord {
        key,
        revision,
        steps: installation.steps.clone(),
    });
}
```

**Canonical bytes to reuse** (lines 336-349). Sort by key, serialize compactly, hash the bytes.
```rust
fn canonicalize(input: &ProjectedCapture) -> Result<CanonicalCapture, RecordError> {
    let mut records: Vec<_> = input.records.iter().collect();
    records.sort_unstable_by_key(|record| record.key);
    let payload = CanonicalPayload {
        representation_version: input.contract.representation_version,
        normalization_version: input.contract.normalization_version,
        records,
    };
    let bytes = serde_json::to_vec(&payload).map_err(|_| RecordError::EncodeFailed)?;
    Ok(CanonicalCapture {
        digest: Sha256::digest(&bytes).into(),
        bytes,
    })
}
```

**Pinned tests that must not change:** `src/records/tests/comparison.rs` lines 52-90 (record order) and 93-96 (single record).

---

### `src/records/live.rs` (model, transform)

**Analog for identity:** `src/taxonomy/identity.rs`

**Private-field identifier with one checked constructor** (lines 9-13 and 144-148). Copy the shape. Do not reuse `safe_token`, which allows only `._-` and would reject valid Homebrew and systemd names.
```rust
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct ComponentId {
    class: &'static str,
    name: String,
}
```
```rust
fn checked_id(raw: &str) -> Result<&str, &'static str> {
    safe_token(raw)
        .then_some(raw)
        .ok_or("taxonomy.invalid-identity")
}
```

**Existing character check to model `SafeId` on:** `src/taxonomy/classification.rs` lines 226-232.
```rust
pub(super) fn safe_token(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().any(|byte| byte.is_ascii_alphanumeric())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}
```

**Length bound:** `src/profiles/input.rs` lines 199-209 checks length and characters together.

**Analog for the contract:** `src/records/model.rs` lines 12-15. Declare version 2 the same way, in the live schema.
```rust
pub(super) const CURRENT_CONTRACT: Contract = Contract {
    representation_version: 1,
    normalization_version: 1,
};
```

**Class names:** reuse the strings in `src/taxonomy/classification.rs` lines 195-224, including `unclassified` for a kind with no rule. The table is private to `taxonomy`.

**Key fields:** `src/records/model.rs` lines 65-72 and the `From` conversion to a coverage key at lines 124-132.

---

### `src/records/mod.rs` (service, transform)

**Analog:** itself.

**Screen injected as a closure** (lines 25-31). This keeps `crate::sanitizer` out of path-included files. Use the same shape to build a `SafeId`.
```rust
let comparison = compare_captures(before, after)?;
let sanitizer = Sanitizer::new();
let retained = retain_artifacts(&after.artifacts, retention, &|bytes, path| {
    sanitizer.scan_bytes(bytes, path).is_none()
})?;
sink.extend(retained.artifacts);
let export = select_export(&comparison, &retained.decisions, export);
```

**Gate to move:** `src/main.rs` lines 7-8 become an ungated `mod records;`, with `#[cfg(test)]` on `mod fixtures;`, `FixtureRun`, `inspect_fixture` and their imports. Allow `dead_code` only where retention and export items stay unused.

---

### `src/scan/mod.rs` (service, batch)

**Analog:** `src/profiles/mod.rs`

**Entry point** (lines 13-32, 71-75). Validate input first, build one report, render it, then write once. Errors are fixed codes.
```rust
pub(crate) fn run(action: ProfilesAction) -> Result<(), &'static str> {
    let rendered = match action {
        ProfilesAction::Resolve {
            input,
            profile,
            revision,
            format,
        } => {
            let revision = RevisionRef {
                profile_id: profile,
                revision_id: revision,
            };
            revision.validate()?;
            let catalog = Catalog::new(input::read_declaration(&input)?)?;
            let report = resolve_revision(&catalog, &revision)?;
            match format {
                ProfilesFormat::Text => render_text(&report),
                ProfilesFormat::Json => render_json(&report)?,
            }
        }
```
```rust
    io::stdout()
        .lock()
        .write_all(rendered.as_bytes())
        .map_err(|_| "profiles.output-error")
}
```

**Injected writer:** `src/taxonomy/mod.rs` lines 187-200. The scan version should take the environment and the writer as arguments.
```rust
fn write_report(
    batches: impl IntoIterator<Item = Batch>,
    format: TaxonomyFormat,
    mut writer: impl io::Write,
) -> Result<(), &'static str> {
    let output = render(batches, format)?;
    writer
        .write_all(output.as_bytes())
        .map_err(|_| "taxonomy.write-failed")
}

pub(crate) fn run_demo(format: TaxonomyFormat) -> Result<(), &'static str> {
    write_report(fixtures::batches(), format, io::stdout().lock())
}
```

**No analog for concurrency.** Production code has no `thread::scope` or `recv_timeout` use. Take that design from 08-RESEARCH.md. A scoped thread is joined at scope exit, so it cannot be abandoned if a filesystem read stalls. Pitfall 7 needs a detached `thread::spawn` and a channel for those collectors, as `src/process.rs` does for its readers.

---

### `src/scan/env.rs` (config, request-response)

**Analog:** `src/template/mod.rs` `ContextRoots` (lines 39-72). `from_host` reads the host once and tests build the struct directly.
```rust
pub struct ContextRoots {
    pub home: String,
    pub xdg_config: String,
    pub xdg_data: String,
}

impl ContextRoots {
    /// The host's home, XDG config and XDG data directories (`BaseDirs`), with a
    /// `HOME` / `USERPROFILE` / `.` fallback for the home when none is found.
    pub fn from_host() -> Self {
        let base_dirs = BaseDirs::new();
        let home = base_dirs
            .as_ref()
            .map(|b| b.home_dir().to_string_lossy().to_string())
            .unwrap_or_else(|| {
                std::env::var("HOME")
                    .or_else(|_| std::env::var("USERPROFILE"))
                    .unwrap_or_else(|_| ".".to_string())
            });
        let xdg_config = base_dirs
            .as_ref()
            .map(|b| b.config_dir().to_string_lossy().to_string())
            .unwrap_or_else(|| format!("{home}/.config"));
        let xdg_data = base_dirs
            .as_ref()
            .map(|b| b.data_dir().to_string_lossy().to_string())
            .unwrap_or_else(|| format!("{home}/.local/share"));
        Self {
            home,
            xdg_config,
            xdg_data,
        }
    }
}
```

**Test construction:** `src/init.rs` lines 835-839.
```rust
let fixture_roots = template::ContextRoots {
    home: temp.path().join("home").to_string_lossy().into_owned(),
    xdg_config: temp.path().join("config").to_string_lossy().into_owned(),
    xdg_data: temp.path().join("data").to_string_lossy().into_owned(),
};
```

**Differences:** keep `PathBuf` values instead of lossy strings. The `.` fallback for a missing home is unsafe here. Treat it as unknown.

---

### `src/scan/parse.rs` (utility, transform)

**Analog:** `src/audit/ssh.rs`

**Typed reason with no input bytes** (lines 6-8 and 42-49). Use the same rule for coverage reasons.
```rust
/// A malformed signer line's error kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignerLineError {
    /// The line has no principal that can match.
    NoPrincipal,
```
```rust
/// The line number and error kind of a malformed signer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineIssue {
    /// The 1-based line number in the original file.
    pub line: usize,
    /// The error kind, without any input bytes.
    pub error: SignerLineError,
}
```

**Signature:** pure functions over bytes, such as `pub fn audit_allowed_signers(content: &[u8]) -> SignersAudit` (line 265).

**JSON pattern:** `src/profiles/input.rs` lines 226-227 maps any serde error to a fixed code, so input text never reaches the message.
```rust
let NamedObject(declaration): NamedObject<Declaration> =
    serde_json::from_slice(&bytes).map_err(|_| INVALID_INPUT)?;
```

**Difference:** do not copy `deny_unknown_fields`. Provider JSON carries many extra fields. Declare only the approved ones and let serde ignore the rest.

**Property pattern:** `src/audit/ssh.rs` lines 593-606 feeds arbitrary bytes and checks that nothing panics.
```rust
proptest::proptest! {
    #[test]
    fn prop_parse_signer_line_never_panics(
        text in "(?s:.{0,512})",
        bytes in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..=256),
    ) {
        let _ = parse_signer_line(text.as_bytes());
        let _ = audit_allowed_signers(text.as_bytes());
        let _ = parse_signer_line(&bytes);
        let _ = audit_allowed_signers(&bytes);
        let arbitrary_blob = signer("ssh-ed25519", &bytes);
        let _ = parse_signer_line(arbitrary_blob.as_bytes());
        let _ = audit_allowed_signers(arbitrary_blob.as_bytes());
    }
```

---

### `src/scan/process_collectors.rs` (service, batch)

**Analog:** `src/semantic/mod.rs` (lines 279-296). It shows a bounded call, a check of the exit status, a separate check of the output, and only then parsing.
```rust
let output = crate::process::run_bounded_with_input(
    curl,
    "curl TypeSafe",
    crate::process::NETWORK_TIMEOUT,
    curl_config(api_key, &req_json).into_bytes(),
)
.map_err(|error| format!("TypeSafe request could not run: {error}"))?;

if !output.status.success() {
    return Err(match output.status.code() {
        Some(28) => "TypeSafe request timed out (curl exit 28)".to_string(),
        Some(code) => format!("TypeSafe request failed (curl exit {code})"),
        None => "TypeSafe request failed (no curl exit code)".to_string(),
    });
}
check_http_status(&output.stderr)?;
let response = parse_response(&output.stdout)?;
verdict_from_response(&response)
```

**Cleared environment:** `src/template/mod.rs` lines 840-845 (test code).
```rust
/// A command whose environment holds only `PATH=/usr/bin:/bin`.
fn scrubbed_command(program: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new(program);
    cmd.env_clear().env("PATH", "/usr/bin:/bin");
    cmd
}
```

**Differences:** also set the working directory to `/`, pass the resolved path of the program instead of a bare name, and check truncation before parsing. `which::which` in `src/audit/mod.rs` line 99 shows PATH lookup only. The shim filter is new work.

---

### `src/scan/fs_collectors.rs` (service, file-I/O)

**Analog:** `src/profiles/input.rs` `read_declaration` (lines 211-225). It checks for a regular file before and after opening, and caps the read.
```rust
pub(super) fn read_declaration(path: &Path) -> Result<Declaration, &'static str> {
    if !fs::metadata(path).map_err(|_| INVALID_INPUT)?.is_file() {
        return Err(INVALID_INPUT);
    }
    let file = File::open(path).map_err(|_| INVALID_INPUT)?;
    if !file.metadata().map_err(|_| INVALID_INPUT)?.is_file() {
        return Err(INVALID_INPUT);
    }
    let mut bytes = Vec::new();
    file.take(INPUT_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| INVALID_INPUT)?;
    if bytes.len() as u64 > INPUT_LIMIT {
        return Err("profiles.input-too-large");
    }
```

**Change for this phase:** line 212 uses `fs::metadata`, which follows links. Use `fs::symlink_metadata` as in `src/init.rs` line 631.
```rust
if !fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file()) {
    continue;
}
```

**Errors:** map `ErrorKind::NotFound` and `ErrorKind::PermissionDenied` to different coverage reasons. The analog collapses both.

**Walk:** existing `walkdir` uses are test helpers that call `unwrap` on each entry (`src/init.rs` lines 786-802). Only the `strip_prefix` and `sort_by_file_name` steps carry over. Depth, links, pruning and the entry limit come from 08-RESEARCH.md.

---

### `src/scan/report.rs` (component, transform)

**Analog:** `src/taxonomy/mod.rs` (lines 118-123 and 157-185). One serializable value with a schema number, sorted once, then rendered to text or compact JSON with a final newline.
```rust
#[derive(Serialize)]
struct Report {
    schema_revision: u8,
    rows: Vec<ReportRow>,
    relationships: Vec<relationships::BatchReport>,
}
```
```rust
    rows.sort();
    relationships.sort_by_key(|report| report.batch);
    let report = Report {
        schema_revision: 1,
        rows,
        relationships,
    };
    match format {
        TaxonomyFormat::Text => {
            let mut text = format!("Taxonomy demo (schema {})\n", report.schema_revision);
            for row in report.rows {
                row.write_text(&mut text)
                    .map_err(|_| "taxonomy.render-failed")?;
                text.push('\n');
            }
            for relationships in report.relationships {
                relationships
                    .write_text(&mut text)
                    .map_err(|_| "taxonomy.render-failed")?;
            }
            Ok(text)
        }
        TaxonomyFormat::Json => {
            let mut json = serde_json::to_string(&report).map_err(|_| "taxonomy.render-failed")?;
            json.push('\n');
            Ok(json)
        }
    }
}
```

**Coverage rows:** `src/records/report.rs` lines 32-36 for the row and lines 164-171 for fixed status labels.
```rust
#[derive(Debug, Eq, PartialEq, Serialize)]
pub(super) struct CoverageRow {
    key: CoverageKey,
    pub(super) status: CoverageStatus,
}
```
```rust
let status = match row.status {
    CoverageStatus::Complete => "complete",
    CoverageStatus::Excluded => "excluded",
    CoverageStatus::Failed => "failed",
    CoverageStatus::Partial => "partial",
    CoverageStatus::Unsupported => "unsupported",
    CoverageStatus::Unavailable => "unavailable",
};
```

**Difference:** put item counts and coverage in the report value, so both renderers read the same numbers. Keep time, duration and diagnostics out of the canonical records.

---

### `src/scan/isolation.rs` (test, batch)

**Analog for a hung or noisy process:** `src/process.rs` lines 321-326.
```rust
#[cfg(unix)]
fn sh(script: &str, args: &[&OsStr]) -> Command {
    let mut cmd = Command::new("sh");
    cmd.arg("-c").arg(script).arg("sh").args(args);
    cmd
}
```

**Analog for fake executables:** `tests/e2e_lifecycle.rs` lines 9039-9055, quoted below.

Build the environment value from temporary directories, as `src/init.rs` does for `ContextRoots`. Deny one source, check that only its scope changes, then restore it and compare with the first result. Skip permission cases when running as root.

---

### `src/cli/mod.rs` (route, request-response)

**Analog:** `TaxonomyAction` and `TaxonomyFormat` (lines 109-123).
```rust
#[derive(Subcommand, Debug)]
pub enum TaxonomyAction {
    /// Show the embedded taxonomy demonstration
    Demo {
        /// Output format
        #[arg(long, value_enum, default_value = "text")]
        format: TaxonomyFormat,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum TaxonomyFormat {
    Text,
    Json,
}
```

**Variant shape:** `Doctor(DoctorArgs)` (lines 18-20) fits better than a nested subcommand, because D-01 defines `ude scan` itself as the command.
```rust
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Audit machine-global setup and repository baseline for drift
    Doctor(DoctorArgs),
    /// Initialize a repository with the portable project baseline
    Init(InitArgs),
```

**Repeatable flags:** no existing argument is a `Vec`. Use `Vec<T>` with `#[arg(long)]` and a value parser over the collector table, so clap reports unknown names with exit 2. Path arguments follow line 145, `pub repo: Option<PathBuf>`.

---

### `src/main.rs` (route, request-response)

**Analog:** the `Profiles` and `Taxonomy` arms (lines 72-85). Do not copy the `Doctor` arm. It turns findings into exit 1 or 2, which D-07 rules out.
```rust
cli::Commands::Profiles(command) => {
    if let Err(error) = profiles::run(command.action) {
        eprintln!("{error}");
        std::process::exit(EXIT_HARD_FAILURE);
    }
}
cli::Commands::Taxonomy(cli::TaxonomyCommands {
    action: cli::TaxonomyAction::Demo { format },
}) => {
    if let Err(error) = taxonomy::run_demo(format) {
        eprintln!("{error}");
        std::process::exit(EXIT_HARD_FAILURE);
    }
}
```

**Module list:** add `mod scan;` in alphabetical order after `pub mod sanitizer;` (line 9), private like `mod profiles;`.

**Parse test:** `test_doctor_format_parse_rows` (lines 2425-2439) uses `try_parse_from` and asserts on the error kind.
```rust
#[test]
fn test_doctor_format_parse_rows() {
    for value in ["yaml", "JSON"] {
        let error = cli::Cli::try_parse_from(["ude", "doctor", "--format", value])
            .expect_err("unsupported format should be a usage error");
        assert_eq!(error.kind(), clap::error::ErrorKind::InvalidValue);
    }
    for value in ["text", "json"] {
        let args = cli::Cli::try_parse_from(["ude", "doctor", "--format", value]).unwrap();
        let cli::Commands::Doctor(doctor) = args.command else {
            panic!("expected doctor command");
        };
        assert_eq!(doctor.format, value);
    }
}
```

---

### `tests/phase08_properties.rs` (test, transform)

**Analog:** `tests/phase07_properties.rs`

**Include by path** (lines 1-15).
```rust
// The production fixture modules also serve the larger binary test harness.
#[allow(dead_code)]
#[path = "../src/records/model.rs"]
mod model;
#[allow(dead_code)]
#[path = "../src/records/report.rs"]
mod report;

use model::*;
use proptest::prelude::*;
use report::*;
use sha2::{Digest, Sha256};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
```

**Config** (lines 135-140). Failure files are off, so no regression file enters the repository.
```rust
proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

```

**Order invariance** (lines 148-155).
```rust
let before = capture(&[installation_key(first), installation_key((first + offset) % 8)]);
let mut reordered = before.clone();
reordered.installations.reverse();
let permuted = compare_captures(&before, &reordered).unwrap();
prop_assert_eq!(&permuted.before.bytes, &permuted.after.bytes,
    "permuted captures have identical preimages");
prop_assert_eq!(permuted.before.digest, permuted.after.digest);
prop_assert_eq!(permuted.changes, ChangeSummary::default());
```

**Incomplete coverage never confirms removal** (lines 229-237).
```rust
let unavailable = [CoverageStatus::Partial, CoverageStatus::Failed, CoverageStatus::Excluded,
    CoverageStatus::Unsupported, CoverageStatus::Unavailable];
let incomplete = unavailable.into_iter().map(|status| BTreeMap::from([(key.into(), status)]));
for coverage in std::iter::once(BTreeMap::new()).chain(incomplete) {
    let missing = RawCapture { coverage, ..capture(&[]) };
    prop_assert_eq!(compare_captures(&before, &missing).unwrap().changes,
        ChangeSummary { uncertain: 1, ..ChangeSummary::default() },
        "incomplete coverage cannot confirm removal");
}
```

**Marker does not affect content** (lines 393-407).
```rust
let with_marker = |value: u16| {
    let mut observed = capture(&[key]);
    observed.installations[0].settings.push(OpaqueSetting::Sensitive {
        _value: format!("fixture-marker-{value:04x}"),
    });
    observed
};
let original = with_marker(marker);
let same_metadata = with_marker(marker ^ 1);
let comparison = compare_captures(&original, &original).unwrap();
let marker_change = compare_captures(&original, &same_metadata).unwrap();
prop_assert_eq!(&marker_change.before, &marker_change.after,
    "opaque marker changes leave preimage and digest unchanged");
prop_assert_eq!(&marker_change.before_evidence, &marker_change.after_evidence);
prop_assert_eq!(&marker_change.after_evidence.references, &vec![SafeReference::CredentialSetting(key)]);
```

**Naming:** `phase08_prop_...`. The file name must end in `_properties` to match the CI glob.

---

### `tests/e2e_lifecycle.rs` (test, request-response)

**Isolated command** (lines 58-71). Add a scan variant that also sets `PATH`, `XDG_RUNTIME_DIR` and every provider path override. This helper leaves the host `PATH` in place.
```rust
fn taxonomy_command(root: &Path) -> Command {
    assert!(root.is_absolute());
    let mut command = ude_command(env!("CARGO_BIN_EXE_ude"));
    command
        .current_dir(root)
        .env("HOME", root.join("home"))
        .env("USERPROFILE", root.join("profile"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_CACHE_HOME", root.join("cache"))
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_DATA_HOME", root.join("data"))
        .stdin(Stdio::null());
    command
}
```

**Fake executable** (lines 9040-9055). It records its arguments to a file. For `brew`, `mise` and `rustup` fakes, assert that the file never appears. Do not copy the `PATH` join at lines 9056-9060, because the fake directory must be the only entry. Fakes then need absolute paths for any tool they call.
```rust
use std::os::unix::fs::PermissionsExt;
let stub_dir = root.join("stub_bin");
fs::create_dir_all(&stub_dir).unwrap();
let log = root.join("curl_request.json");
let argv = root.join("curl_argv.txt");
let curl = stub_dir.join("curl");
fs::write(
    &curl,
    format!(
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\ncat > '{}'\nexit 1\n",
        argv.display(),
        log.display()
    ),
)
.unwrap();
fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).unwrap();
```

**Nothing changed on disk:** `snapshot_tree` (lines 4792-4806). Compare the home and working directory before and after the scan.
```rust
/// Every path under `root` (relative) with the bytes of each file; directories map to None.
fn snapshot_tree(root: &Path) -> std::collections::BTreeMap<PathBuf, Option<Vec<u8>>> {
    walkdir::WalkDir::new(root)
        .into_iter()
        .map(|entry| {
            let entry = entry.expect("walk decoy repository");
            let rel = entry.path().strip_prefix(root).unwrap().to_path_buf();
            let bytes = entry
                .file_type()
                .is_file()
                .then(|| fs::read(entry.path()).expect("read decoy file"));
            (rel, bytes)
        })
        .collect()
}
```

**Safe error check** (lines 87-93).
```rust
fn assert_profiles_error(output: Output, code: &str) {
    assert_eq!(output.status.code(), Some(2), "{}", outputs(&output));
    assert!(output.stdout.is_empty(), "{}", outputs(&output));
    let diagnostic = String::from_utf8(output.stderr).unwrap();
    assert!(diagnostic.starts_with(code), "{diagnostic}");
    assert!(diagnostic.len() <= 128 && !diagnostic.contains("private-marker"));
}
```

**Other reusable parts:**
- `bounded_fixture_output` (line 4389) runs the CLI under a 30 second bound.
- Lines 1049-1058 test one byte over a limit and then restore. Lines 1060-1079 test a named pipe.
- The help test (lines 1208-1214) lists the top-level commands. Add `scan`.

---

### `.github/workflows/property-tests.yml` (config, batch)

**Analog:** the Phase 7 fixture step (lines 39-48). Copy it for `scan::` with its own log name and message. Add another for the end-to-end scan tests.
```yaml
- name: Run Phase 7 binary fixtures
  shell: bash
  run: |
    set -o pipefail
    results="$RUNNER_TEMP/phase07-fixtures.log"
    cargo test --locked --bin ude -- records::fixtures:: | tee "$results"
    if ! grep -Eq '^test result: ok[.] [1-9][0-9]* passed;' "$results"; then
      echo "::error::No Phase 7 binary fixtures passed"
      exit 1
    fi
```

**Guard limit:** the property step matches any one passing result line. If `phase08_properties` ran zero tests, the Phase 07 line would still satisfy it. The job limit is 10 minutes, so check the added build time.

---

### `docs/host-probes.md` and `docs/SPECIFICATION.md` (docs)

- **`docs/host-probes.md` section 3** recommends `brew bundle dump` and `brew list --versions`. Research found that both write to disk. Replace them with the receipt files. Section 2 should note that `flatpak list` exits 0 when an installation is unreadable.
- **`docs/SPECIFICATION.md` section 2.1** (lines 60-80) is the format for a command entry: purpose, usage block, behavior bullets, exit codes. Add `ude scan` with its limits, allowlists and the D-07 exit contract. Number it after the existing sections to keep their references valid.
- Use synthetic names in examples.

---

## Shared Patterns

### Fixed error codes
**Source:** `src/profiles/mod.rs` lines 71-81
**Apply to:** `scan/mod.rs`, `scan/env.rs`, `scan/report.rs`
Errors are `&'static str` values such as `profiles.output-error`. Use the `scan.` prefix. Never format a path, a name or a system error into them.
```rust
fn render_json(report: &impl Serialize) -> Result<String, &'static str> {
    let mut rendered = serde_json::to_string(report).map_err(|_| "profiles.output-error")?;
    rendered.push('\n');
    Ok(rendered)
}
```

### Exit codes
**Source:** `src/main.rs` lines 21-24
**Apply to:** the `Scan` arm
Use `EXIT_HARD_FAILURE` for invalid input or no usable report. A report with failed coverage exits 0. `EXIT_DRIFT` does not apply.
```rust
/// Exit code for drift, conflicts or skipped files.
const EXIT_DRIFT: i32 = 1;
/// Exit code for hard failures (I/O, state, remote).
const EXIT_HARD_FAILURE: i32 = 2;
```

### Privacy boundary
**Source:** `src/sanitizer/mod.rs` line 248, called as in `src/records/mod.rs` lines 26-29
**Apply to:** every dynamic identifier and state value before projection
A `None` result means clean. It is a second check behind field allowlists. `Finding` values must not appear in the report.

### Negative controls
**Source:** `src/process.rs` lines 589-593
**Apply to:** isolation, end-to-end and property tests
Pair each failure case with the repaired case under the same limit.
```rust
// Negative control: a fast child under the same limit is not killed.
let out = run_bounded(sh("echo ok", &[]), LABEL, Duration::from_millis(300))
    .expect("fast child returns Ok");
assert!(out.status.success());
assert_eq!(out.stdout, b"ok\n");
```

### Synthetic markers
**Source:** `src/records/tests/privacy.rs` lines 253-262
**Apply to:** text, JSON, digest input and error checks
```rust
fn assert_markers_absent(bytes: &[u8], boundary: &str) {
    for (index, marker) in PRIVATE_MARKERS.iter().enumerate() {
        assert!(
            !bytes
                .windows(marker.len())
                .any(|part| part == marker.as_bytes()),
            "{boundary} omits opaque marker {index}",
        );
    }
}
```

## No Analog Found

Every file has at least a partial analog. These parts inside them do not, so use 08-RESEARCH.md.

| Part | File | Reason |
|------|------|--------|
| Concurrent collectors with a per-collector deadline | `src/scan/mod.rs` | No production thread fan-out exists |
| Bounded, link-free directory walk with an entry limit | `src/scan/fs_collectors.rs` | `walkdir` is used only in tests |
| Shim rejection by canonical path | `src/scan/process_collectors.rs` | `which` results are only checked for presence |
| Include and exclude planning with exclusion priority | `src/scan/mod.rs`, `src/cli/mod.rs` | No command has repeatable selectors |
| Generic schema parameter | `src/records/model.rs` | Prototyped in research, not in the repository |

## Metadata

**Analog search scope:** `src/`, `tests/`, `.github/workflows/`, `docs/`
**Files used as excerpt sources:** 19, all tracked by git
**Pattern extraction date:** 2026-12-24
