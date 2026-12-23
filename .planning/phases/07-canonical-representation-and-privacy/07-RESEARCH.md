# Phase 07: Canonical representation and privacy — Research

**Researched:** 2026-12-23
**Domain:** Deterministic Rust records, fixture-based privacy enforcement, and local report rendering
**Confidence:** HIGH for the repository baseline and phase boundaries, MEDIUM for the proposed internal implementation until its fixture tests run.

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

#### Comparable content

- **D-01:** [auto] Use a deterministic projection of privacy-safe reproducible fields. Sort unordered records by stable keys and retain the order of sequences where it carries meaning. Keep capture timestamps, usage and collector diagnostics in the observation envelope. It makes equivalent captures comparable and keeps coverage evidence available.

#### Schema compatibility

- **D-02:** [auto] Version the representation and normalization rules. Compare only under a supported, common contract and identify the incompatible version when comparison is unavailable. It prevents version differences from being reported as content drift.

#### Sensitive fields

- **D-03:** [auto] Build a safe projection before serialization, fingerprinting or rendering. Known sensitive values become absent values or safe typed references. Unknown or unscreenable content is omitted with a safe reason. Reference identifiers must contain approved metadata and must never derive from the sensitive value. It keeps raw values and their fingerprints out of comparison, retention and diagnostics.

#### Content retention

- **D-04:** [auto] Default to metadata and safe references. Require per-artifact selection and an explicit retention policy for eligible content. Apply the same screening boundary before any retained bytes or content digest are created. Exercise this gate with synthetic artifacts. It permits intentional retention without recording file contents by default.

#### Export

- **D-05:** [auto] Require explicit export intent and field selection. Derive preview, JSON and human-readable output from the same safe record and apply further redaction before rendering. Consent to retain content does not authorize exporting it. It keeps both formats consistent and gives the user control of disclosure.

#### Verification

- **D-06:** [auto] Use the existing fixture-first pattern. Check permutation and timestamp invariance, significant content changes and incompatible versions. Exercise a synthetic sensitive marker through both output formats, diagnostics, digest input and the content retention gate. Include controls that fail if a boundary is bypassed. It covers A1 and A9 at fixture scope without reading host data.

### Planner Discretion

Choose internal types, serialization details, version field names and fixture entry points. Reuse established digest and screening implementations where appropriate. Keep the Phase 07 format internal to the fixture and subsequent in-repository consumers until the public contract is approved. Preserve Phase 06's caller-supplied non-secret profile intent contract.

### Deferred Ideas (OUT OF SCOPE)

- Phase 8 owns live discovery and collector selection.
- Phase 9 owns durable snapshot history, baselines and atomic interruption recovery.
- Confirm any policy for pruning real retained content, including shared artifact lifetime, before operating on user data.
</user_constraints>

## Project Constraints (from AGENTS.md)

- Preserve UDE commands and project state. Keep system-state tools structured for agents and reports readable and auditable for humans. Treat the example ledger query as a proposed interface. Use structured read-only SQL or bounded report reads when operating on an existing ledger and avoid ingesting unbounded host logs. [VERIFIED: AGENTS.md:7-25,41-48]
- Keep `workspace/denniyahh` at the root. The directive says “Commit `.planning/` and machine-specific environment and agent configuration only on `workspace/denniyahh`.” Use linked worktrees for code and keep integration work free of workspace files. This research handoff is file-only per the orchestrator. [VERIFIED: AGENTS.md:50-52]
- Respect Fedora Atomic and non-root operation. The project says “**NEVER suggest or attempt `dnf` commands.**” Avoid interactive password and credential flows. The repo specifies `--skip-secrets` for `chezmoi status`. Preserve the existing Antigravity shared payload and index sync arrangement when working on harness configuration. [VERIFIED: AGENTS.md:29-37]
- Apply the supplied operating rules for current-state evidence, smallest scope, reversible `[auto]` decisions recorded through GSD, approval for public API or data changes, bounded and isolated checks, and one-variable failing controls. Use the repository property-test convention and record test names and invariant evidence. Keep secrets out of source, diagnostics, inputs and logs. Use find-docs for library APIs, Rust verification for implementation checks, and Graphify if a current graph exists. The installed GSD graph status returned `exists: false` for this checkout. [VERIFIED: user-supplied AGENTS.md operating rules and GSD graphify status]
- Follow the supplied branch, commit, push and review gates for later implementation, including the code-only feature branch, the full suite before push, required fresh checks, conventional commits with the exact model trailer, and independent external review for the specified `develop` gates. Use the issue attribution, priority and estimate procedure for defects. Use GSD recall/capture and the phase-close workflow as applicable. Keep MemPalace operations and publication within the supplied authorization. [VERIFIED: user-supplied AGENTS.md git and workflow rules]

