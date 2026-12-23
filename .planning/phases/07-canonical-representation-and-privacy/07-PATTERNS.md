# Phase 07 — Canonical representation and privacy pattern map

- **Mapped** 2026-12-23
- **Source baseline** `b66a0f63fc0bf22146b5e312c87401b1e8c4a315`
- **Coverage** Eight proposed files or wiring points. Six have close local patterns and two have partial patterns.

## File Classification

Paths under `src/records/` are planning placeholders. The research leaves the precise module split and fixture entry point to the planner.

| New or modified path | Role | Data flow | Closest tracked analog | Match |
| --- | --- | --- | --- | --- |
| `src/records/privacy.rs` | Utility | Transform | `src/taxonomy/classification.rs`, `src/sanitizer/mod.rs` | Close for typed references and safe screening findings |
| `src/records/canonical.rs` | Model | Transform | `src/taxonomy/identity.rs`, `src/sync/mod.rs` | Close for checked ordering keys and hashing a byte slice |
| `src/records/report.rs` | Service | Transform | `src/taxonomy/mod.rs` | Close for one report rendered as text or JSON |
| `src/records/mod.rs` | Service | Batch | `src/taxonomy/mod.rs` | Close for private orchestration and a writer boundary |
| `src/records/fixtures.rs` | Test | Batch | `src/taxonomy/fixtures.rs`, `tests/e2e_lifecycle.rs` | Close for typed synthetic inputs and isolation assertions |
| `src/main.rs` | Config | Batch | `src/main.rs` | Close for module registration and binary test harness wiring |
| `tests/phase07_properties.rs` | Test | Batch | `src/sync/mod.rs`, `tests/e2e_lifecycle.rs` | Partial. Bounded property strategies and standalone integration targets exist separately |
| `.github/workflows/property-tests.yml` | Config | Batch | `.github/workflows/hygiene.yml`, `.github/workflows/supply-chain.yml` | Partial. Workflow setup exists and the dedicated runner is a local gap |

## Pattern Assignments

### Safe projection and retention — `src/records/privacy.rs`

Take the closed input token shape from `src/taxonomy/classification.rs:35–55` and the checked conversion from lines 245–255. Evidence remains typed across conversion in `src/taxonomy/mod.rs:16–31`.

```rust
match token {
    InputToken::Reference(reference) => Ok(reference.label().to_owned()),
    InputToken::Synthetic(_) if reference_only => Err("taxonomy.unsafe-reference"),
    InputToken::Synthetic(value) => normalize_identifier(value, name_case),
}
```

In Phase 07, select approved metadata before constructing a safe output type. Give sensitive fields an omission or typed reference derived from approved metadata. The `safe_token` predicate in `src/taxonomy/classification.rs:226–242` validates identifier syntax. Field meaning, provenance and eligibility need their own checks before keys or records can be emitted.

Reuse `crate::sanitizer::Sanitizer` and `std::path::Path` for supplemental screening. The interface takes raw bytes and a relative name used by path-scoped checks (`src/sanitizer/mod.rs:237–256`). The existing diagnostic value contains only the rule and line (`src/sanitizer/mod.rs:15–30`).

```rust
pub struct Finding {
    pub rule: String,
    pub line: usize,
}
```

Use an approved synthetic relative name and map findings to bounded omission reasons. For retention, require artifact selection, explicit policy and eligible content before scanning. Create the retained bytes and their digest only after screening passes. Test the real scanner binding in the binary unit harness and inspect the actual fixture sink. The existing scanner API supplies the screening step. The two-input retention decision is new phase behavior.

### Canonical representation and digest — `src/records/canonical.rs`

Reuse the key semantics in `src/taxonomy/identity.rs:53–60`. The example imports `serde::Serialize` and `std::collections::BTreeSet` at lines 5–6 and rejects duplicate checked keys at lines 225–250.

```rust
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(super) struct InstallationKey {
    component: ComponentId,
    target: TargetId,
    scope: ScopeId,
    provider: ProviderId,
    slot: SlotId,
}
```

In the checked indexing loop, `!keys.insert(key.clone())` records `"taxonomy.duplicate-installation"` before any duplicate can become a report row. Carry the same stable identity through a version or content change, and preserve distinct parallel installation keys. Use explicit key order for unsequenced records and preserve declared sequence order. The existing `ReportRow` contains `content_hash` and `captured_at` (`src/taxonomy/identity.rs:97–111`). Define a dedicated canonical DTO whose fields come from the checked projection, and keep capture time, usage and diagnostic evidence in the safe envelope.

Copy the digest operation from `src/sync/mod.rs:358–360` with `use sha2::{Digest, Sha256};` from line 9.

```rust
fn exact_digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}
```

Encode the versioned canonical DTO with compact `serde_json::to_vec` and pass those exact bytes to the digest. Keep the preimage inspectable in tests. Check representation and normalization versions on both sides before comparing digests or computing changes. Equal unsupported versions still produce a typed incompatibility with the relevant version details. This comparison contract is new phase behavior. `Cargo.toml:12–17` already supplies serialization and digest dependencies.

### Shared report and fixture orchestration — `src/records/report.rs` and `src/records/mod.rs`

`src/taxonomy/mod.rs:157–184` constructs one versioned `Report` and renders it in either format. The JSON branch uses a bounded error code and ends with a newline.

