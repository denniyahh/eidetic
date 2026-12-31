# Phase 10 • Semantic diffs and profile editing — Pattern Map

**Mapped** 2026-12-31 on `workspace/denniyahh` at `b86b072`
**Files analyzed** 16 proposed implementation, test and documentation files
**Analogs found** 15 / 16 (12 exact, 3 role matches)

The operator approved additive `eidetic diff` and `eidetic profiles edit`, versioned JSON, preview by default and explicit save to a fresh declaration file. Preserve existing commands and formats (`STATE.md` lines 158–159). New module names below are suggestions. Keeping comparison and editing under profiles gives both access to its `pub(super)` types.

## File Classification

| New/modified file | Role | Data flow | Closest tracked analog | Match quality |
|---|---|---|---|---|
| `src/cli/mod.rs` | config | request-response | `src/cli/mod.rs` 18–36, 106–131 | exact |
| `src/main.rs` | controller | request-response | `src/main.rs` 69–84 | exact |
| `src/profiles/mod.rs` | controller | request-response | `src/profiles/mod.rs` 64–131 | exact |
| `src/profiles/input.rs` | model | file-I/O | `src/profiles/input.rs` 13–33, 83–128, 179–239 | role-match |
| `src/profiles/diff.rs` (new) | service | transform | `src/profiles/resolve.rs` 101–173 | role-match |
| `src/profiles/edit.rs` (new) | service | transform | `src/profiles/preview.rs` 129–196, 251–292 | role-match |
| `src/profiles/save.rs` (new) | service | file-I/O | `src/scan/history/store.rs` 426–476, 618–623 | exact |
| `src/scan/mod.rs` | controller | request-response | `src/scan/mod.rs` 253–274 | exact |
| `src/scan/history/mod.rs` | service | file-I/O | `src/scan/history/mod.rs` 265–286 | exact |
| `src/scan/history/compare.rs` | service | transform | `src/scan/history/compare.rs` 128–236 | exact |
| `src/profiles/evidence.rs` (proposed mapping boundary) | model | transform | — | none |
| `tests/phase10_properties.rs` (new) | test | batch | `tests/phase09_properties.rs` 4–60 | exact |
| `tests/e2e_lifecycle.rs` | test | request-response | `tests/e2e_lifecycle.rs` 439–459, 1640–1647 | exact |
| `.github/workflows/property-tests.yml` | config | batch | `.github/workflows/property-tests.yml` 59–71, 95–129 | exact |
| `README.md` | documentation | request-response | `README.md` 74–80 | exact |
| `docs/SPECIFICATION.md` | documentation | request-response | `docs/SPECIFICATION.md` 339–346, 358–364 | exact |

## Pattern Assignments

### CLI and dispatch · D-01, D-05, D-07

Extend `Commands` and `ProfilesAction` in place. Keep `--profile=-team` and text defaults. Mirror the history arm in `main` and dispatch edit in `profiles::run`. Handle parser failures for both new paths before clap can echo rejected arguments. Preserve help, version and legacy diagnostics.

`src/cli/mod.rs` lines 1–3

```rust
use crate::scan::Selector;
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;
```

`src/main.rs` lines 73–78

```rust
cli::Commands::History(command) => {
    if let Err(error) = scan::run_history(command.action) {
        eprintln!("{error}");
        std::process::exit(EXIT_HARD_FAILURE);
    }
}
```

### Saved evidence · D-01 to D-03

Keep the Linux gate and `history.unsupported` in scan. Expose owned, screened rows through a narrow adapter. Pure declaration paths must work without a history store. Resolve both selectors against one catalog, reading equal IDs once (lines 277–281).

`src/scan/history/mod.rs` lines 271–276

```rust
let before_selector = Selector::parse(before)?;
let after_selector = Selector::parse(after)?;
let reader = store::Reader::open()?;
let before_id = before_selector.resolve(&reader.catalog)?;
let after_id = after_selector.resolve(&reader.catalog)?;
let before = reader.read_capture(before_id)?;
```

