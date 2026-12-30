# Phase 9: Snapshots and history - Pattern Map

**Mapped:** 2026-12-30

**Source:** workspace/denniyahh, `95266c9`

**Files classified:** 20 production, test and documentation paths, including seven proposed history and test paths.

## File Classification

Proposed paths name responsibilities. The planner can keep adjacent concerns in one module where the implementation stays small.

| New or modified file | Role | Data flow | Closest tracked analog | Match |
| --- | --- | --- | --- | --- |
| `src/scan/history/mod.rs` | service | request-response | `src/profiles/mod.rs`, `src/scan/mod.rs` | Role |
| `src/scan/history/store.rs` | store | file I/O | `src/sync/state.rs`, `src/sync/mod.rs` | Partial |
| `src/scan/history/codec.rs` | model | serialized transform | `src/records/live.rs`, `src/profiles/input.rs` | Role |
| `src/scan/history/scope.rs` | model | evidence transform | `src/scan/coverage.rs`, `src/scan/projects.rs`, `src/scan/engine.rs` | Partial |
| `src/scan/history/report.rs` | component | output transform | `src/scan/report.rs` | Exact |
| `src/scan/history/tests.rs` | test | file I/O | `src/sync/mod.rs` lock tests, `src/sync/state.rs` state tests | Partial |
| `src/scan/history/compare.rs` | service | transform | `src/records/model.rs` | Role |
| `src/cli/mod.rs` | controller | request-response | Existing `ScanArgs` and `ProfilesCommands` | Exact |
| `src/main.rs` | controller | request-response | Existing `Commands::Scan` and `Commands::Profiles` | Exact |
| `src/scan/mod.rs` | service | batch acquisition | Existing `run_with` | Exact |
| `src/scan/coverage.rs` | model | per-scope transform | Existing `Collected` constructors | Exact |
| `src/scan/engine.rs` | service | bounded batch | Existing `Budget::allow` | Exact |
| `src/scan/host.rs` | utility | file I/O | Existing `read_regular` | Exact |
| `src/scan/tools.rs` | service | receipt and directory I/O | Existing Homebrew collection | Exact |
| `src/scan/projects.rs` | service | directory walk | Existing `projects` and `Labels` | Exact |
| `src/profiles/mod.rs` | service | request-response | `src/profiles/input.rs`, `src/profiles/resolve.rs` | Exact |
| `src/scan/tests/tools.rs` | test | fixture-based batch | Existing Homebrew receipt fixtures | Exact |
| `tests/e2e_lifecycle.rs` | test | CLI subprocess | Existing `test_scan_cli_directories_round_trip` | Exact |
| `tests/phase09_properties.rs` | test | generated transitions | `tests/phase08_properties.rs` | Exact |
| `.github/workflows/property-tests.yml` | config | CI batch | Existing Phase 8 named-target guard | Exact |
| `docs/SPECIFICATION.md` | documentation | CLI contract | Existing section 2.4 | Exact |

## Pattern Assignments

### History entry points, scan reuse and reports

- `src/cli/mod.rs:18-59,61-85` groups arguments with `#[derive(Args)]` and nested verbs with `#[derive(Subcommand)]`. It validates scan selectors with `value_parser = crate::scan::parse_selector` and defines output choices with `ValueEnum`. Follow this wiring for explicit save and typed history selectors.
- `src/main.rs:69-92` maps fixed domain errors to stderr and `EXIT_HARD_FAILURE`. Follow that dispatch pattern for history. Keep validation of mode, profile and target dependencies ahead of acquisition or a write.
- `src/scan/mod.rs:220-255` is the collection/render seam. The `BTreeMap`s preserve scope order, and the selected collector data crosses `project_scan` before formatting. Carry one finalized evidence value from this seam to the report and the opt-in save path.

```rust
let projection = project_scan(items, coverage, env.captured_at)?;
let report = report::Report::new(&projection, &reasons);
let rendered = match args.format {
    ScanFormat::Text => report.text(),
    ScanFormat::Json => report.json()?,
};
```

- `src/scan/report.rs:44-100` illustrates a safe shared report model. The typed coverage row contains the source, status, reasons and omission summary. The item view borrows `SafeId` and `LiveState`. Build a history report from one validated comparison result, including provenance and coverage gaps, for both formats.
- `docs/SPECIFICATION.md:195-204,298-314` documents the current command, report fields and exit behavior. Use the same conventions for explicit writes and the history commands.

### Store staging, validation and concurrent writers

- `src/sync/state.rs:271-306` constructs a same-directory staging file using `tempfile::NamedTempFile::new_in(&eidetic_dir)`, writes serialized bytes with `write_all` and uses owner-only permissions for a new state file. `StagedState::commit` at lines 102–124 shows the replacement boundary and write-target revalidation. For history, follow the separate body/catalog publication ordering in research, including data and directory synchronization.
- `src/sync/mod.rs:589-645` ties writer lock lifetime to the owned file and handles contention separately from underlying errors. Its open mode keeps the lock file stable and its wait has a deadline. Use typed history diagnostics and a private fixed lock path. The sync implementation's paths and system error text are specific to its own diagnostics.

```rust
let file = std::fs::OpenOptions::new()
    .read(true)
    .write(true)
    .create(true)
    .truncate(false)
    .open(lock_path)
```