```rust
TaxonomyFormat::Json => {
    let mut json = serde_json::to_string(&report).map_err(|_| "taxonomy.render-failed")?;
    json.push('\n');
    Ok(json)
}
```

The writer adapter accepts `impl io::Write`, obtains the complete render result and only then emits bytes (`src/taxonomy/mod.rs:187–195`). Use a `Vec<u8>` or a recording test sink. For Phase 07, check independent export intent and explicit selected fields, then apply additional redaction once. Use that same filtered report for preview and both renderers, with explicit unknown or unavailable coverage. The existing taxonomy sorting and output formats are presentation conventions. The versioned canonical byte input comes from the core DTO.

### Synthetic fixture and private entry point — `src/records/fixtures.rs` and `src/main.rs`

`src/taxonomy/fixtures.rs:26–54` defines compiled observations with explicit evidence states and a typed restricted reference. Copy the small constructors that fill defaults and override one field at a time. Declare the crate-private module beside `profiles` and `taxonomy` following `src/main.rs:1–11`. Use the `#[cfg(test)] mod tests` boundary at `src/main.rs:2316–2318` to exercise the fixture with the real sanitizer. Keep the fixture internal as specified in D-06 and planner discretion. Existing `main.rs:69–82` dispatch covers the compatibility checks for profiles and taxonomy.

For a filesystem or subprocess assertion, use `tempdir`, a planted control file and a before/after tree comparison. The relevant pattern in `tests/e2e_lifecycle.rs:1571–1584` is `let before = snapshot_tree(root.path());` followed by `assert_eq!(snapshot_tree(root.path()), before);`. Its helper walks only the fixture root (`tests/e2e_lifecycle.rs:4792–4805`). The process constructor removes `TYPESAFE_API_KEY`, uses temporary HOME and XDG roots and disables stdin (`tests/e2e_lifecycle.rs:30–43,58–70`). Use the cross-format assertion at lines 1586–1594 and the parsed report helper at lines 1711–1729 for checking the same data in both formats. For privacy tests, vary the synthetic marker while holding approved fields fixed and inspect the preimage and sink as well as the rendered output and bounded diagnostics.

### Property target and CI — `tests/phase07_properties.rs` and `.github/workflows/property-tests.yml`

`src/sync/mod.rs:16342–16353` uses `proptest::proptest!`, bounded generators such as `proptest::collection::vec(proptest::num::u8::ANY, 0..64)`, and a direct `proptest::prop_assert_eq!` against the actual implementation. Apply this shape to distinct-key permutations, volatile evidence, and independent policy and selection flags. Put the target directly under `tests/` with the `_properties.rs` suffix. The pure module can be shared with the integration crate through the proposed `#[path]` wiring in research. Keep sanitizer-dependent integration of the pipeline in the binary test harness. There is no local library target or existing fixture `#[path]` example.

Copy repository-specific workflow conventions from `.github/workflows/hygiene.yml:6–25` for PR and integration push filters, read-only permissions, a bounded runner, and SHA-pinned checkout with `persist-credentials: false`. Scheduling convention is in `.github/workflows/supply-chain.yml:5–12`. Scheduled GitHub workflows run from the default branch. Confirm the integration-branch ref used by any new nightly job.

The tracked worktree and local `origin/develop` have only the hygiene and supply-chain workflows, and the only current integration target is `e2e_lifecycle`. Research recorded Cargo's no-match result for the property glob. Once the new target exists, the property job should run `cargo test --locked --test '*_properties'` so a missing target fails. Use `.config/nextest.toml:1–8` for local JUnit evidence and a `phase07` test-name filter with `--no-tests=fail` for focused checks. Hosted property enforcement and branch protection remain unverified.

## Shared Patterns

- Construct checked data before serialization, digesting or formatting. Keep forbidden values absent from checked data, typed references and diagnostics. Copy the bounded diagnostic pattern from `src/sanitizer/mod.rs:15–30` and `src/taxonomy/mod.rs:164–195`.
- Keep unknown evidence distinct from known absence through normalization and rendering. Use `src/taxonomy/mod.rs:16–31` and the assertions in `tests/e2e_lifecycle.rs:1711–1729` as precedents. Incomplete scope cannot establish a removal by itself.
- Keep Phase 07 inputs synthetic and local. Test invariants with an approved comparison case and a one-variable failing control. Phase 06's caller-supplied non-secret profile intent remains a separate contract.

## No Direct Analog Found

| Behavior | Role and data flow | Planning source |
| --- | --- | --- |
| Paired representation and normalization compatibility check | Model, transform | `07-CONTEXT.md` D-02 and the byte-contract section of `07-RESEARCH.md` |
| Artifact selection plus explicit retention policy, independent of export consent and field selection | Utility, transform | `07-CONTEXT.md` D-03 through D-05 and the retention and export section of `07-RESEARCH.md` |
| Standalone property integration target wired to a hosted `property-tests` job | Test and config, batch | Property runner and Wave 0 gaps in `07-RESEARCH.md` |

## Metadata

Analog search covered tracked Rust sources, `tests/`, Cargo, nextest and GitHub workflows. Twelve tracked files supplied pattern or wiring evidence. All source paths named as analogs were checked with `git ls-files`.