Share the scope checks and `align_records` **before** the old `.filter_map` at line 197. Leave its change-only projection intact. The following early returns and line 236 discard evidence needed for side-by-side comparisons and equal-version explanations.

`src/scan/history/compare.rs` lines 202–205

```rust
let scope = coverage.get(&at)?;
if !matches!(scope.gap, None | Some(Gap::IncompleteCoverage)) {
    return None;
}
```

Keep population proofs private. Require comparable populations and complete coverage on the absent side before inferring absence (lines 143–172, 216–235). Show separate facts across targets, known changes beside gaps and no inferred temporal removals across targets.

### Intent and reasons · D-02 to D-05

`src/profiles/resolve.rs` lines 146–152

```rust
let ancestry = catalog.ancestry(revision)?;
let mut effective = BTreeMap::new();
for origin in ancestry.into_iter().rev() {
    for entry in &catalog.revisions[origin].entries {
        effective.insert(&entry.key, (&entry.operation, origin));
    }
}
```

Resolve assignments through `resolve_target` and historical intent through the capture’s exact profile and revision (`src/scan/history/mod.rs` lines 39–48). Attribute matching declarations as supplied evidence. Missing or unassigned intent leaves facts visible with unknown reasons. Mark selected alternatives hypothetical.

Join the union of effective keys with states and origins intact. For observed facts use the capture target plus the full `LiveKey` (`src/records/live.rs` lines 485–501) and field. Evaluate each side independently. A matching pin explains intent, a proven contradiction supports drift, substitution requires explicit correspondence and extras require known unmanaged status. Keep ambiguous observations unknown and ineligible for adoption.

### Successor and impact · D-06, D-07

`src/profiles/input.rs` lines 184–191

```rust
let operation = match (entry.op, entry.value) {
    (OperationTag::Set, Some(value)) => {
        validate_token(&value)?;
        LocalOperation::Set(value)
    }
    (OperationTag::Omit, None) => LocalOperation::Omit,
    _ => return Err(INVALID_INPUT),
};
```

Keep ordered declaration vectors before building the catalog. Append a fresh revision from the destination’s **local** entries and original parent. Copy one safe value, require strict ancestor membership for promotion, drop the local entry for revert or write a valueless omit. Serialize declaration fields `key/op/value`, skip absent labels and validate the complete candidate through the strict reader and catalog again. Keep all earlier revisions, unrelated entries, assignments and ordered history intact.

`src/profiles/preview.rs` lines 155–160

```rust
fn charge(remaining: &mut usize, units: usize) -> Result<(), &'static str> {
    *remaining = remaining
        .checked_sub(units)
        .ok_or("profiles.preview-too-large")?;
    Ok(())
}
```

Reuse immediate-child conflict analysis and the descendant index. Count expansion against the existing 10,000-unit precedent. Include direct target pins and transitive descendants even without assignments. Compare full states and origins because `PreviewState::value` at lines 79–83 collapses absent and omitted. Show missing dependencies as unknown and separate hypothetical advances from unchanged pins. Leave conflicts unresolved and independent copies untouched.

### Fresh declaration publication · D-07

`src/scan/history/store.rs` lines 426–432

```rust
fn temporary(dir: &Path) -> Result<tempfile::NamedTempFile, &'static str> {
    tempfile::Builder::new()
        .prefix(".stage-")
        .rand_bytes(24)
        .tempfile_in(dir)
        .map_err(|_| IO)
}
```

`src/scan/history/store.rs` lines 622–623

```rust
body.persist_noclobber(body_path).map_err(|_| IO)?;
sync(&bodies)?;
```

Stage only on explicit save. Re-read and recompute the reviewed proposal, including exact inputs, evidence, impact and candidate bytes. Reject stale or ambiguous edits. Bound serialized output to 1 MiB, flush, sync and publish those same checked bytes exclusively. Reject source aliases, existing paths, symlinks and races. Adapt the Unix permission check for portability. Omit the history catalog replacement at line 626. Distinguish failures after installation from refusal before creation.