- `src/sync/mod.rs:10654-10702` supplies lock test controls. A contender sees `TryLockError::WouldBlock`, and a separate test checks a bounded acquisition failure. Use disposable paths and exercise a second process for the history publication boundary.
- `src/scan/mod.rs:74` already uses `directories::BaseDirs` for user paths. The dedicated history directory and its state-root rules come from research. The existing sync files are separate project data.
- `src/profiles/input.rs:199-227` demonstrates bounded reads, verified regular-file checks, strict deserialization and fixed errors. Apply equivalent validation in `src/scan/history/codec.rs`. Validate record keys, limits, versions, duplicate entries and reference membership before returning a loaded view. Reuse the checked identifier construction and canonical evidence rules in `src/records/live.rs:223-237,535-563`. History path checks also need to account for symlinks and replacements at the store boundary.

### Checked records, profile pins and historical comparison

- `src/records/mod.rs:29-51` runs the production sanitizer at the raw-to-checked boundary. `src/records/live.rs:223-237,535-563` defines the private `SafeId` constructor, checked scope outcomes and `ScanProjection`. Preserve the boundary when loading as well as writing. Store identity and provenance in the snapshot envelope so the reproducible item bytes keep their established meaning.
- `src/profiles/input.rs:63-75,199-209` validates each member of a `RevisionRef`. `src/profiles/resolve.rs:15-39,101-118` verifies pins in the catalog and exposes the exact target assignment. Use those validated IDs for the capture and keep the declaration path, labels, entries and full target history out of persisted metadata.
- `src/records/model.rs:276-280,386-409,444-466` checks contract axes, performs a deterministic merge over the union of checked keys and guards absence on the missing side.

```rust
(None, Some(_)) if before.confirms_absence(key) => changes.added += 1,
(Some(_), None) if after.confirms_absence(key) => changes.removed += 1,
_ => changes.uncertain += 1,
```

- Add live scope equivalence before aligning keys. The original fixture's completeness check only establishes absence within its own scope model. Reuse the canonical payload at `src/records/model.rs:283-289,371-383` for compatible content, and use the persisted evidence for scope identity and the independent capture ID.

### Coverage, source identity and unstable receipts

- `src/scan/coverage.rs:79-129` keeps item-bearing results in complete or partial variants and uses ordered, typed reasons. Use the final post-screening coverage to select last-complete updates. Persist a complete empty scope, and leave previous pointers available for incomplete or unprovable scopes.
- `src/scan/projects.rs:71-117,147-165,200-230` walks a sorted set containing nested roots. Its display labels number outermost roots separately. Capture compatibility for the full observed population at collection time. Equal display labels can refer to different roots. `src/scan/mod.rs:139-159` also shows configurable host paths whose effective source can change between scans.
- `src/scan/engine.rs:24-44,58-67` supplies one `Budget` per scope with a single deadline. `src/scan/host.rs:184-202` supplies a bounded regular-file read, and `src/scan/tools.rs:46-51,242-249` identifies the Homebrew receipt call. Put transient handle/path stability checks around that existing read and retain the deadline and aggregate work allowance through the retry. A churn failure reports uncertainty through the typed reason.

```rust
let left = self.deadline.saturating_duration_since(Instant::now());
if left.is_zero() {
    Err(CoverageReason::TimedOut)
} else {
    Ok(cap.min(left))
}
```

### Disposable controls and required property coverage

- `src/scan/tests/tools.rs:14-50` uses `FakeHost` and installed receipt fixtures. Its partial-receipt examples at lines 241 and 291 show an affected item coexisting with a typed coverage gap. Inject a predictable mutation around the actual read boundary for retry tests.
- `tests/e2e_lifecycle.rs:63-129,1565-1596` exercises `CARGO_BIN_EXE_eidetic` with a disposable home and working directory, checks both renderers and asserts a private marker is absent. For saved capture controls, also set a disposable XDG state root and inspect the committed store. Check the pre-publication interruption with an independent reader and repeat an old comparison after later saves and profile edits.
- `tests/phase08_properties.rs:3-38` includes production source modules by path so properties exercise actual transitions in the binary-only crate. The required workflow at `.github/workflows/property-tests.yml:29-58` runs the `*_properties` glob and checks nonzero counts. The Phase 8 named-target step catches accidental loss of the filename as well.

## Shared Patterns

- Keep path and selector validation at the command or filesystem boundary. Fixed error codes make diagnostics useful without exposing provider text or private paths.
- Use ordered collections for normalized input, coverage and report changes. Keep reader provenance pinned to the snapshot and catalog it actually opened.
- Check that a regression control fails at the intended boundary by removing the relevant guard. Use separate fixture evidence for process interruption and for any stronger durability claim.

## No Direct Repository Analog

The existing sync publisher demonstrates a single staged replacement and writer coordination. The history protocol adds a private immutable body namespace, a catalog that commits multiple references together, post-publication uncertainty reporting and a reader view across that boundary. For those details use `09-RESEARCH.md` and the Phase 9 interruption controls. The repository also lacks a direct analog for private population compatibility across captures. Keep unknown identity representable and use the research policy.

## Metadata

Verified listed analogs are tracked. Search scoped to `src/cli`, `src/main.rs`, `src/scan`, `src/records`, `src/profiles`, `src/sync`, `tests`, the property workflow and the CLI specification.
