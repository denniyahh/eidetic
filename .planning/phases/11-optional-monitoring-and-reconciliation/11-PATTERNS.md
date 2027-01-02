# Phase 11: Optional monitoring and reconciliation - Pattern Map

**Mapped:** 2027-01-02
**Files analyzed:** 35 (10 new, 25 modified, of which 2 are optional documentation)
**Analogs found:** 35 / 35, with only a partial match for `src/monitor/units.rs`. Two parts inside new files have none, see "No Analog Found"

Line numbers are for `workspace/denniyahh` at `840455c`. `src/`, `tests/` and `.github/` are the same there as on `origin/develop`. All analogs are tracked. New file names follow RESEARCH.md and are discretionary. Files that depend on D-02, D-10, D-15 or Open Question 1 need the operator's answer first.

## File Classification

### New files

| File | Role | Data Flow | Closest Analog | Match Quality |
|------|------|-----------|----------------|---------------|
| `src/monitor/mod.rs` | controller (command dispatch) | request-response, batch | `src/profiles/mod.rs`, `src/scan/history/mod.rs` `save` | role-match |
| `src/monitor/state.rs` | store | file-I/O | `src/scan/history/store.rs` | exact |
| `src/monitor/units.rs` | service (systemd adapter) | file-I/O, request-response | `src/scan/services.rs` with `src/scan/host.rs` for the calls, `src/profiles/save.rs` for the files | partial |
| `src/monitor/report.rs` | utility (report) | transform | `src/scan/history/report.rs` | exact |
| `src/scan/history/reconcile.rs` | service | transform | `src/scan/history/compare.rs`, `Catalog::latest_complete` in `store.rs` | role-match |
| `src/scan/history/prune.rs` | service | file-I/O, batch | `Writer::name_baseline` and `publish` in `store.rs`, `src/profiles/save.rs` | role-match |
| `src/scan/history/tests/prune_cases.rs`, `reconcile_cases.rs` | test | batch | `src/scan/history/tests.rs`, `tests/last_complete_cases.rs` | exact |
| `src/monitor/tests.rs` (units, state, interruption, CI guard) | test | event-driven | `src/scan/history/tests/publication.rs`, `src/profiles/tests.rs` | role-match |
| `tests/phase11_properties.rs` | test | batch | `tests/phase09_properties.rs`, `tests/phase10_properties.rs` | exact |
| systemd unit text (constants in `units.rs`, not a file of its own) | config | event-driven | none | none |

### Modified files

