# Phase 06 — Profiles and targets pattern map

**Mapped:** 2026-12-13
**Source:** tracked files in the Phase 06 worktree

Paths under `src/profiles/` describe suggested responsibilities. The planner can keep small responsibilities together. The optional fixture and documentation rows apply if the plan creates those files.

## File Classification

| Proposed file | Role | Data flow | Closest local analog | Match quality |
| --- | --- | --- | --- | --- |
| `src/cli/mod.rs` | Controller arguments | Request-response | `src/cli/mod.rs:17–51` | Exact |
| `src/main.rs` | Controller routing and exit | Request-response | `src/main.rs:65–76` | Exact |
| `src/profiles/mod.rs` | Domain entry and report adapter | Validate, transform, render | `src/taxonomy/mod.rs:125–199` | Role and flow |
| `src/profiles/input.rs` | Declaration reader | Local file input and typed decode | `src/manifest/mod.rs:6–19,292–305` | Partial |
| `src/profiles/resolve.rs` | Revision and target model | Index, validate references, resolve | `src/taxonomy/relationships.rs:151–181` | Partial |
| `src/profiles/preview.rs` | Parent update preview | Pure three-input transform | `src/sync/merge.rs:7–34,154–190` | Partial |
| `tests/e2e_lifecycle.rs` | CLI contract test | Process input and output verification | `tests/e2e_lifecycle.rs:58–70,87–142,454–476` | Exact |
| Synthetic fixture declarations, inline in the tests or in a planner-selected fixture file | Test data | Finite input loaded by the real command | `src/taxonomy/fixtures.rs:1–23` | Role match |
| `README.md` if documenting the provisional command | User reference | Command discovery | `README.md:7–14,56–66` | Role match |

## Pattern Assignments

### CLI registration and routing

In `src/cli/mod.rs:17–51`, `Taxonomy(TaxonomyCommands)` adds a dedicated subcommand and `TaxonomyCommands` nests the action through `#[command(subcommand)]`. The output format uses a typed `ValueEnum`.

```rust
#[arg(long, value_enum, default_value = "text")]
format: TaxonomyFormat,
```

In `src/main.rs:65–76`, `Cli::parse()` feeds the command match and the taxonomy arm sends failures to stderr. Reuse the thin dispatch pattern for the profile adapter. Define the outcome for a valid preview that reports conflicts separately from invalid input. Preserve existing command parsing and exit behavior.

```rust
if let Err(error) = taxonomy::run_demo(format) {
    eprintln!("{error}");
    std::process::exit(EXIT_HARD_FAILURE);
}
```

### Declaration input and typed revision graph

`src/manifest/mod.rs:6–19` uses typed serde input with explicit unknown-field rejection. `src/manifest/mod.rs:292–305` deliberately constructs a diagnostic instead of displaying the parser error that includes source text. Reuse the strict-decode and controlled-error patterns for a caller-selected declaration. Profile input has its own schema, and the planner should specify file limits and non-regular input handling for the bounded reader.

```rust
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, default)]
pub struct UdeManifest {
```

`src/taxonomy/relationships.rs:151–181` indexes declared objects in ordered collections, rejects duplicate declarations, and stops before resolving derived edges when declarations are invalid.

```rust
if capabilities.insert(capability.id, report).is_some() {
    issues.insert("taxonomy.duplicate-capability");
}
```

Use the checked-index pattern for full revision pairs and targets, and check assignment and historical references against that index. Keep explicit omission, no local operation, and explicit set distinct. `src/taxonomy/identity.rs:225–250` supplies the companion pattern for suppressing the whole result on a candidate identity error. The new domain owns general profile and target identities and should remain separate from the UDE sync state format documented in `src/sync/state.rs:47–64`.

### Preview, report and fixtures

`src/sync/merge.rs:7–34` receives base, local and incoming values by reference and returns a typed outcome. Its tests cover disjoint, incompatible and matching edits at `src/sync/merge.rs:154–190`. Carry the three-input shape and assertion pattern into the profile preview. Profile inputs are typed setting intents, and their comparison follows the compatibility table in Phase 06 research.

```rust
let base = "a=1\nb=1\n";
let local = "a=2\nb=1\n";
let upstream = "a=3\nb=1\n";
```

For reports, `src/taxonomy/mod.rs:154–196` validates the entire report, sorts it, renders both formats from that report and writes only after rendering succeeds.

```rust
let output = render(batches, format)?;
writer
    .write_all(output.as_bytes())
    .map_err(|_| "taxonomy.write-failed")
```

Use opaque synthetic subjects as in `src/taxonomy/fixtures.rs:7–23`. For Phase 06, the caller-facing input path also needs ordinary test fixtures with arbitrary declared IDs. This proves that the executable command resolves user-supplied intent and is independent of the demonstration names.

### Real binary regression tests

`tests/e2e_lifecycle.rs:58–70` uses the built binary, a private working directory and isolated home and XDG values. Its taxonomy test reads structured JSON and exercises the default text route and bad arguments at `tests/e2e_lifecycle.rs:87–142`.

```rust
let mut command = ude_command(env!("CARGO_BIN_EXE_ude"));
```

`tests/e2e_lifecycle.rs:454–476` tests output stability and the read-only boundary together. Its helper at `tests/e2e_lifecycle.rs:3680–3693` records paths and file bytes. Plant the declaration and history controls before taking the first snapshot, and add semantic assertions for target pins and history. Adjust one input per negative control to distinguish rejected cycles, incompatible edits and omissions from unrelated failures.

```rust
let before = snapshot_tree(root.path());
// Run the CLI and check its output.
assert_eq!(snapshot_tree(root.path()), before);
```

## Shared Patterns

- Verify declared identifiers before they appear in a result and report generic diagnostics for unsafe input. `src/taxonomy/relationships.rs:262–266` checks both the error and empty stdout.
- Use ordered maps or explicit sorting for stable text and JSON. Compare setting intent independently from its provenance and carry exact revision origin through both formats.
- Follow `.config/nextest.toml:3–8` for JUnit-backed evidence. A RED check must select its test and fail the specific assertion before the behavior is implemented.

## No Close Analog

The current source has no profile revision inheritance resolver, independent target assignment history, or typed profile update preview. The analogs above cover declaration checking, deterministic reporting, and comparison shape. The Phase 06 context and research define the behavior for these new responsibilities.