### Tests, workflow and documentation

`tests/phase09_properties.rs` lines 32–42

```rust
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
```

Use `proptest::prelude::*` (line 4). Keep declaration cases portable and gate saved fixtures on Linux. Generate ancestry and operation sequences, then verify replay, preservation and rejection after changing one bound input. Use explicit controls for denied versus restored coverage, changed slot or mapping, same compiler with distinct pins, conflicts, stale proposals, symlinks and competing creates. Reopen saved files through the existing resolver.

`tests/e2e_lifecycle.rs` lines 453–459

```rust
fn assert_profiles_error(output: Output, code: &str) {
    assert_eq!(output.status.code(), Some(2), "{}", outputs(&output));
    assert!(output.stdout.is_empty(), "{}", outputs(&output));
    let diagnostic = String::from_utf8(output.stderr).unwrap();
    assert!(diagnostic.starts_with(code), "{diagnostic}");
    assert!(diagnostic.len() <= 128 && !diagnostic.contains("private-marker"));
}
```

Prove the private marker is present in the fixture, then check text, JSON, diagnostics and published bytes. Test the two CLI families separately. Retain the CI pipeline failure check and require positive pass counts independently for `phase10_properties`, `test_diff_cli_`, `test_profiles_edit_cli_` and each new binary filter. Exercise empty selection and failure after printed successes.

`.github/workflows/property-tests.yml` lines 64–71

```bash
set -e
set -o pipefail
results="$RUNNER_TEMP/phase09-properties.log"
cargo test --locked --test phase09_properties | tee "$results"
if ! grep -Eq '^test result: ok[.] [1-9][0-9]* passed;' "$results"; then
  echo "::error::No Phase 9 property tests passed"
  exit 1
fi
```

Follow the README’s dash-prefixed examples and conflict exit behavior. Extend the specification’s selector examples and coverage rules with a worked comparison, preview, explicit fresh save and reopen. Record invariant coverage in phase verification during execution.

## Shared Patterns

**Boundary checks.** Adapt `src/profiles/mod.rs` lines 41–62 for both commands. Token shape alone cannot establish safety. Screen identifiers, values and all copied content before reporting, creating a preview token or writing. Return fixed errors. No session or remote authentication applies.

`src/profiles/mod.rs` lines 48–61

```rust
let sanitizer = crate::sanitizer::Sanitizer::new();
for token in [target_id, profile_id, revision_id] {
    input::validate_token(token)?;
    if sanitizer
        .scan_bytes(
            token.as_bytes(),
            std::path::Path::new("history/profile-pin"),
        )
        .is_some()
    {
        return Err("profiles.invalid-input");
    }
}
Ok(())
```

**Rendering.** Use one screened report per command, including schema revision, sources, coverage and reasons. Filter by stable identity or reason, retain relevant gaps and compute displayed counts once. Keep matches separate from change counts. Write only after validation.

`src/profiles/mod.rs` lines 115–119

```rust
let report = preview_updates(&catalog, &pinned, &proposed)?;
match format {
    ProfilesFormat::Text => render_preview_text(&report),
    ProfilesFormat::Json => render_json(&report)?,
}
```

## No Analog Found

| File | Role | Data flow | Gap |
|---|---|---|---|
| `src/profiles/evidence.rs` | model | transform | No established profile-key to collector-field mapping. Follow the operator decision on the proposed public input in `10-RESEARCH.md` before adding syntax. Never infer mappings from names or change the declaration format. |

Existing staging covers publication only. The exact preview check needs new tests binding every relevant input, including unrelated overrides, independently of output format.

## Metadata

Screened 81 tracked Rust paths under `src/` and `tests/` by name and size. Checked targeted excerpts in 16 tracked files including the workflow, README and specification. Extraction date 2026-12-31. Static inspection only.
