# Phase 05 — Taxonomy and component identity research

<user_constraints>
## User Constraints (from CONTEXT.md)

[CITED: 05-CONTEXT.md:12-25,37-41] The phase boundary calls these proposed planning defaults.

<!-- DATA_h5t80h1k_START -->
### Locked Decisions

### Classification
- **D-01:** Model the PRD classes and independent dimensions. Distinguish unknown evidence from absence. Unknown utilization carries no policy authority.
- **D-02:** Separate a logical component from its target-specific installation. A stable scope, provider and installation slot distinguish side-by-side instances. Version, content hash, timestamp and observed usage stay outside identity.
- **D-03:** Model dependency and capability relationships explicitly. Provider alternatives remain unverified until a later behavioral check. Ambiguity and dangling references require deterministic diagnostics.
- **D-04:** Use synthetic Fedora and macOS fixtures in a read-only, deterministic demonstration. Include an upgrade, parallel installs, different scopes, missing evidence and provider alternatives. Keep raw private data out of fixtures and diagnostics.

### Discretion
The planner owns internal Rust type names and module boundaries. Treat fixture formats as provisional until Phase 07. Preserve the current CLI name.

### Deferred Ideas (OUT OF SCOPE)

Inheritance belongs to 06, persistent digests and retention to 07, live collection to 08, comparisons and monitoring to 09–11 and target resolution to 12. Provisioning starts in v0.2.
<!-- DATA_h5t80h1k_END -->
</user_constraints>

## Summary

Build one in-memory Rust model, validate it before presentation, and demonstrate it with synthetic data. Compare keys between separate before and after batches. Reject collisions inside either batch. This distinction lets an upgrade retain its key without permitting two simultaneous observations to overwrite each other. [CITED: 05-CONTEXT.md:18-25] [CITED: docs/ENVIRONMENT_HISTORY.md:44-52]

Keep the existing command handlers and sync state intact. The current dispatcher uses `match args.command` and the sync model stores `pub files: BTreeMap<String, FileStateRecord>`. [CITED: src/main.rs:64-68] [CITED: src/sync/state.rs:47-55] The demo should exercise the same validators that future collectors will use. [CITED: 05-CONTEXT.md:10-12]

## Architectural Responsibility Map

| Capability | Primary owner | Secondary owner | Reason |
|---|---|---|---|
| Classification | Rust domain | Synthetic input | Preserve evidence independently of intent. [CITED: docs/PRD-v0.1.md:43-47] |
| Identity | Validated key constructor | Per-batch index | Preserve upgrades and separate coexisting installations. [CITED: docs/ENVIRONMENT_HISTORY.md:48-50] |
| Relationships | In-memory validator | Diagnostic renderer | Resolve both endpoints and retain verification gaps. [CITED: docs/PRD-v0.1.md:35-36,77-81] |
| Demonstration | Local CLI | Fixture builder | Exercise both platforms without host access. [CITED: 05-CONTEXT.md:22-25] |

<phase_requirements>
## Phase Requirements

[CITED: .planning/workstreams/eidetic/REQUIREMENTS.md:7-9]

| ID | Description | Research support |
|---|---|---|
| TAX-01 | Classify components using independent dimensions with explicit unknowns, including ownership, portability, sensitivity and utilization. | Evidence matrix |
| TAX-02 | An upgrade retains identity while parallel installations remain distinct, even across scopes. | Single-field identity controls |
| TAX-03 | Represent dependencies and provider alternatives without assuming functional equivalence. Reject ambiguous identities and broken references. | Two-pass relation validation |
</phase_requirements>

## Project Constraints (from AGENTS.md)

- Preserve UDE and its implementation contract. Treat ledger examples as proposals. Support deterministic machine queries and human inspection. [CITED: AGENTS.md:9-25]
- Respect immutable Fedora, read-only system paths and non-root inspection. Never suggest or run `dnf`. Avoid root-only operations, password prompts and credential interaction. Use `--skip-secrets` for any headless chezmoi status check. Leave shared agent session state untouched. [CITED: AGENTS.md:29-37]
- Use structured read-only SQL or bounded Markdown reads for state questions. Avoid unbounded raw logs. Keep this demonstration wholly synthetic. [CITED: AGENTS.md:41-48] [CITED: 05-CONTEXT.md:22]