## Summary

Phase 07 needs two representations with a one-way boundary. Only a typed, screened comparable payload should enter the digest preimage. A separate safe observation envelope should keep coverage, collection times, usage and diagnostic reasons. Dispatch comparison by the supported representation and normalization versions before interpreting equal or unequal content. This implements fixture A1 and avoids treating reduced evidence as a verified deletion. [VERIFIED: docs/PRD-v0.1.md:47-59,90-101; docs/ENVIRONMENT_HISTORY.md:46-53,61-69; 07-CONTEXT.md:16-22]

Phase 05 establishes installation-key and dual-format rendering patterns. Phase 06 accepts explicitly caller-supplied non-secret profile intent and does bounded shape validation. Use the Phase 05 patterns and preserve Phase 06 as a distinct input contract. Use a typed field allowlist and the existing byte scanner together at the new Phase 07 boundary. Require separate local authorization for opted-in artifact retention and for a selected export view. [VERIFIED: src/taxonomy/identity.rs:9-13,36-60; src/taxonomy/mod.rs:154-196; 06-LEARNINGS.md:26-32; src/sanitizer/mod.rs:237-275; 07-CONTEXT.md:24-42]

**Primary recommendation** Build one private fixture pipeline with checked construction of safe records. Serialize ordered typed content with the existing Serde JSON dependency and identify those exact bytes with the existing RustCrypto digest. Complete the independent retention and export gates before A9 end-to-end coverage. [VERIFIED: Cargo.toml:12-17; src/sync/mod.rs:358-360; 07-CONTEXT.md:18-38] [CITED: https://docs.rs/serde_json/latest/serde_json/fn.to_vec.html] [CITED: https://docs.rs/sha2/0.10.9/sha2/]

## Architectural Responsibility Map

| Capability | Primary tier | Secondary tier | Planning rationale |
| --- | --- | --- | --- |
| Synthetic observation admission and privacy screening | Local Rust application core | Fixture adapter | Construct safe fields and typed omission reasons before any downstream consumer. [VERIFIED: 07-CONTEXT.md:9,24-26] |
| Canonical bytes, digest, version compatibility and change summary | Local Rust application core | — | Compare screened payloads under a common supported contract and keep volatile observation evidence available independently. [VERIFIED: 07-CONTEXT.md:16-22; docs/PRD-v0.1.md:57-59] |
| Content retention consent | Local Rust application core | In-memory fixture sink | Require per-artifact selection, explicit policy and screening before handing over content or its digest. Phase 09 owns durable storage. [VERIFIED: 07-CONTEXT.md:28-30,80-85] |
| Export preview and renderers | Local Rust presentation | Local Rust application core | Project the selected and additionally redacted preview before either renderer receives it. [VERIFIED: 07-CONTEXT.md:32-38; src/taxonomy/mod.rs:159-184] |

<phase_requirements>
## Phase Requirements

| ID | Description | Research support |
| --- | --- | --- |
| DATA-01 | Stable versioned digests ignore enumeration order and volatile metadata. Explain incompatible schema versions. [VERIFIED: .planning/REQUIREMENTS.md:16-19] | Safe content projection, stable installation keys, independently versioned normalization, version-first comparison, and A1 positive and failing controls. |
| DATA-02 | Keep records local, redact before retention, use references for sensitive inputs, and require explicit content retention and export choices. [VERIFIED: .planning/REQUIREMENTS.md:16-19] | Typed safe fields and reasons, byte screening as an additional control, per-artifact consent, independent export selection, and A9 coverage over preimage, retention, diagnostics and both renderers. |
</phase_requirements>

## Standard Stack

The lockfile versions below were confirmed by `cargo tree --locked --offline --depth 1`. Keep the locked dependencies for Phase 07. The phase requires no package installation or upgrade, so a new-package legitimacy audit is unnecessary. [VERIFIED: Cargo.toml:9-28 and offline cargo tree]

| Library | Locked version | Use |
| --- | --- | --- |
| Serde | `1.0.229` [VERIFIED: Cargo.lock:639-641, `name = "serde"`, `version = "1.0.229"`] | Derive serialization for private checked DTOs and define stable field/variant names where needed. [CITED: https://serde.rs/container-attrs.html] |
| Serde JSON | `1.0.157` [VERIFIED: Cargo.lock:669-671, `name = "serde_json"`, `version = "1.0.157"`] | Use `serde_json::to_vec` for the normalized payload. Use the existing JSON formatting pattern for human-facing JSON reports. [CITED: https://docs.rs/serde_json/latest/serde_json/fn.to_vec.html] [VERIFIED: src/taxonomy/mod.rs:179-183, `serde_json::to_string(&report)`] |
| RustCrypto `sha2` | `0.10.9` [VERIFIED: Cargo.lock:691-693, `name = "sha2"`, `version = "0.10.9"`] | Use `Sha256::digest` for approved content identification. Existing code demonstrates conversion to a fixed-length byte array. [CITED: https://docs.rs/sha2/0.10.9/sha2/] [VERIFIED: src/sync/mod.rs:358-360, `Sha256::digest(bytes).into()`] |
| `BTreeMap` and `BTreeSet` | Rust standard library | Use ordered keyed collections to index records, detect duplicates and emit a stable sequence. [CITED: https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.iter] [VERIFIED: src/taxonomy/identity.rs:225-250, `let mut keys = BTreeSet::new();`] |
| `proptest` | `1.11.0` [VERIFIED: Cargo.lock:482-484, `name = "proptest"`, `version = "1.11.0"`] | Generate permutations, volatile metadata changes and independent policy/selection inputs. [CITED: https://docs.rs/proptest/1.11.0/proptest/] |
| `tempfile` | `3.27.0` [VERIFIED: Cargo.lock:730-732, `name = "tempfile"`, `version = "3.27.0"`] | Use `tempdir` if a fixture exercises an actual local file sink or needs to assert isolation from ambient files. [CITED: https://docs.rs/tempfile/latest/tempfile/fn.tempdir.html] |

## Architecture Patterns

### System Architecture Diagram

The diagram describes the proposed fixture pipeline. [VERIFIED: 07-CONTEXT.md:9,16-42]

```mermaid
flowchart TD
    A[Synthetic observations and artifact candidates] --> B[Field policy and constructed safe projection]
    B --> C[Safe observation envelope and coverage]
    B --> D[Versioned ordered comparable payload]
    D --> E[Compact serialized bytes]
    E --> F[RustCrypto content digest]
    D --> G{Both sides use a supported common contract?}
    F --> G
    G -- Yes --> H[Compare checked records and count changes]
    G -- No --> I[Report incompatible versions]
    B --> J{Artifact selected and explicit policy present?}
    J -- Yes --> K{Supported content passes byte screening?}
    J -- No --> L[Metadata or safe references]
    K -- Yes --> M[Local fixture retention sink and approved artifact digest]
    K -- No --> L
    C --> N{Explicit export intent and field selection?}
    H --> N
    I --> N
    N -- Yes --> O[One selected and redacted view]
    O --> P[Preview, JSON and human-readable renderers]
    N -- No --> Q[Refuse export with a safe reason]
```

### Existing Sources and Boundaries

| Component | Evidence and planning consequence |
| --- | --- |
| Taxonomy identity | The installation key fields are `component`, `target`, `scope`, `provider`, `slot`. Copy that distinction between stable identity and mutable version/content. Key uniqueness checks emit `"taxonomy.duplicate-installation"`. The report row contains `captured_at` and `content_hash` and is sorted in the renderer. Build a new canonical DTO and keep evidence-only fields out of it. [VERIFIED: src/taxonomy/identity.rs:9-13,53-60,97-111,225-250; src/taxonomy/mod.rs:154-163] |
| Taxonomy classification | The fixture reference labels are `"ref.demo.credential"` and `"ref.demo.developer-data"`. The evidence variants are `Observed(T)`, `KnownAbsent`, `Unknown`. Preserve the meaning of references and uncertainty. Phase 05's `safe_token` checks syntax and accepts ASCII alphanumerics plus `b"._-"`. Every admitted Phase 07 field, including identity metadata, needs its own provenance/policy. [VERIFIED: src/taxonomy/classification.rs:35-55,226-242,245-273; src/taxonomy/mod.rs:16-23] |
| Existing screening | `Sanitizer::scan_bytes` takes `bytes: &[u8]` and `path: &Path` and returns `Option<Finding>`. It uses the path in some checks and only performs an additional NUL-stripped pass where applicable. `Finding` contains `pub rule: String` and `pub line: usize`. Supply an approved synthetic relative name to preserve path-scoped screening and map findings to bounded safe diagnostics. Grant eligibility via a positive typed policy before consulting the scanner. [VERIFIED: src/sanitizer/mod.rs:15-31,237-275] |
| Existing profile input | Phase 06 deliberately accepts caller-supplied non-secret intent. Its token source checks `(1..=64).contains(&token.len())`, limits the read and returns `"profiles.invalid-input"` or `"profiles.input-too-large"` for input errors. Use process-isolated regression tests for this contract, including existing named-object and CLI tests. [VERIFIED: src/profiles/input.rs:10-11,131-145,199-227; 06-LEARNINGS.md:26-42; tests/e2e_lifecycle.rs:58-93] |
| Existing UDE state and CLI | The state source declares `pub(crate) const STATE_FILE_REL: &str = ".ude/state.json";` and `pub const CURRENT_STATE_VERSION: u32 = 3;`. The stage commit persists to that target. Keep the new internal comparison contract separate. Existing CLI dispatch calls `profiles::run(command.action)` and `taxonomy::run_demo(format)`. [VERIFIED: src/sync/state.rs:66-85,101-106,203-205; src/main.rs:69-82] |

### Plan the Shared Pipeline in Dependency Order

1. **Field policy and canonical payload.** Define raw inputs, checked fields, stable keys and a safe envelope together. For each fixture field document its class, privacy classification, canonical or envelope placement, normalization, and export eligibility. Preserve same-scope parallel installations, distinguish unknown from verified absence, and reject duplicate normalized keys. Key unresolved observations as evidence only unless a stable approved identifier exists. Keep timestamps, duration, utilization and arbitrary collector diagnostics out of the preimage. [VERIFIED: 05-CONTEXT.md:17-22; 07-CONTEXT.md:16-26; docs/ENVIRONMENT_HISTORY.md:46-53]
2. **Byte contract and compatibility.** Serialize one explicit typed payload with both contract versions, stable keys and ordered collections. Use compact JSON bytes, string-keyed ordered maps or sorted record sequences, and explicit bounded value types. Give ordered fields independent change controls. Reject unsupported contracts even if both sides present the same unknown versions. Return incompatible version details without per-record drift or zero-change claims. Freeze a known safe byte vector and digest as the current-contract regression oracle. [VERIFIED: 07-CONTEXT.md:18-22,38; src/taxonomy/identity.rs:53-60] [CITED: https://docs.rs/serde_json/latest/serde_json/fn.to_vec.html] [CITED: https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.iter]
3. **Retention and export.** Admit only positively selected, eligible artifacts under an explicit policy. Screen the approved content representation before a retainable byte value or content digest exists. Keep artifact digests and retention flags out of comparable content by default. Export receives the safe observation and report view, with selected fields and further redaction applied first. Make artifact content a distinct export choice if the synthetic demonstration includes it. The UI for choosing policies, production storage, and automatic sharing are outside the fixture scope. [VERIFIED: 07-CONTEXT.md:24-42,80-85; docs/PRD-v0.1.md:83-85]

## Don't Hand-Roll

| Problem | Use | Planning consequence |
| --- | --- | --- |
| Reproducible byte encoding | Typed `Serialize`, `serde_json::to_vec`, explicit sorted collections | Define collection semantics in the schema. A generic JSON tree's object backing depends on the `preserve_order` feature. Keep JSON rendering separate from canonical bytes. [CITED: https://docs.rs/serde_json/latest/serde_json/fn.to_vec.html] [CITED: https://docs.rs/serde_json/latest/serde_json/map/index.html] |
| Content digest | RustCrypto's one-shot digest over approved bytes | Keep the digest typed and use the existing formatting convention only where a report needs text. [CITED: https://docs.rs/sha2/0.10.9/sha2/] [VERIFIED: src/sanitizer/gitleaks.rs:543-546, `format!("{:x}", Sha256::digest(bytes))`] |
| Additional byte screening | Existing `Sanitizer::scan_bytes` | Reuse the maintained detectors and safe findings. Apply a closed field and content policy first. The scanner returns a finding or no finding and cannot assign the meaning of a fixture field. [VERIFIED: src/sanitizer/mod.rs:237-275; 07-CONTEXT.md:24-30] |
| Transport and retention system | In-memory or tempdir fixture sink | Exercise the decision and inspect the actual accepted payload. Durable commits, retention cleanup and live collection belong to later phases or operator decisions. [VERIFIED: 07-CONTEXT.md:80-85] |

## Common Pitfalls

- **Hashing presentation or observation evidence.** Whitespace, labels, diagnostic order, capture timestamps and utilization belong outside the canonical bytes. Verify they remain available as safe evidence while the preimage and digest remain identical. [VERIFIED: 07-CONTEXT.md:16-22,36-38]
- **Treating identity as a version or silently overwriting duplicates.** Normalize before forming the stable key and enforce uniqueness. Change one reproducible value while holding the key fixed and confirm it reports a modification. Use a separate fixture with parallel provider, scope or slot keys. [VERIFIED: src/taxonomy/identity.rs:53-60,225-250; 05-CONTEXT.md:19-22]
- **Leakage through metadata and failed operations.** Omit unknown keys and values and use bounded typed diagnostics. Verify metadata-derived reference IDs, rendered names, debug/error surfaces, and the preimage with separate controls. A scoped artifact candidate can contain private material even when its identity is safe. [VERIFIED: 07-CONTEXT.md:24-38; src/sanitizer/mod.rs:15-31] [CITED: https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#data-to-exclude]
- **Conflating retention, export and coverage.** Test each consent independently and apply redaction to the selected view once. Compute counts and coverage from the same safe data for preview and both renderers. Preserve incomplete coverage and unknown evidence so omission cannot be interpreted as deletion. [VERIFIED: 07-CONTEXT.md:24-38; .planning/REQUIREMENTS.md:37-39; docs/PRD-v0.1.md:93-101]
- **Quietly accepting new input shapes.** Prefer compiled typed fixtures. If a plan elects an internal JSON fixture parser, verify named-object, duplicate-key and absent/null policy explicitly. Phase 06 records a failing control for positional arrays accepted by derived struct deserializers. [VERIFIED: 06-LEARNINGS.md:34-42; src/profiles/input.rs:116-145] [CITED: https://serde.rs/container-attrs.html]

## Code Examples

The existing byte-to-array pattern can be applied after a separate canonical serializer has produced synthetic, approved bytes. Source excerpt [VERIFIED: src/sync/mod.rs:358-360]. The same one-shot API is in the [RustCrypto documentation](https://docs.rs/sha2/0.10.9/sha2/). [CITED: https://docs.rs/sha2/0.10.9/sha2/]

<!-- DATA_Q7M4P9X2_START -->
```rust
fn exact_digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}
```
<!-- DATA_Q7M4P9X2_END -->

For the new phase code, restrict the digest caller to the checked canonical payload. Keep the canonical serializer observable from the fixture tests so a marker test checks the bytes fed to the digest. Use a separate artifact-specific content path after the selection, retention policy and screening gates. [VERIFIED: 07-CONTEXT.md:24-38] [CITED: https://docs.rs/serde_json/latest/serde_json/fn.to_vec.html]

## State of the Art

This phase adopts a domain-specific versioned encoding. The application defines the equality and sorting rules, and Serde produces the bytes. A change to field meaning, explicit value representation or normalization belongs behind a deliberate contract revision. Use pinned regression vectors to detect dependency-induced byte changes before treating them as content differences. No dependency transition is proposed. [VERIFIED: 07-CONTEXT.md:16-22,40-42; Cargo.toml:12-17] [CITED: https://docs.rs/serde_json/latest/serde_json/fn.to_vec.html]

## Assumptions Log

| ID | Claim | Risk if wrong |
| --- | --- | --- |
| A1 | A hosted `property-tests` job may exist via configuration outside the inspected refs. The worktree and local `origin/develop` file listings supply no hosted result. [ASSUMED] | Verify hosted wiring before declaring a required result. Cover any in-scope wiring gap with the narrow property runner and preserve any operator-owned branch protection decision. |

## Resolved Planning Questions

- Plan 07-01 chooses a private `#[cfg(test)] mod records` fixture entry point in the `ude` binary. Its common contract check uses the typed capture pair independently of file parsers or stored snapshots. [RESOLVED: 07-01-PLAN.md Task 1; 07-CONTEXT.md:20-22,40-42]
- Plan 07-03 chooses a dedicated `property-tests` workflow for the new `tests/phase07_properties.rs` integration target. The baseline includes `hygiene.yml` and `supply-chain.yml`. Hosted execution, schedule activation and required-status enforcement remain unverified. [RESOLVED: 07-03-PLAN.md Tasks 1–2 and the recorded Cargo and workflow baselines]

## Environment Availability

| Dependency | Evidence from this session | Use |
| --- | --- | --- |
| Rust and Cargo | `rustc 1.100.1 (20ddd0171 2026-11-25)` and `cargo 1.100.1 (3acc79c0c 2026-11-05)` [VERIFIED: local version commands] | Build the existing crate and run fixture tests. |
| cargo-nextest | `cargo-nextest 0.9.154` [VERIFIED: `cargo nextest --version`] | Preserve existing JUnit evidence for RED and GREEN. [CITED: https://nexte.st/docs/machine-readable/junit/] |
| Cargo dependency cache | `cargo tree --locked --offline --depth 1` exited successfully. Cached sources for the selected crates were present. This establishes resolution, with compilation and tests pending. [VERIFIED: offline cargo tree and local registry read] | Use existing locked packages. |
| Live collectors, database or upload service | Phase 07 uses synthetic fixtures. [VERIFIED: 07-CONTEXT.md:7-9,80-85] | The fixture path can run independently of these services. |

## Validation Architecture

Nyquist and security enforcement are enabled. The current config reads `"nyquist_validation": true` and `"security_enforcement": true`. [VERIFIED: .planning/config.json:19-24,45-49]

| Property | Value |
| --- | --- |
| Framework | Rust test harness, `proptest`, cargo-nextest. [VERIFIED: Cargo.toml:27-28, `proptest = "1.6"`; local `cargo nextest --version`] |
| JUnit config | `[profile.default.junit]` and `path = "junit.xml"`. [VERIFIED: .config/nextest.toml:1-8] [CITED: https://nexte.st/docs/machine-readable/junit/] |
| Quick phase command | Proposed `cargo nextest run --locked --no-tests=fail -E 'test(phase07)'` after naming and registering the new fixtures. Select the task-specific test or target on each change. Time the warm run once implemented. |
| Property runner | Proposed `cargo test --locked --test '*_properties'` for the project convention. Confirm the intended tests are listed and run this command in the actual CI job. [VERIFIED: user-supplied property-test directive and OPERATIONS.md:16-23] [CITED: https://doc.rust-lang.org/cargo/commands/cargo-test.html] |
| Compatibility and full suite | Existing profile/taxonomy smoke `cargo nextest run --locked --no-tests=fail -E 'test(profiles) or test(taxonomy)'`, then `cargo nextest run --locked --no-tests=fail` before phase verification and push. [VERIFIED: .planning/phases/06-profiles-and-targets/06-VALIDATION.md:14-20; tests/e2e_lifecycle.rs:145,1200,1568] |

### Requirements to Tests

| Requirement | Proposed test and assertions | Failing control | Status |
| --- | --- | --- | --- |
| DATA-01 / A1 | `phase07_canonical_permutation` compares exact bytes, digest and zero verified changes after permuting records and changing capture evidence. Property-generate bounded distinct keys and two permutations. Assert the modified envelope remains visible. | Remove sorting or include one volatile field, independently, then restore. | Wave 0 fixture |
| DATA-01 | `phase07_significant_change` preserves a key through a version or other comparable value change. Verify an ordered sequence mutation remains significant, parallel keys remain separate and equivalent normalization follows a frozen byte vector. | Mutate one comparable field or sequence at a time. Restore that value alone and verify byte equality. | Wave 0 fixture |
| DATA-01 | `phase07_incompatible_contract` exercises mismatched representation, mismatched normalization and equal-but-unsupported pairs. Assert diagnostic version details and an unavailable comparison with no drift counts. | Remove each compatibility check separately and verify the corresponding assertion fails. | Wave 0 fixture |
| DATA-02 | `phase07_sensitive_projection` varies a synthetic secret while approved metadata stays fixed. Compare safe references, canonical bytes, digests, retained artifacts, diagnostic output and both renderers. An otherwise identical approved field must survive. Exercise unknown and unscreenable evidence. | Bypass the field policy at one boundary and require the marker assertion to fail. Assert on the preimage and actual sink input as well as the final output. | Wave 0 fixture |
| DATA-02 | `phase07_artifact_consent` checks default, selected-only, policy-only, approved selected content, and selected but rejected content. Property-check both independent authorization inputs. Verify screened eligible bytes and the expected artifact digest reach the sink. | Bypass each authorization or screening condition one at a time. Check that disallowed cases then fail their no-bytes/no-digest assertions. | Wave 0 fixture |
| DATA-02 / A9 | `phase07_export_selection` checks no intent, no field selection and both present with additional redaction. Compare preview, parsed JSON and human-readable coverage/change counts. Assert retention consent alone never grants export and rejected fields never reach either renderer. | Remove field selection or additional redaction independently and verify the excluded fields are detected. | Wave 0 fixture |

### Wave 0 Gaps and Sampling

- Add the synthetic fixture entry and an integration target under `tests/` ending in `_properties.rs`. Cargo compiles integration tests as separate crates. Keep the pure representation and policy code in one source module, share it with the integration target through Rust module wiring, and test the real sanitizer binding in the binary test harness. This provides an internal entry point without a public CLI or Rust format contract. Reuse the property runner for the same code that the fixture pipeline calls. [VERIFIED: Cargo target probes below; user-supplied AGENTS.md property-test directive] [CITED: https://doc.rust-lang.org/cargo/reference/cargo-targets.html#integration-tests] [CITED: https://doc.rust-lang.org/reference/items/modules.html#the-path-attribute]
- Current target probes established the missing harness. `cargo test --locked --offline --test '*_properties' --no-run` returned ``error: no test target matches pattern `*_properties` in default-run packages``, with `e2e_lifecycle` the available test target. `cargo test --locked --offline --lib --no-run` returned ``error: no library targets found in package `ude` ``. [VERIFIED: local Cargo falsification commands]
- For each task, capture the intended RED assertion and repaired GREEN result through nextest, with separate one-variable bypass controls for boundary claims. For a wave, run the focused suite and existing compatibility smoke. For the phase gate, record the full suite, property target and verified hosted check status with the tested commit. [VERIFIED: user-supplied operating and verification rules; .planning/phases/06-profiles-and-targets/06-VALIDATION.md:16-39; 07-CONTEXT.md:36-38]
- Keep the fixture harness in memory by default. Where there is an actual file sink, confine it to a tempdir with isolated HOME and XDG roots. Check the filesystem tree and plant a disposable change to demonstrate the assertion detects a write. [VERIFIED: tests/e2e_lifecycle.rs:36-70,1567-1578; 06-LEARNINGS.md:52-58]

## Security Domain

Use relevant OWASP ASVS 5.0.0 chapter names as control references for the local fixture. ASVS describes web application and service controls, and this applicability mapping is scoped to the phase. [CITED: https://asvs.owasp.org/] [CITED: https://github.com/OWASP/ASVS/tree/v5.0.0/5.0/en]

| ASVS 5.0 category | Applicability and control |
| --- | --- |
| V1 Encoding and Sanitization, V2 Validation and Business Logic | Applicable. Admit typed, allowed fields before encoding or forming stable keys. Reject unsupported versions and ambiguous identity. [VERIFIED: 07-CONTEXT.md:18-26] |
| V5 File Handling | Applicable only to explicit synthetic artifact admission or a fixture file sink. Screen eligible content before emitting bytes or digest. [VERIFIED: 07-CONTEXT.md:28-30,36-38] |
| V6 Authentication and V7 Session Management | Outside the local fixture contract. [VERIFIED: 07-CONTEXT.md:7-9,40-42] |
| V8 Authorization | Apply its explicit authorization principle to independent per-artifact retention and field-selected export decisions. [VERIFIED: 07-CONTEXT.md:28-34] |
| V11 Cryptography | Use the established digest API for safe content identification. Keep sensitive input outside the preimage. [CITED: https://docs.rs/sha2/0.10.9/sha2/] [VERIFIED: 07-CONTEXT.md:24-30] |
| V14 Data Protection and V16 Security Logging and Error Handling | Applicable. Use safe reasons and references, keep raw content outside reports and diagnostics, and apply the same redaction before both renderers. [VERIFIED: 07-CONTEXT.md:24-38] [CITED: https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#data-to-exclude] |

| Threat pattern | STRIDE | Control |
| --- | --- | --- |
| Sensitive material enters metadata, preimage or diagnostic output | Information disclosure | Positive per-field admission, safe identifiers and inspectable preimage and sink checks. [VERIFIED: 07-CONTEXT.md:24-38] |
| Retention approval reaches export or output goes beyond selected fields | Elevation of privilege, information disclosure | Separate authorization and a single filtered rendering view. [VERIFIED: 07-CONTEXT.md:28-38] |
| Duplicate key or incompatible contract silently changes the comparison | Tampering | Duplicate rejection and version-first check with independent controls. [VERIFIED: 07-CONTEXT.md:18-22; src/taxonomy/identity.rs:225-250] |

## Sources

- **Repository, HIGH** — Workspace HEAD `b66a0f63fc0bf22146b5e312c87401b1e8c4a315` anchors the Phase 07 context, project requirements, PRD, environment history, Phase 05/06 contracts, direct source reads and Cargo target probes cited above. [VERIFIED: `git rev-parse HEAD`]
- **Official package and tooling docs** — [RustCrypto 0.10.9](https://docs.rs/sha2/0.10.9/sha2/), [Serde JSON](https://docs.rs/serde_json/latest/serde_json/fn.to_vec.html), [Serde attributes](https://serde.rs/container-attrs.html), [Proptest 1.11.0](https://docs.rs/proptest/1.11.0/proptest/), [Cargo targets](https://doc.rust-lang.org/cargo/reference/cargo-targets.html), and [cargo-nextest JUnit](https://nexte.st/docs/machine-readable/junit/). Versions are grounded in the existing lockfile. Context7 and official docs were used for API lookup. [CITED: https://docs.rs/sha2/0.10.9/sha2/] [CITED: https://docs.rs/serde_json/latest/serde_json/fn.to_vec.html] [CITED: https://docs.rs/proptest/1.11.0/proptest/]
- **Defensive guidance** — [ASVS 5.0.0 chapter index](https://github.com/OWASP/ASVS/tree/v5.0.0/5.0/en) and [OWASP Logging Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#data-to-exclude). [CITED: https://asvs.owasp.org/]

## Metadata

| Area | Confidence | Basis |
| --- | --- | --- |
| Stack | HIGH | Repository lockfile and offline dependency resolution, checked against official APIs. |
| Architecture | HIGH for boundaries, MEDIUM for proposed implementation | Locked context and Phase 05/06 source. Fixture contracts remain to be implemented. |
| Pitfalls and verification | HIGH for recorded controls and local gaps, MEDIUM for proposed test coverage | Direct source reads, positive Cargo falsification, and requirement-linked controls. Hosted property job status remains unverified. |

**Research date** 2026-12-23
**Revalidate after** 2027-01-22 or a change in the locked dependency versions, fixture scope or integration branch test wiring.