| File | Role | Data Flow | Analog for the change | Match Quality |
|------|------|-----------|-----------------------|---------------|
| `src/profiles/evidence.rs` (#46) | service | transform | the `Label` arm of the same function | exact |
| `src/profiles/diff/report.rs` (#45) | utility (report) | transform | `Report::write_text` in `src/scan/report.rs` | role-match |
| `src/scan/coverage.rs` (#47) | model | transform | its own `label` and `hint` | exact |
| `src/scan/tools.rs`, `packages.rs` (#47) | service (collector) | file-I/O | `FileIssue::directory_reason` in `src/scan/host.rs` | exact |
| `src/scan/report.rs`, `src/scan/history/report.rs` (#47) | utility (report) | transform | `CoverageRow::write_reasons` | exact |
| `src/scan/history/store.rs` (#33) | store | file-I/O | its own `name_baseline` and probe enum | exact |
| `src/scan/history/mod.rs` | service | batch | its own `save` | exact |
| `src/scan/history/compare.rs`, `scope.rs` (D-08, Open Question 1) | service, model | transform | `scope_comparisons`, `DirectoryIdentity::differs` | role-match |
| `src/scan/mod.rs` | controller, provider | request-response | `run_history`, `ScanEnv::from_host`, `with_roots` | exact |
| `src/cli/mod.rs`, `src/main.rs` | route | request-response | the `History` command | exact |
| `src/scan/tests/docs.rs`, `src/scan/history/tests/history_docs_cases.rs` | test | transform | themselves | exact |
| `src/scan/history/tests.rs` | test | batch | itself | exact |
| `src/scan/tests/tools.rs` (#47) | test | file-I/O | itself, with `FakeHost` and `Denied` | exact |
| `tests/e2e_lifecycle.rs`, `tests/phase10_properties.rs` | test | request-response | themselves | exact |
| `.github/workflows/property-tests.yml` | config | batch | the `phase10-tests` job | exact |
| `docs/SPECIFICATION.md` | documentation | - | Sections 2.4 to 2.6 | exact |
| `DECISIONS.md` | documentation | - | the decision table | exact |
| `docs/ENVIRONMENT_HISTORY.md`, `README.md` (only if the plan updates them) | documentation | - | "Catching up after monitoring stops" | none needed |

## Traps the Planner Should Carry into Plans

Found by reading the code. Traps 1, 2 and 4 are not in RESEARCH.md. The others add detail to points it raises or follow from the code.

1. **D-11 equality must use the report's reasons.** `codec::encode` stores `row.reasons` from `Report`, which adds `identifier-withheld`, `value-withheld` and `duplicate-identity` after screening. `CapturedScan.reasons` lacks them. Comparing raw reasons with a decoded `StoredSnapshot` would differ on every run of a host with anything withheld, so every run would save. Build the current side from `Report::new(..).coverage`, as `encode` does, and test it with a withheld item.
2. **There is no in-memory `StoredSnapshot` for an unsaved scan.** `compare::between` takes two of them, and `Writer::publish` creates the `Capture` with its ID while it stages the body. Comparing before saving needs a new constructor, or a comparison over the parts. `publish` also consumes the writer, so compare first and under the same lock.
3. **`Store::replace(staged, None)` skips the `AfterReplace` probe** and reports a sync failure as plain `history.unavailable`. Prune needs both a probe there and its own uncertain code, so change `replace` or add a sibling. Do not pass a capture ID just to get them.
4. **`monitor` cannot reach the scan internals from `src/monitor/`.** `acquire`, `registry`, `CapturedScan`, `from_host`, `with_roots` and `ScanEnv.vars` are private to `scan`, and `resolve_tool` is `pub(super)`. Add one narrow `pub(crate)` entry point in `scan`, as `run_history` and `history::read_observations` do. Do not widen the internals.
5. **A new JSON key fails `src/scan/tests/docs.rs` until Section 2.4 names it.** That test checks every key of the first coverage row. If the key is skipped when empty, the test may not see it, so document it anyway. `tests/phase08_properties.rs` compiles `coverage.rs` and `report.rs` by path, so new imports there must come from `super`.
6. **A new `CoverageReason` touches four places:** the enum, `label`, the `next` chain in `docs.rs` and a table row in Section 2.4. Section 2.4 also describes `items-unreadable` for broken links and for links of Homebrew and mise (specification lines 227 and 229), which D-15 changes.
7. **#46 breaks three assertions on purpose:** `evidence.rs` lines 1143-1147, `e2e_lifecycle.rs` lines 3055-3106 and `phase10_properties.rs` lines 782-785. Keep the next assertion in `evidence.rs`, line 1148: `select_scalar` still returns `None`, which is D-17's copy refusal. After the change no row emits `ambiguous-observation`. `Filters::parse` rejects unknown reasons, so removing the word from `OBSERVED_REASONS` makes `--reason ambiguous-observation` an error. Decide which, and record it.
8. **The fake `systemctl` must stand outside the home.** `resolve_tool` skips programs below the home, `/home`, `/var/home`, `/root` and the Homebrew prefix. `scan_fake(root, "stub_bin", ..)` already satisfies this. One fake has to answer both `list-unit-files` for the scan and the monitor's own calls.
9. **Argument errors can echo input.** `parse_cli` replaces clap's message with a fixed code only for `diff` and `profiles edit`. `monitor enable` takes paths, so decide whether to add it there.
10. **Exit codes reach systemd.** `main.rs` exits 2 for every error string. A busy store is a normal result for `run --scheduled` (D-06), so return it as a recorded outcome and not as an `Err`, or the unit is marked failed.

## Pattern Assignments

### `src/cli/mod.rs`, `src/main.rs` (route, request-response)

**Analog:** the `History` command.

**Group and subcommands** (`src/cli/mod.rs` lines 74-103):

```rust
#[derive(Args, Debug)]
pub struct HistoryCommands {
    #[command(subcommand)]
    pub action: HistoryAction,
}

#[derive(Subcommand, Debug)]
pub enum HistoryAction {
    /// List committed captures in observation order
    List {
        #[arg(long, value_enum, default_value = "text")]
        format: ScanFormat,
    },
    /// Give a committed capture an immutable baseline name
    Baseline {
        #[arg(value_name = "NAME")]
        name: String,
        #[arg(value_name = "id:SNAPSHOT_ID")]
        reference: String,
    },
    /// Compare two committed observations without collecting new data
    Compare {
        #[arg(value_name = "BEFORE", allow_hyphen_values = true)]
        before: String,
        #[arg(value_name = "AFTER", allow_hyphen_values = true)]
        after: String,
        #[arg(long, value_enum, default_value = "text")]
        format: ScanFormat,
    },
}
```

Register `Monitor(MonitorCommands)` in `Commands` beside `History` (line 37). Add `Prune` to `HistoryAction`. For inputs of `enable`, reuse the field definitions of `ScanArgs` (lines 113-130), which carry `parse_selector` for `--include` and `--exclude`.

**Flags that depend on each other, for a confirmed prune** (`src/cli/mod.rs` lines 233-240):

```rust
    /// Exclusively create this new declaration after confirming a preview
    #[arg(long, value_name = "NEW_FILE", requires = "confirm")]
    pub save: Option<PathBuf>,
    /// Review token from a preview of the same proposal
    #[arg(long, value_name = "TOKEN", requires = "save")]
    pub confirm: Option<String>,
    #[arg(long, value_enum, default_value = "text")]
    pub format: ProfilesFormat,
```

**Dispatch** (`src/main.rs` lines 105-110):

```rust
        cli::Commands::History(command) => {
            if let Err(error) = scan::run_history(command.action) {
                eprintln!("{error}");
                std::process::exit(EXIT_HARD_FAILURE);
            }
        }
```

---

### `src/scan/mod.rs` (controller and provider)

**Platform gate and dispatch** (`src/scan/mod.rs` lines 265-290):

```rust
pub(crate) fn run_history(action: crate::cli::HistoryAction) -> Result<(), String> {
    #[cfg(not(target_os = "linux"))]
    {
        let _ = action;
        Err("history.unsupported".into())
    }
    #[cfg(target_os = "linux")]
    match action {
        crate::cli::HistoryAction::List { format } => {
            Ok(history::list(format, &mut io::stdout().lock())?)
        }
        crate::cli::HistoryAction::Baseline { name, reference } => {
            history::name_baseline(&name, &reference, &mut io::stdout().lock())
        }
        crate::cli::HistoryAction::Compare {
            before,
            after,
            format,
        } => Ok(history::compare(
            &before,
            &after,
            format,
            &mut io::stdout().lock(),
        )?),
    }
}
```

Errors are `&'static str` or `String` codes, and stdout is locked once. Copy the `#[cfg(not(target_os = "linux"))]` arm for `monitor` with its own fixed unsupported code.

**Environment snapshot to rebuild from the monitor configuration** (`src/scan/mod.rs` lines 86-104):

```rust
impl ScanEnv {
    fn from_host() -> Self {
        Self {
            home: directories::BaseDirs::new()
                .map(|dirs| dirs.home_dir().to_path_buf())
                .filter(|home| home.is_absolute()),
            captured_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_secs()),
            system_root: PathBuf::from("/"),
            roots: env::current_dir()
                .map(|directory| vec![directory])
                .map_err(|error| host::FileIssue::from(error).directory_reason()),
            vars: HOST_VARS
                .into_iter()
                .filter_map(|name| Some((name, env::var_os(name)?)))
                .collect(),
        }
    }
```

`HOST_VARS` (lines 55-65) is the list that D-04 records. Add a constructor that fills `vars` from the recorded values and then calls `with_roots`. Do not change the process environment. `for_tests` (lines 108-117) shows a second constructor for the same struct.

---

### `src/monitor/mod.rs` (controller, batch)

**Analog for the run protocol:** `src/scan/history/mod.rs` `save`.

**Lock before the scan, then report and publish** (`src/scan/history/mod.rs` lines 379-393):

```rust
    // Serialize collection as well as publication. The sequence records
    // observation order even if the wall clock moves backwards.
    let env = ScanEnv::from_host().with_roots(&args.root)?;
    let store = store::Writer::open()?;
    if let Some(name) = baseline {
        store.check_baseline_available(name)?;
    }
    let scan = acquire(args, env, &registry())?;
    let report = Report::new(&scan.projection, &scan.reasons);
    let capture = store.publish(&scan.projection, &report, &scan.evidence, target, baseline)?;
    let saved = Saved {
        id: &capture.id,
        reference: format!("id:{}", capture.id),
        sequence: capture.sequence,
    };
```

Keep this order. The sequence is the observation order only because the lock is held during the scan.

**Output after a durable change has its own error code** (`src/scan/history/mod.rs` lines 411-415):

```rust
    writer
        .write_all(output.as_bytes())
        .and_then(|()| writer.flush())
        .map_err(|_| format!("history.saved-output-error id:{}", capture.id))
}
```

**Analog for preview and confirm:** `src/profiles/mod.rs` `run_edit`.

**Preview or confirm in one function** (`src/profiles/mod.rs` lines 182-203):

```rust
    let reload = || prepare_edit(&args.input, &request, &safe);
    let (proposal, published) = match (args.save.as_deref(), args.confirm.as_deref()) {
        (Some(path), Some(token)) => (save::confirm(path, token, reload)?, true),
        (None, None) => (reload()?, false),
        _ => return Err("profiles.edit.confirmation-required"),
    };
    let preview = &proposal.preview;
    let rendered = match (published, args.format) {
        (false, ProfilesFormat::Text) => preview.render_text(),
        (false, ProfilesFormat::Json) => render_json(preview)?,
        (true, ProfilesFormat::Text) => format!(
            "Saved new declaration. Inputs rechecked after staging, immediately before installation.\n{}",
            preview.render_text()
        ),
        (true, ProfilesFormat::Json) => render_json(&SavedEdit {
            status: "published",
            recheck: "after-staging-before-installation",
            preview,
        })
        .map_err(|_| "profiles.edit.published-output-error")?,
    };
    write_edit_output(io::stdout().lock(), rendered.as_bytes(), published)
```

`enable` shows what it will install before it writes (D-02), and `history prune` previews by default (D-10). Both can follow this shape.

---

### `src/monitor/state.rs` (store, file-I/O)

**Analog:** `src/scan/history/store.rs`. Use it and not `src/sync/state.rs`, whose file is world-readable and whose errors contain paths.

**Imports and limits** (`src/scan/history/store.rs` lines 10-25):

```rust
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

const IO: &str = "history.unavailable";
const MAX_CATALOG: u64 = 8 * 1024 * 1024;
const MAX_BODY: u64 = 64 * 1024 * 1024;
const MAX_CAPTURES: usize = 10_000;
const MAX_BASELINES: usize = 10_000;
const CATALOG_OPEN_ATTEMPTS: usize = 3;
const CATALOG: &str = "catalog.json";
const LOCK: &str = "writer.lock";
const BODIES: &str = "bodies";
```

**Location in the state directory** (`src/scan/history/store.rs` lines 216-228):

```rust
impl Store {
    fn resolve() -> Result<Self, &'static str> {
        let dirs = directories::BaseDirs::new().ok_or(IO)?;
        let state = dirs.state_dir().filter(|p| p.is_absolute()).ok_or(IO)?;
        Self::at(state.join("eidetic/history"))
    }

    pub(super) fn at(root: PathBuf) -> Result<Self, &'static str> {
        Ok(Self {
            root,
            owner: fs::metadata("/proc/self").map_err(|_| IO)?.uid(),
        })
    }
```

**Mode, owner and link checks** (`src/scan/history/store.rs` lines 246-273):

```rust
    fn check(&self, path: &Path, mode: EntryMode) -> Result<Option<Metadata>, &'static str> {
        let meta = match fs::symlink_metadata(path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(IO),
        };
        let valid = match mode {
            EntryMode::File => meta.is_file() && meta.mode() & 0o7777 == 0o600,
            EntryMode::PrivateDirectory => meta.is_dir() && meta.mode() & 0o7777 == 0o700,
            EntryMode::StateParent => meta.is_dir() && meta.mode() & 0o7022 == 0,
        };
        if !valid || meta.uid() != self.owner {
            return Err(INVALID);
        }
        Ok(Some(meta))
    }

    fn directory(&self, path: &Path, mode: EntryMode) -> Result<(), &'static str> {
        match fs::DirBuilder::new().mode(0o700).create(path) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
            Err(_) => return Err(IO),
        }
        self.check(path, mode)?.ok_or(INVALID)?;
        // Also sync entries left behind by an interrupted initializer.
        sync(path)?;
        sync(path.parent().ok_or(IO)?)
    }
```

**Private staged file** (`src/scan/history/store.rs` lines 426-432):

```rust
fn temporary(dir: &Path) -> Result<tempfile::NamedTempFile, &'static str> {
    tempfile::Builder::new()
        .prefix(".stage-")
        .rand_bytes(24)
        .tempfile_in(dir)
        .map_err(|_| IO)
}
```

**Bounded serialization and sync** (`src/scan/history/store.rs` lines 455-477):

```rust
fn stage(
    mut file: tempfile::NamedTempFile,
    value: &impl Serialize,
    limit: u64,
) -> Result<tempfile::NamedTempFile, &'static str> {
    if file.as_file().metadata().map_err(|_| IO)?.mode() & 0o7777 != 0o600 {
        return Err(INVALID);
    }
    let mut out = io::BufWriter::new(Bounded {
        file: file.as_file_mut(),
        remaining: limit,
    });
    if serde_json::to_writer(&mut out, value).is_err() || out.flush().is_err() {
        return Err(if out.get_ref().remaining == 0 {
            LIMIT
        } else {
            IO
        });
    }
    drop(out);
    file.as_file().sync_all().map_err(|_| IO)?;
    Ok(file)
}
```

**Lock without waiting** (`src/scan/history/store.rs` lines 361-384):

```rust
    fn lock(&self, create: bool) -> Result<File, &'static str> {
        let path = self.root.join(LOCK);
        if self.check(&path, EntryMode::File)?.is_none() && !create {
            return Err("history.unknown-id");
        }
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(create)
            .truncate(false)
            .mode(0o600)
            .open(&path)
            .map_err(|_| IO)?;
        let named = self.check(&path, EntryMode::File)?.ok_or(INVALID)?;
        let held = lock.metadata().map_err(|_| IO)?;
        if named.dev() != held.dev() || named.ino() != held.ino() {
            return Err(INVALID);
        }
        lock.try_lock().map_err(|e| match e {
            std::fs::TryLockError::WouldBlock => "history.busy",
            std::fs::TryLockError::Error(_) => IO,
        })?;
        Ok(lock)
    }
```

**Version header before the strict format** (`src/scan/history/mod.rs` lines 27-39):

```rust
fn decode_document<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, &'static str> {
    #[derive(Deserialize)]
    struct Header {
        version: u16,
    }

    // The common path parses once. A future schema may contain fields that
    // the current format rejects before it can check the version.
    serde_json::from_slice(bytes).map_err(|_| match serde_json::from_slice::<Header>(bytes) {
        Ok(header) if header.version != VERSION => INCOMPATIBLE,
        _ => INVALID,
    })
}
```

- `temporary`, `stage`, `sync`, `Store::check` and `Store::directory` are private to `store.rs`. Share them through a small `pub(crate)` helper instead of copying them.
- Put `#[serde(deny_unknown_fields)]` and a `version` on both files, as `Catalog` does (lines 82-89).
- Store gap reasons as text and not as `CoverageReason` (D-13).
- The monitor state needs its own lock file, because a busy history store must still allow a gap to be recorded.

---

### `src/monitor/units.rs` (service, file-I/O and request-response)

**Analog for the calls:** `src/scan/services.rs` and `src/scan/host.rs`.

**Fixed arguments** (`src/scan/services.rs` lines 128-142):

```rust
    let call = ToolCall {
        program,
        args: &[
            "--user",
            "--no-ask-password",
            "--no-pager",
            "--output=json",
            "list-unit-files",
            "--type=service,timer,path,socket",
        ]
        .map(OsStr::new),
        limit: LIMIT,
        extra_env: &[],
        accepted_exits: &[0, 1],
    };
```

Always pass `--user`, `--no-ask-password` and `--no-pager`. Nothing may prompt.

**Cleared environment, bounded run, no text from the tool** (`src/scan/host.rs` lines 111-139):

```rust
    let limit = budget.allow(call.limit)?;
    let mut command = Command::new(call.program);
    command
        .args(call.args)
        .current_dir("/")
        .env_clear()
        .env("LC_ALL", "C.UTF-8");
    if let Some(home) = &env.home {
        command.env("HOME", home);
    }
    if let Some(directory) = env.absolute_var("XDG_RUNTIME_DIR") {
        command.env("XDG_RUNTIME_DIR", directory);
    }
    command.envs(call.extra_env.iter().copied());
    let output = run_capped(command, limit, OUTPUT_CAPS).map_err(|error| match error {
        CappedError::TimedOut => CoverageReason::TimedOut,
        CappedError::Spawn | CappedError::Wait | CappedError::OutputHeld => {
            CoverageReason::ProviderError
        }
    })?;
    // A tool that wrote too much can still exit 0.
    if output.truncated {
        return Err(CoverageReason::OutputLimit);
    }
    match output.status.code() {
        Some(code) if call.accepted_exits.contains(&code) => Ok((output.stdout, code)),
        _ => Err(CoverageReason::ProviderError),
    }
}
```

- Find the program with `resolve_tool` (`host.rs` lines 36-43), not with a bare `systemctl`.
- The manager is reached through `XDG_RUNTIME_DIR`. Use the value of the current process for the monitor's own calls (Research, Pattern 3).
- Prefer `run_capped` from `src/process.rs` over `run_bounded`. `CappedError` holds no text, while `run_bounded` returns messages written for git and gh.

**Analog for the files:** `src/profiles/save.rs`.

**Never overwrite** (`src/profiles/save.rs` lines 149-160):

```rust
    boundary(Boundary::BeforeInstall, stage.path()).map_err(|_| INSTALL_FAILED)?;
    stage.persist_noclobber(&fresh).map_err(|error| {
        if error.error.kind() == io::ErrorKind::AlreadyExists {
            OCCUPIED
        } else {
            INSTALL_FAILED
        }
    })?;
    boundary(Boundary::AfterInstall, &fresh).map_err(|_| PUBLISHED_SYNC_FAILED)?;
    #[cfg(unix)]
    directory.sync_all().map_err(|_| PUBLISHED_SYNC_FAILED)?;
    Ok(rechecked)
```

**Detect a replaced file** (`src/profiles/save.rs` lines 168-174):

```rust
#[cfg(unix)]
fn same_file(opened: &File, path: &Path) -> Result<bool, &'static str> {
    use std::os::unix::fs::MetadataExt as _;
    let actual = fs::symlink_metadata(path).map_err(|_| INVALID_DESTINATION)?;
    let expected = opened.metadata().map_err(|_| INVALID_DESTINATION)?;
    Ok(actual.dev() == expected.dev() && actual.ino() == expected.ino())
}
```

Before `disable` or a second `enable` touches a file, read it with a size limit, check that it is a regular file and not a link, and compare the full contents with the known text. Refuse with a fixed code if they differ. No code in the repository removes a file it wrote earlier under such a check, so this part is new.

Keep each unit as a `const` with only the binary path substituted. `services_arguments_are_fixed` (`src/scan/tests/services.rs` lines 358-375) is the test pattern for fixed calls.

---

### `src/monitor/report.rs` (utility, transform)

**Analog:** `src/scan/history/report.rs`.

**Explicit public fields** (`src/scan/history/report.rs` lines 12-18):

```rust
#[derive(Serialize)]
pub(super) struct Listing<'a> {
    schema_revision: u16,
    captures: Vec<Row<'a>>,
    baselines: Vec<Named<'a>>,
    last_complete: Vec<Complete<'a>>,
}
```

**One render function for both formats** (`src/scan/history/report.rs` lines 20-26):

```rust
impl Comparison<'_> {
    pub(super) fn render(&self, format: ScanFormat) -> Result<String, &'static str> {
        if matches!(format, ScanFormat::Json) {
            return Ok(serde_json::to_string(self).map_err(|_| "history.output-error")? + "\n");
        }
        self.text().map_err(|_| "history.output-error")
    }
```

The output of `run --scheduled` should be a separate struct with only counts, states and capture IDs, so that no item name can be added to it by accident (D-18).

---

### `src/scan/history/reconcile.rs`, `compare.rs`, `scope.rs` (service, transform)

**Analog:** `src/scan/history/compare.rs`.

**Absence rules to reuse unchanged** (`src/scan/history/compare.rs` lines 184-205):

```rust
            (None, Some(state)) => {
                if confirms_absence(scope.before.as_ref().map(|side| side.status), false) {
                    if !present(state) {
                        return None;
                    }
                    (ChangeKind::Added, "complete-before")
                } else {
                    (ChangeKind::Uncertain, "incomplete-before")
                }
            }
            (Some(state), None) => {
                if confirms_absence(scope.after.as_ref().map(|side| side.status), false) {
                    if !present(state) {
                        return None;
                    }
                    (ChangeKind::Removed, "complete-after")
                } else {
                    (ChangeKind::Uncertain, "incomplete-after")
                }
            }
            _ => return None,
        };
```

**What makes two scopes comparable** (`src/scan/history/compare.rs` lines 248-271):

```rust
            let gap = match (
                &old,
                &new,
                before
                    .evidence
                    .get(&at)
                    .filter(|proof| proof.proves_labels()),
                after
                    .evidence
                    .get(&at)
                    .filter(|proof| proof.proves_labels()),
            ) {
                (None, ..) | (_, None, ..) => Some(Gap::MissingScope),
                _ if !same_target => Some(Gap::DifferentTarget),
                (_, _, Some(a), Some(b)) if a != b => Some(Gap::DifferentPopulation),
                (_, _, None, _) | (_, _, _, None) => Some(Gap::UnprovenPopulation),
                (Some(a), Some(b), _, _)
                    if a.status != CoverageStatus::Complete
                        || b.status != CoverageStatus::Complete =>
                {
                    Some(Gap::IncompleteCoverage)
                }
                _ => None,
            };
```

**Newest complete capture per lineage** (`src/scan/history/store.rs` lines 162-187):

```rust
    /// All members already belong to captures ordered by checked sequence. A
    /// later eligible capture replaces only the reference for its own lineage.
    fn latest_complete(&self) -> Vec<LastComplete> {
        let mut latest = BTreeMap::new();
        for capture in &self.captures {
            for scope in &capture.complete_scopes {
                latest.insert(
                    Lineage {
                        target_id: capture.target.stable_id(),
                        at: scope.at,
                        representation_version: capture.representation_version,
                        normalization_version: capture.normalization_version,
                        evidence: &scope.evidence,
                    },
                    capture.id.as_str(),
                );
            }
        }
        latest
            .into_iter()
            .map(|(key, id)| LastComplete {
                id: id.to_owned(),
                at: key.at,
            })
            .collect()
    }
```

- `latest_complete` walks the captures in sequence order and lets a later one replace its own lineage. The per-scope reference (D-08) is the same rule with a limit on the sequence.
- `Lineage` and `last_complete` must keep strict evidence equality, or existing catalogs become `history.invalid`.
- If Open Question 1 is approved, add a separate method beside this one and use it only in `scope_comparisons` and in the reference choice:

**Existing tolerant comparison of one directory** (`src/scan/history/scope.rs` lines 54-57):

```rust
    fn differs(self, other: Self) -> bool {
        (self.device, self.inode) != (other.device, other.inode)
            || self.birth.zip(other.birth).is_some_and(|(a, b)| a != b)
    }
```

This method accepts a missing birth time. A match that ignores the device must require a known, equal birth time on both sides. Cover all three variants of `Population`, as `ScopeEvidence::differs` does from line 385.

---

### `src/scan/history/prune.rs`, `store.rs` (store, file-I/O)

**Analog:** `Writer::name_baseline` and `Writer::publish`.

**Open an existing store even at the capture limit** (`src/scan/history/store.rs` lines 490-506):

```rust
    pub(super) fn open_existing() -> Result<Self, String> {
        let store = Store::resolve()?;
        let app = store.root.parent().ok_or(IO)?;
        store
            .check(app, EntryMode::StateParent)?
            .ok_or("history.unknown-id")?;
        store
            .check(&store.root, EntryMode::PrivateDirectory)?
            .ok_or("history.unknown-id")?;
        let lock = store.lock(false)?;
        let catalog = store.catalog()?.ok_or("history.unknown-id")?;
        Ok(Self {
            store,
            catalog,
            _lock: lock,
        })
    }
```

**Change the catalog, stage it, replace it** (`src/scan/history/store.rs` lines 550-556):

```rust
    pub(super) fn name_baseline(mut self, name: &str, id: &str) -> Result<(), String> {
        let position = self.catalog.baseline_position(name)?;
        self.store.read_capture(&self.catalog, id)?;
        self.catalog.insert_baseline(position, name, id);
        let catalog = stage(temporary(&self.store.root)?, &self.catalog, MAX_CATALOG)?;
        self.store.replace(catalog, Some(id))
    }
```

**Replacement and its uncertain result** (`src/scan/history/store.rs` lines 346-359):

```rust
    fn replace(&self, staged: tempfile::NamedTempFile, id: Option<&str>) -> Result<(), String> {
        let path = self.root.join(CATALOG);
        self.check(&path, EntryMode::File)?;
        staged.persist(path).map_err(|_| IO)?;
        let uncertain = || match id {
            Some(id) => format!("history.uncertain-commit id:{id}"),
            None => IO.into(),
        };
        #[cfg(test)]
        if id.is_some() {
            probe(PublicationBoundary::AfterReplace).map_err(|_| uncertain())?;
        }
        sync(&self.root).map_err(|_| uncertain())
    }
```

Order for prune: recheck the token under the lock, filter `captures`, recompute `last_complete`, stage, replace, sync, and only then delete bodies. `Catalog::validate` (lines 124-160) needs a body for every cataloged capture, so the reverse order can make the store unusable.

**Token** (`src/profiles/edit.rs` lines 279-289):

```rust
    // The unchanged catalog is the prefix of the candidate. The preview
    // adds resolved evidence and impact from the same evaluation.
    let candidate = std::str::from_utf8(&proposed.bytes).map_err(|_| "profiles.output-error")?;
    let payload = serde_json::to_vec(&(
        "eidetic.profiles.edit.v1",
        candidate,
        &proposed.preview,
        mapping_binding,
    ))
    .map_err(|_| "profiles.output-error")?;
    proposed.preview.review_token = format!("v1-{:x}", Sha256::digest(payload));
```

**Token syntax, then stale check** (`src/profiles/save.rs` lines 91-102):

```rust
    let digest = token.strip_prefix("v1-").ok_or(INVALID_TOKEN)?;
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(INVALID_TOKEN);
    }
    let proposal = reload()?;
    if token != proposal.preview.review_token {
        return Err(STALE);
    }
```

Put a version tag for prune in the payload, and everything that the decision depends on: the removed IDs, the protected IDs and the catalog's last sequence.

**Fault points for tests** (`src/scan/history/store.rs` lines 34-48):

```rust
// Faults and synchronization belong to the test executable and are thread-local.
#[cfg(test)]
pub(super) enum PublicationBoundary<'a> {
    BeforeBootstrap,
    BeforeCatalogOpen,
    MissingCatalog,
    BeforeCatalogRecheck,
    BeforeCatalogStage(&'a mut u64),
    BeforeBodyInstall(&'a Path),
    BodySynced(&'a str),
    AfterReplace,
}

#[cfg(test)]
type PublicationProbe = Box<dyn for<'a> FnMut(PublicationBoundary<'a>) -> Result<(), &'static str>>;
```

Add variants for before the rename, after the rename, before and after the first body deletion. Call them with `#[cfg(test)] probe(..)?`, as `publish` does on lines 620-626. The limits for the 80% warning are on lines 18-21.

---

### `src/scan/coverage.rs`, `tools.rs`, `packages.rs` (model and collectors, #47)

**Hint per reason** (`src/scan/coverage.rs` lines 70-76):

```rust
    /// What the user can do about it, for a reason that has fixed advice.
    pub(super) fn hint(self) -> Option<&'static str> {
        match self {
            Self::RootTooBroad => Some("choose a project folder with --root"),
            _ => None,
        }
    }
```

Make the `match` exhaustive, so that a new reason does not compile without a decision about its hint.

**Site to change: a denied directory** (`src/scan/tools.rs` lines 240-250):

```rust
    match work.list(rack) {
        Ok(listing) => directory_names(work, rack, &listing, reasons),
        Err(FileIssue::Budget(reason)) => {
            reasons.insert(reason);
            (Vec::new(), false)
        }
        Err(_) => {
            reasons.insert(CoverageReason::ItemsUnreadable);
            (Vec::new(), false)
        }
    }
```

**Mapping to use instead** (`src/scan/host.rs` lines 178-190):

```rust
impl FileIssue {
    /// Why the directory with this issue is not reported.
    pub(super) fn directory_reason(self) -> CoverageReason {
        match self {
            Self::Denied => CoverageReason::AccessDenied,
            Self::Unstable => CoverageReason::UnstableObservation,
            Self::Budget(reason) => reason,
            Self::Missing | Self::NotRegular | Self::TooLarge | Self::Unreadable => {
                CoverageReason::ItemsUnreadable
            }
        }
    }
}
```

`Err(issue) => reasons.insert(issue.directory_reason())` covers both arms, including `Budget`. It also turns `Unstable` into `unstable-observation`. `Collected::with_evidence` drops the scope proof for that reason, so check that the plan wants it.

The same shape is in `src/scan/packages.rs` lines 440-446. Other sites need a decision each, because they lose the error before they pick a reason: `presence::presence` returns `None` (`packages.rs` 466-469, `services.rs` 182-184, `presence.rs` 122-124), and the walk in `projects.rs` (371-373) ignores it. `home_reason` in `presence.rs` (lines 168-174) already maps a denial.

**Site to change: links** (`src/scan/tools.rs` lines 278-296):

```rust
        let link = directory.join(link);
        match fs::canonicalize(&link) {
            Ok(target) => real
                .as_ref()
                .and_then(|real| target.strip_prefix(real).ok()?.to_str())
                .is_some_and(|below| {
                    names
                        .binary_search_by(|name| name.as_str().cmp(below))
                        .is_ok()
                }),
            Err(error) => error.kind() == ErrorKind::NotFound && names_an_entry_beside(&link),
        }
    };
    let only_aliases = links.iter().all(is_alias);
    if !only_aliases {
        reasons.insert(CoverageReason::ItemsUnreadable);
    }
    (names, all_names && all_links && only_aliases)
}
```

`is_alias` returns a `bool`, so the cause is lost. Insert the new reasons inside the closure, where `work.check()` already inserts one, and keep `items-unreadable` for other errors. `iter().all` stops at the first link that is not an alias, so a second cause would be missed. Check every link before combining the results.

---

### `src/scan/report.rs`, `src/scan/history/report.rs` (utility, #47)

**Hints in text** (`src/scan/report.rs` lines 57-69):

```rust
impl CoverageRow {
    /// Writes each reason with its hint.
    fn write_reasons(&self, text: &mut String) -> std::fmt::Result {
        for (index, reason) in self.reasons.iter().enumerate() {
            let separator = if index == 0 { "" } else { ", " };
            write!(text, "{separator}{}", reason.label())?;
            if let Some(hint) = reason.hint() {
                write!(text, " ({hint})")?;
            }
        }
        Ok(())
    }
}
```

`scope_status` in `src/scan/history/report.rs` (lines 116-125) prints reasons without hints and can follow this. In JSON, leave `reasons` as a list of words and add a separate field, because saved bodies and existing readers use that list. Tests that assert hint text: `src/scan/tests/projects.rs` line 158, `selection.rs` lines 353-365 and `engine.rs` line 216.

---

### `src/profiles/evidence.rs`, `src/profiles/diff/report.rs` (#46 and #45)

**Function to change for #46** (`src/profiles/evidence.rs` lines 785-799):

```rust
/// Return the public reason for a value that must be replaced by a withheld fact.
pub(super) fn retained_value_gap(
    fact: &Fact,
    screen: &impl Fn(&str) -> bool,
) -> Option<&'static str> {
    match fact {
        Fact::Known(Value::Versions(versions)) => match versions.as_slice() {
            [version] if screen(version.as_str()) => None,
            [_] => Some("value-withheld"),
            _ => Some("ambiguous-observation"),
        },
        Fact::Known(Value::Label(label)) if !screen(label.as_str()) => Some("value-withheld"),
        _ => None,
    }
}
```

The version arm becomes the same rule as the label arm: withhold with `value-withheld` if any member fails `screen`. A saved version list is never empty and is strictly ascending (`codec.rs` lines 304-310), so list equality is set equality. Leave `scalar` (lines 763-783) unchanged, because its one-element match refuses copying.

**Rows to reorder for #45** (`src/profiles/diff/report.rs` lines 596-614):

```rust
        for row in &self.rows {
            let fact = &row.fact;
            let _ = writeln!(
                text,
                "{}/{}/{}/{} slot {} {} ({}): {} ({}) | {} -> {} | setting {}",
                fact.key.collector.name(),
                fact.key.scope.name(),
                fact.key.class.name(),
                fact.key.name.as_str(),
                json(&fact.key.slot),
                json(&fact.field),
                fact.source,
                json(&fact.verdict),
                fact.reason,
                json(&fact.before),
                json(&fact.after),
                row.setting.encode()
            );
        }
```

**Counts to keep equal in both formats** (`src/profiles/diff/report.rs` lines 615-627):

```rust
        let counts = &self.counts;
        let _ = writeln!(
            text,
            "Counts: {} equal, {} changed, {} added, {} removed, {} unknown, {} unaligned",
            counts.equal,
            counts.changed,
            counts.added,
            counts.removed,
            counts.unknown,
            counts.unaligned
        );
        let _ = writeln!(text, "Reasons: {}", json(&self.reason_counts));
        text
```

- `rows` is shared with JSON and sorted by setting (line 520). Reorder only while rendering text.
- `Verdict` declares `Equal` first and derives no `Ord`. Use an explicit group order.
- With `--reason`, equal rows that match must still be listed (D-16). `render_facts` cannot see the filter today, so `ObservedReport::new` has to keep that fact in a `#[serde(skip)]` field, as `coverage_text` does (lines 422-423).
- The repeated intent lines come from the loop over `intent.observations` (lines 293-324).
- "What is missing comes first" is already the rule in `src/scan/report.rs` lines 216-229.

---

### `tests/phase11_properties.rs` (test, batch)

**Analog:** `tests/phase09_properties.rs` for a store through the built command.

**Isolated command** (`tests/phase09_properties.rs` lines 30-61):

```rust
    fn run(&self, args: &[&str]) -> Output {
        let root = self.directory.path();
        Command::new(env!("CARGO_BIN_EXE_eidetic"))
            .env_clear()
            .env("HOME", root.join("home"))
            .env("PATH", root.join("no-providers"))
            .env("XDG_CONFIG_HOME", root.join("config"))
            .env("XDG_STATE_HOME", root.join("state"))
            .current_dir(root)
            .stdin(Stdio::null())
            .args(args)
            .output()
            .unwrap()
    }

    fn json(&self, args: &[&str]) -> Value {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "history command failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        self.assert_screened(&output.stdout);
        serde_json::from_slice(&output.stdout).unwrap()
    }

    fn assert_screened(&self, bytes: &[u8]) {
        let text = std::str::from_utf8(bytes).unwrap();
        assert!(!text.contains(PRIVATE_MARKER));
        assert!(!text.contains(self.directory.path().to_str().unwrap()));
    }
```

**Configuration of generated cases** (`tests/phase09_properties.rs` lines 108-117):

```rust
proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn phase09_prop_cli_preserves_empty_and_partial_history(
        extra in prop::collection::vec((0usize..2, any::<bool>()), 0..4),
    ) {
```

For slow command cases, cap the count as `tests/phase10_properties.rs` lines 832-837 do:

```rust
    proptest! {
        #![proptest_config(ProptestConfig {
            cases: ProptestConfig::default().cases.min(3),
            failure_persistence: None,
            ..ProptestConfig::default()
        })]
```

Use the `Fixture::output` of Phase 10 (lines 74-99) where a run could hang. It has a 30 second limit. Name the tests with a shared prefix, such as `property_monitor_` and `property_prune_`, because CI selects by prefix.

---

### `tests/e2e_lifecycle.rs` (test, request-response)

**Isolated scan environment** (`tests/e2e_lifecycle.rs` lines 76-93):

```rust
/// An `eidetic scan` command that can see only paths under `root`.
#[cfg(unix)]
fn scan_command(root: &Path) -> Command {
    let mut command = taxonomy_command(root);
    command
        .current_dir(root.join("work"))
        .env("HOME", root.join("private-marker-home"))
        .env("PATH", root.join("stub_bin"))
        .env("XDG_RUNTIME_DIR", root.join("runtime"))
        .env("HOMEBREW_PREFIX", root.join("homebrew"))
        .env("RUSTUP_HOME", root.join("rustup"))
        .env("MISE_DATA_DIR", root.join("mise"))
        .env("FLATPAK_SYSTEM_DIR", root.join("flatpak-system"))
        .env("FLATPAK_USER_DIR", root.join("flatpak-user"))
        .env("FLATPAK_CONFIG_DIR", root.join("flatpak-config"))
        .arg("scan");
    command
}
```

Add a `monitor_command` with the same variables and without `.arg("scan")`. `taxonomy_command` (lines 61-74) sets `XDG_STATE_HOME`.

**Fake program with a call log** (`tests/e2e_lifecycle.rs` lines 151-182):

```rust
/// Writes a fake program that logs its name and arguments to `calls`, outside the home, and
/// then runs `body`. `body` uses shell built-ins only, because PATH holds nothing but fakes.
/// Write every fake before the first command starts.
#[cfg(unix)]
fn scan_fake(root: &Path, below_root: &str, name: &str, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    let program = root.join(below_root).join(name);
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    let log = root.join("calls");
    let script = format!(
        "#!/bin/sh\nprintf '%s\\n' \"{name} $*\" >> '{}'\n{body}\n",
        log.display()
    );
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
}

/// A shell command that prints `text`, which holds no single quote.
#[cfg(unix)]
fn scan_print(text: &str) -> String {
    assert!(!text.contains('\''));
    format!("printf '%s\\n' '{text}'")
}

/// The calls of all fakes since the last look, one line each.
#[cfg(unix)]
fn scan_calls(root: &Path) -> Vec<String> {
    let log = root.join("calls");
    let calls = fs::read_to_string(&log).unwrap_or_default();
    let _ = fs::remove_file(log);
    calls.lines().map(str::to_owned).collect()
}
```

A fake `systemctl` with state can only use shell built-ins, because `PATH` holds nothing but fakes. Keep enabled and active state in files written with redirections, and test them with `[ -e ]` or `read`. `scan_host` (lines 252-261) shows the JSON it must print for a scan.

**Directory that can be denied and restored** (`tests/e2e_lifecycle.rs` lines 408-437):

```rust
/// A directory without any permission until this is dropped. Drop it before the host, or the
/// cleanup fails.
#[cfg(unix)]
struct ScanDenied(PathBuf);

#[cfg(unix)]
impl ScanDenied {
    /// `None` when the current user can read the directory anyway, as root can.
    fn new(path: PathBuf) -> Option<Self> {
        let denied = Self(path);
        denied.set_mode(0o000);
        if fs::read_dir(&denied.0).is_ok() {
            eprintln!("skipped: this user can read a directory with mode 000");
            return None;
        }
        Some(denied)
    }

    fn set_mode(&self, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&self.0, fs::Permissions::from_mode(mode)).unwrap();
    }
}

#[cfg(unix)]
impl Drop for ScanDenied {
    fn drop(&mut self) {
        self.set_mode(0o700);
    }
}
```

`test_diff_cli_coverage_recovery` (lines 3357-3470) already runs deny, restore and remove on one projects root. It is the closest model for A3. `diff_inventory` and `snapshot_tree` prove that a command left the store unchanged.

---

### `src/scan/history/tests/*`, `src/monitor/tests.rs` (test, interruption)

**Interrupt at a named point and check the outcome** (`src/scan/history/tests.rs` lines 735-765):

```rust
#[test]
fn publication_after_replace_reports_uncertain_and_retains_committed_id() {
    let fixture = publication_fixture();
    let root = fixture.path();
    let writer = Writer::open_at(store(root)).unwrap();
    let projection = projection();
    let report = Report::new(&projection, &BTreeMap::new());
    let error = with_publication_probe(
        |event| {
            if matches!(event, PublicationBoundary::AfterReplace) {
                return Err("synthetic directory sync failure");
            }
            Ok(())
        },
        || {
            writer.publish(
                &projection,
                &report,
                &ScopeProofs::new(),
                Target::LocalUnassigned {},
                Some("uncertain"),
            )
        },
    )
    .unwrap_err();
    let id = error.strip_prefix("history.uncertain-commit id:").unwrap();
    let reader = Reader::open_at(store(root)).unwrap();
    assert_eq!(reader.catalog.captures.len(), 1);
    assert_eq!(reader.catalog.baselines[0].id, id);
    assert!(reader.read_capture(id).is_ok());
}
```

For a process that is killed, use `Process` in `src/scan/history/tests/publication.rs`: `start`, `wait_at`, `kill`, and a `run_child` that pauses in the probe. `publication_interrupted_writer_preserves_the_prior_view` (`tests.rs` lines 481-543) uses it and also shows the `history.busy` assertion. New case files need a `mod` line in `tests.rs` (lines 18-25). `FakeHost` and `Denied` in `src/scan/tests/support.rs` build hosts for collector tests.

---

### `.github/workflows/property-tests.yml` with its guard test (config)

**Job to copy** (`.github/workflows/property-tests.yml` lines 134-170):

```yaml
  # Keep the feature checks in parallel with the wildcard run.
  phase10-tests:
    runs-on: ubuntu-24.04
    timeout-minutes: 10
    env:
      CARGO_PROFILE_TEST_OPT_LEVEL: "1"
      # The wildcard job already runs the generated properties with the event's case count.
      PROPTEST_CASES: "1"
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          ref: ${{ github.event_name == 'schedule' && 'refs/heads/develop' || github.ref }}
          persist-credentials: false
      - name: Run Phase 10 selections
        shell: bash
        run: |
          set -e
          set -o pipefail

          run_selection() {
            local selection="$1"
            shift
            local results="$RUNNER_TEMP/phase10-$selection.log"
            cargo test --locked "$@" | tee "$results"
            if ! grep -Eq '^test result: ok[.] [1-9][0-9]* passed;' "$results"; then
              echo "::error::No Phase 10 tests passed for $selection"
              exit 1
            fi
          }

          run_selection diff-properties --test phase10_properties -- --test-threads=1 property_diff_
          run_selection edit-properties --test phase10_properties -- --test-threads=1 property_edit_
          run_selection diff-cli --test e2e_lifecycle -- --test-threads=1 test_diff_cli_
          run_selection edit-cli --test e2e_lifecycle -- --test-threads=1 test_profiles_edit_cli_
          run_selection screened-selection --bin eidetic -- --test-threads=1 diff_screened_selection
          run_selection publication-boundaries --bin eidetic -- --test-threads=1 edit_publication_boundaries
          run_selection ci-guards --bin eidetic -- --test-threads=1 phase10_ci_guards
```

**Selections that the guard test expects** (`src/profiles/tests.rs` lines 5-20):

```rust
const WORKFLOW: &str = include_str!("../../.github/workflows/property-tests.yml");
const STEP: &str = "      - name: Run Phase 10 selections\n";
const SUCCESS: &str = "test result: ok. 1 passed; 0 failed; 0 ignored";

pub(crate) const SELECTIONS: [(&str, &str); 7] = [
    (
        "diff-properties",
        "test --locked --test phase10_properties -- --test-threads=1 property_diff_",
    ),
    (
        "edit-properties",
        "test --locked --test phase10_properties -- --test-threads=1 property_edit_",
    ),
    (
        "diff-cli",
        "test --locked --test e2e_lifecycle -- --test-threads=1 test_diff_cli_",
```

- Copy the whole guard: `SELECTIONS`, `workflow_script` and `run_workflow` in `src/profiles/tests.rs`, and `phase10_ci_guards` in `src/profiles/mod.rs` lines 350-385, which also disables each guard once as a failing control. Its step name and log names contain "Phase 10" and `phase10-`.
- The wildcard step picks up `phase11_properties` by name. A renamed file would drop out silently, so also select it by name, as Phase 10 does with `--test phase10_properties`.
- Keep `--test-threads=1`. The workflow explains why for fake executables (lines 95-97), and `history.busy` has appeared in parallel Cargo tests for an unknown reason (#38).
- Whether the new job is a required check is a repository setting. It was not checked here.

---

### `docs/SPECIFICATION.md`, `DECISIONS.md` (documentation)

- **Section 2.4:** the reason table (lines 258-281), the two link paragraphs, the JSON keys (line 306) and "The scan saves, sends and schedules nothing" (line 196), which stays true for `eidetic scan`.
- **Section 2.5:** the command examples and the storage bounds. `history_docs_cases.rs` checks exact phrases, parses each example with clap and checks the constants in `store.rs`. Add the prune command, the 80% warning and the behavior of older binaries there, with matching assertions.
- **Section 2.6:** line 393 says ambiguous fields may be withheld. #46 and #45 change that text.
- **New section for `eidetic monitor`:** the history test ends Section 2.5 at the next `## 3.`, so its text includes 2.6 and any later 2.x section. A phrase in the new section could satisfy a history assertion by accident.
- **`DECISIONS.md`** lines 12-13: change the two PENDING rows, in the existing table format.

## Shared Patterns

### Error codes
**Source:** `src/scan/history/mod.rs` lines 22-25 and `src/main.rs` lines 105-110
**Apply to:** every new command and module

Errors are fixed dotted codes such as `history.busy`. They go to stderr, and the exit code is 2. Map every I/O error with `map_err(|_| CODE)` and never print the cause, a path or input. Use a `monitor.` prefix for the new module.

### Output
**Source:** `src/scan/history/mod.rs` lines 258-265
**Apply to:** `monitor` and `history prune`

```rust
pub(super) fn list(format: ScanFormat, writer: &mut dyn Write) -> Result<(), &'static str> {
    let reader = store::Reader::open()?;
    let rendered = report::Listing::new(&reader.catalog)?.render(format)?;
    writer
        .write_all(rendered.as_bytes())
        .and_then(|()| writer.flush())
        .map_err(|_| "history.output-error")
}
```

Render the whole report before writing. JSON is one line with `schema_revision` and a final newline.

### External programs
**Source:** `src/scan/host.rs` lines 97-139 and `src/process.rs` lines 197-228
**Apply to:** `src/monitor/units.rs`

Use fixed arguments, no shell, a cleared environment, a time limit and output limits. Check `truncated` before parsing.

### Private files
**Source:** `src/scan/history/store.rs` lines 246-273 and 426-477
**Apply to:** `src/monitor/state.rs` and prune

Files are `0600`, directories `0700`, owned by the user and not links. Write to a staged file, sync it, rename it and sync the directory. The writing order is the crash guarantee, so test each boundary.

### Linux only
**Source:** `src/scan/mod.rs` lines 5-6 and 265-271
**Apply to:** the monitor module, prune and reconciliation

Gate the module with `#[cfg(target_os = "linux")]` and return a fixed unsupported code elsewhere. Gate the tests too, as `tests/phase09_properties.rs` line 2 does.

### Failing controls
**Source:** `src/profiles/mod.rs` lines 372-384 and `src/profiles/evidence.rs` lines 1131-1142
**Apply to:** every guard in D-20

Each test also runs with the guard disabled and requires the bad result to get through.

## No Analog Found

| Part | Role | Data Flow | Reason |
|------|------|-----------|--------|
| systemd unit text | config | event-driven | The repository has no unit files. Use the texts in RESEARCH.md, "Code Examples". They passed a syntax check and were never started |
| Gap transitions and run state in `src/monitor/state.rs` | model | event-driven | No state machine of this kind exists. Use RESEARCH.md, Patterns 5 and 6. The file handling has an analog |

Two parts of files that do have an analog are also new: removing files only when they are still Eidetic's own, and changing units through `systemctl`. The existing code only lists them.

## Metadata

**Analog search scope:** `src/scan`, `src/scan/history`, `src/profiles`, `src/process.rs`, `src/sync/state.rs`, `src/cli`, `src/main.rs`, `tests`, `.github/workflows`, `docs`
**Files read, in full or in part:** about 35
**Not done:** nothing was compiled or run. The traps come from reading the code.
**Pattern extraction date:** 2027-01-02