## Standard Stack

Use existing Rust `edition = "2024"` and `name = "ude"`. Reuse the existing derive-based dispatcher, ordered standard collections and test harness. No new dependencies or install steps. [CITED: Cargo.toml:1-13,27-28] [CITED: src/cli/mod.rs:4-27] [CITED: src/sync/state.rs:1-3]

## Architecture Patterns

```text
Local demo → synthetic Fedora before / after and macOS batches
           → classify evidence → build each batch's installation index
           → check dependency endpoints and capability links
           ├─ invalid → sorted safe diagnostics → failure
           └─ valid → sorted observations and unverified alternatives → stdout
```

**Proposed structure [ASSUMED A1].** Add `src/taxonomy/mod.rs` to the binary module tree, with classification, identity, relationship and fixture submodules as needed. Add `ude taxonomy demo` through the existing CLI enum and dispatcher. Keep fixture construction separate from report generation. Cargo metadata identified `ude` and `e2e_lifecycle` as binary and integration test targets. The integration harness explicitly says it “cannot” import binary internals. [CITED: src/main.rs:1-9,64-68] [CITED: src/cli/mod.rs:17-27] [CITED: tests/e2e_lifecycle.rs:7-9]

1. **Classification.** Cover system foundation, hardware capabilities, packages, language runtimes, development tools, applications, configuration, shell environment, identity references, agent infrastructure, services, projects, developer data, preferences and ephemeral state. Include unclassified observations. Give each class a synthetic recognition example, normalization rule and comparison fields. Keep scope, ownership, portability, mutability, sensitivity, reproduction strategy, importance, utilization and lifecycle independent. Model observed, known absent and unknown evidence distinctly. Never derive removal or importance from usage. [CITED: docs/PRD-v0.1.md:43-55,63]
2. **Identity.** Use a stable logical ID independent of target, then bind target, scoped principal, provider and persistent slot. Keep scope in one authoritative location. Retain missing identity evidence as unresolved and reject ambiguous indexing. Avoid guessing a slot from version, iteration order or display name. For Fedora, use `application` and `installation` with `system` and `user` as scope examples. Keep `version` mutable. Preserve a separate request-evidence field for `requested-packages`. [CITED: docs/host-probes.md:10-17,25-29] [CITED: 05-CONTEXT.md:19-22]
3. **Relationships.** Index declarations before edges. Reject duplicate keys before insertion and validate both ends of each dependency, requirement and provision. Distinguish an unknown capability reference from a declared capability with no verified provider. Keep each candidate unverified even with a named acceptance check. Record an explicit verification gap when no check is known. Sort issues by kind and safe stable identifiers, independent of encounter order. [CITED: docs/PRD-v0.1.md:35-36,77-81] [CITED: 05-CONTEXT.md:21-22]

## Don't Hand-Roll

Use ordered typed keys and explicit endpoint lookups. Avoid delimiter-joined identifiers, custom hashes, a resolver, a persistent database or a second command parser. Storage is a proposal and resolution is deferred. [CITED: src/sync/state.rs:3] [CITED: docs/data-model-proposal.md:1-10] [CITED: 05-CONTEXT.md:37-40]

## Common Pitfalls

- A single combined before/after index mistakes an upgrade for ambiguity. Assert equality between batches and rejection within one batch. [CITED: 05-CONTEXT.md:20-22]
- Changing several fields in one fixture hides missing key dimensions. Vary each independently, including two slots under one provider and scope. [CITED: .planning/workstreams/eidetic/ROADMAP.md:29-35]
- A shared capability is insufficient proof of interchangeable providers. A missing observation is insufficient proof of deletion. [CITED: docs/ENVIRONMENT_HISTORY.md:9,48-50]
- Do not claim full A1, A6, A8 or A9 acceptance from fixture tests. Digests, policy, resolution and exports have separate milestones. [CITED: docs/PRD-v0.1.md:93-116]

## Code Examples

Proposed shape only [ASSUMED A1]. Construct keys through validation and place changing evidence on the enclosing record.

```rust
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct InstallationKey {
    component: ComponentId,
    target: TargetId,
    scope: ScopeId,
    provider: ProviderId,
    slot: SlotId,
}
```

## Environment Availability

Local version probes returned `rustc 1.100.1`, `cargo 1.100.1` and `cargo-nextest 0.9.152`. Offline locked Cargo metadata returned `[(['bin'], 'ude'), (['test'], 'e2e_lifecycle')]`. [CITED: local tool probes, 2026-12-13] No external service is needed for the proposed fixture design. [CITED: 05-CONTEXT.md:12,22]

## Validation Architecture

### Test Framework

Use nextest for RED and GREEN. The repository config specifies `cargo nextest run --bin ude <filter>` and `path = "junit.xml"`. Preserve the failing JUnit report before rerunning. Require a matching test and an assertion failure on the intended behavior. [CITED: .config/nextest.toml:1-8] [CITED: .planning/config.json:23,53]

### Phase Requirements → Test Map

Proposed filters [ASSUMED A1]. Verify that each selects a nonzero count. Timings remain unmeasured.

| ID | Expected behavior and failing control | Proposed quick command | Gap |
|---|---|---|---|
| TAX-01 | Round-trip every class through classification. Change each dimension alone. Distinguish unknown, absent and observed zero usage. Preserve high importance with rare use. | `cargo nextest run --bin ude taxonomy::classification` | Add unit matrix |
| TAX-02 | Change version, hash, timestamp and usage independently while preserving the key. Change each key part individually and require distinct keys. Duplicate an identical key within one batch and require rejection. | `cargo nextest run --bin ude taxonomy::identity` | Add unit cases |
| TAX-03 | Reverse declarations and edges. Require identical diagnostics. Remove each endpoint independently, restore it to clear the error, then prove two valid providers remain unverified. | `cargo nextest run --bin ude taxonomy::relationships` | Add graph cases |
| All | Run the demo twice with isolated temporary HOME, XDG and working directory. Compare bytes, assert specific rows and statuses, check no new files, and exclude synthetic canaries from stdout and stderr. | `cargo nextest run --test e2e_lifecycle taxonomy` | Extend existing `ude_command` helper usage [CITED: tests/e2e_lifecycle.rs:30-44] |

### Sampling Rate and Wave 0 Gaps

- Add compiling negative tests alongside each domain slice. Per task run the matching filter. Per wave run `cargo nextest run --workspace` including existing UDE lifecycle checks. Exercise the proposed normal entry point with `cargo run --locked -- taxonomy demo`. [ASSUMED A1]
- Before closeout run formatting, `cargo machete`, `cargo deny check`, `cargo clippy --workspace --all-targets -- -D warnings`, coverage of changed code and mutation checks on critical identity and validation algorithms. [CITED: rust-verification/SKILL.md] [CITED: README.md:122]

## Security Domain

Apply input validation to identifiers and graph endpoints, and data protection to evidence and errors. Use safe synthetic labels and reference-only sensitive fields. Test an invalid record bearing a generated harmless marker and verify the expected error remains visible while the marker stays absent. Avoid introducing authentication, session, privilege or cryptographic operations. [CITED: docs/PRD-v0.1.md:83-87,101] [CITED: 05-CONTEXT.md:22] External ASVS mapping was outside this internal review.

## Assumptions Log

| ID | Proposal | Impact if changed |
|---|---|---|
| A1 | [ASSUMED] Binary module, additive demo command, illustrative type names and filters | Adjust dispatch and test selectors together. The product constraints remain unchanged. |

## Open Questions

- RESOLVED: Phase 05 uses explicit synthetic installation slots per D-02. Phase 08 owns deriving stable slots from live provider evidence.
- RESOLVED: Keep the fixture format provisional and the model in memory. Phase 07 owns the storage format.
- RESOLVED: Phase 05 records a named check or an explicit verification gap for each required capability per D-03. Keep candidates unverified. Behavioral checks run only in later work.

[CITED: 05-CONTEXT.md:18-25,37-41] [CITED: docs/PRD-v0.1.md:108-115,118-125]

## Sources and Metadata

Internal review dated 2026-12-13. Primary evidence is the cited workstream context, requirements, PRD, Rust sources and nextest configuration. GSD classified the internal `codebase` provider as LOW even with verification. Treat design choices as proposals. No Rust implementation or acceptance test was run. [CITED: local GSD classify-confidence and Cargo metadata probes]
