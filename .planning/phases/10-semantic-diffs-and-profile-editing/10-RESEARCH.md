# Phase 10: Semantic diffs and profile editing - Research

**Researched** 2026-12-31 · **Domain** Offline Rust CLI, retained evidence and selective revision editing · **Confidence** MEDIUM overall

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

[VERIFIED: .planning/phases/10-semantic-diffs-and-profile-editing/10-CONTEXT.md:15-45,80-84]

<!-- DATA_eetovifa_START -->
### Comparison inputs

- **D-01:** [auto] Compare two exact target assignments, two resolved revisions, two saved observations, or a saved observation against desired intent. Resolve baselines to IDs and show both sides and origins. Label an explicitly selected alternative as hypothetical. Moving assignments would rewrite the explanation.

### Historical intent

- **D-02:** [auto] Use the capture’s exact pin for historical intent. Require the matching declaration and identify it as supplied evidence. A pin alone cannot authenticate past content. With missing or unassigned intent, report unknown and preserve factual comparisons. History retains IDs only.

### Evidence

- **D-03:** [auto] Match stable components and fields with explicit provider and slot identity. Require comparable populations and complete relevant coverage on the absent side for absence claims. Across targets show side-by-side facts without inferring temporal removal. Keep known changes alongside gaps. Denied scopes and unrelated populations would create false removals.

### Explanation

- **D-04:** [auto] Separate factual changes from reasons. Show origins for inherited, overridden and omitted intent. A matching pin is intentional. A proven contradiction is drift. Require explicit correspondence for provisional substitutions and known unmanaged status for extras. Ambiguous mappings or unavailable facts stay unknown. The same compiler version can satisfy one target and violate another.

### Reports

- **D-05:** [auto] Render stable text and versioned JSON from one screened result with matching counts, coverage, reasons, sources and safe before/after values. Filter by stable setting identity or reason while retaining relevant gaps. Withhold sensitive or ambiguous values from output, diagnostics and adoption. One projection keeps counts and privacy consistent.

### Editing

- **D-06:** [auto] Copy a safe explicit value to a chosen revision’s successor, promote to a chosen shared ancestor’s successor, revert by dropping the local entry, or omit with an explicit tombstone. Preserve every unselected entry, the source, old revisions, assignments and observations. Never apply host changes. Flattening would erase inheritance and unrelated overrides.

### Impact

- **D-07:** [auto] Preview the effective change, origins, known dependencies, affected targets, linked descendants and conflicts. Mark missing dependency information unknown. Show hypothetical repins separately. Block ambiguous or stale edits and invalid ancestry. Require explicit save of the exact preview to a fresh revision. No automatic repins or conflict resolution. A shared edit must leave pinned descendants and independent copies fixed.

### the agent's Discretion

Internal module boundaries, fixture layout and test helpers. Public CLI and wire changes require operator approval.
<!-- DATA_eetovifa_END -->

### Deferred Ideas (OUT OF SCOPE)

<!-- DATA_5raj508i_START -->
Phase 11 owns monitoring. Phase 12 owns cloning. Leave provider verification and provisioning to later work.
<!-- DATA_5raj508i_END -->

### Approved public interface

<!-- DATA_82qll9dy_START -->
The operator chose additive `eidetic diff` and `eidetic profiles edit` commands with versioned JSON. Preview by default and save only explicitly to a new declaration file. Preserve existing commands and formats.
<!-- DATA_82qll9dy_END -->

[VERIFIED: .planning/phases/10-semantic-diffs-and-profile-editing/10-DISCUSSION-LOG.md:92-94] [VERIFIED: .planning/STATE.md:158-159]
</user_constraints>

## Summary

Build the factual comparison and local revision editor around the existing readers. Resolve each side once. Carry the capture ID, captured target and exact revision separately from the observed values. The saved target contains `target_id`, `profile_id` and `revision_id` or `LocalUnassigned {}`. The item digest excludes the pin, coverage and population. Keep the declaration used for explanation visibly attributed as supplied evidence. [VERIFIED: src/scan/history/mod.rs:39-56,85-98] [VERIFIED: docs/SPECIFICATION.md:339-350]

**Primary recommendation** Make explicit evidence the only bridge between profile keys and collector facts. A declaration can say `"key": "compiler"` with `"value": "clang-17"`. A retained compiler can instead be a named toolchain with a vector of versions. Do not infer the provider, field, active version, ownership or version translation from those strings. Get the mapping contract in Open Questions approved before locking the associated public input. The comparison, privacy and successor algorithms can be planned independently. [VERIFIED: README.md:38-54] [VERIFIED: src/scan/tools.rs:406-432,562-579] [VERIFIED: 10-CONTEXT.md:25-45]

## Architectural Responsibility Map

| Capability | Primary tier | Secondary tier | Plan boundary and evidence |
|---|---|---|---|
| Command routing | CLI | Presentation | Extend `Commands` and `ProfilesAction`. Keep old dispatch and formats intact. [VERIFIED: src/cli/mod.rs:18-36,106-139] [VERIFIED: src/main.rs:69-98] |
| Exact intent | Profile domain | Local input | Use `Catalog::new`, `resolve_target`, `resolve_revision` and `ancestry`. Keep origin and local declaration distinct. [VERIFIED: src/profiles/resolve.rs:15-82,101-173] |
| Saved evidence | Storage | Scan domain | Keep checked decoding, generation selection and private population proofs inside history. [VERIFIED: src/scan/history/store.rs:387-417] [VERIFIED: src/scan/history/codec.rs:108-205] |
| Comparison | Domain | CLI | Join checked facts in stable order, evaluate explanations per side, then screen, filter and count once. [VERIFIED: src/records/model.rs:286-306] [VERIFIED: 10-CONTEXT.md:21-33] |
| Preview and publication | Profile domain | Filesystem | Compute one successor and hypothetical impact. Only explicit save installs a new declaration. [VERIFIED: 10-CONTEXT.md:37-41] [VERIFIED: .planning/STATE.md:159-159] |

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|---|---|---|
| DIFF-01 | Compare targets, revisions and desired state. Distinguish intent, substitutions, unknowns, unmanaged additions and drift in JSON and human-readable reports. | Four input combinations, side-specific evidence rules, mapping and screened rendering. [VERIFIED: .planning/REQUIREMENTS.md:31-34] |
| DIFF-02 | Select, promote, revert or omit individual settings with impact previews. Preserve historical observations and unrelated overrides. | Clone local entries, validate ancestry, compare proposed repins, bind and recheck the exact preview before exclusive creation. [VERIFIED: .planning/REQUIREMENTS.md:31-34] |
</phase_requirements>

## Project Constraints (from AGENTS.md)

- Follow `docs/SPECIFICATION.md` for the Rust CLI. Keep machine-readable output deterministic and human output auditable. Treat example ledger interfaces as proposals. [VERIFIED: AGENTS.md:7-25]
- Preserve the immutable Fedora host. No `dnf`, changes to the host, privileged inspection, interactive password prompts or Homebrew invocation. Inspect `INSTALL_RECEIPT.json` for brew inventory. Use unprivileged collector inspection and `--skip-secrets` for headless chezmoi status. Leave shared harness symlinks and session synchronization alone. [VERIFIED: AGENTS.md:29-38]
- Bound report reads, use structured read-only SQL for ledger queries, avoid unbounded system logs. Check branch ownership first. Keep `.planning/` and personal config only on `workspace/denniyahh` at root. Use linked implementation worktrees and keep `develop` changes free of workspace files. [VERIFIED: AGENTS.md:42-53]
- Use failing controls, isolated temporary fixtures, property tests and project CI. Queue heavy builds through `buildq` with a two-hour bound. Follow the Rust verification skill, run the full suite before push and preserve the separate draft, review and release gates. [VERIFIED: operator-provided AGENTS.md, Work and verification and Git and release gates]

## Standard Stack

Keep the current lockfile. These are dependency pins already used by the project. Do not add or upgrade a package for Phase 10. [VERIFIED: Cargo.toml:1-28]

| Use | Locked dependencies and evidence |
|---|---|
| Core | Rust `edition = "2024"`, `clap` `4.6.7`, `serde` `1.0.229`, `serde_json` `1.0.157`. [VERIFIED: Cargo.toml:1-13] [VERIFIED: Cargo.lock:129-130,662-663,692-693] |
| Supporting | `sha2` `0.10.9` for a deterministic preview comparison token over safe inputs, `tempfile` `3.27.0` for staging and `proptest` `1.11.0` for generated tests. [VERIFIED: Cargo.toml:17-28] [VERIFIED: Cargo.lock:505-506,714-715,753-754] |

## Architecture Patterns

### System Architecture Diagram

~~~text
diff or profiles edit
  → validate selectors and modes
    → declarations → checked catalog → exact assignments, revisions and origins
    → saved evidence on Linux → one catalog reader → checked captures and scope proofs
  → align stable fields → comparable and known?
      yes → facts + explicit mapping evidence → per-side reasons
      no  → separate side facts + uncertainty and coverage gaps
  → screened result
      diff → filters → counts → text or versioned JSON
      edit → safe unique selection? → no → fixed refusal
               yes → proposed successor → re-resolve → hypothetical impact
                  → preview by default → text or versioned JSON
                  → explicit save → same reviewed inputs and proposal?
                       no → fixed refusal
                       yes → bounded private staging → exclusive new file
~~~

Recommended decomposition of D-01 through D-07. Keep the storage reader outside declaration-only flows. [VERIFIED: 10-CONTEXT.md:17-45] [VERIFIED: src/scan/mod.rs:5-6,253-273]

### Component responsibilities and implementation order

1. **Adapters.** Place the history adapter under the existing `mod history` boundary and the resolver/editor under profiles. Return only owned, screened facts, comparison results and reason codes from history. Keep `ScopeEvidence` private. Reuse one `store::Reader::open()?` per request, resolve both selectors in that catalog, and read equal IDs once. Keep the Linux gate and `"history.unsupported"` behavior on saved operations. Pure declaration comparisons should run without any history store. [VERIFIED: src/scan/history/mod.rs:178-202,265-286] [VERIFIED: src/scan/mod.rs:5-6,253-273] [VERIFIED: src/scan/coverage.rs:10-11]
2. **Comparison.** Share the compatibility and coverage logic inside history. Expose the full aligned records to the new logic before any change-only filtering. Existing `between` drops equal items and suppresses rows outside `None | Some(Gap::IncompleteCoverage)`. Preserve that behavior for the existing history command. [VERIFIED: src/scan/history/compare.rs:128-173,185-236] [VERIFIED: src/records/mod.rs:22-42]
3. **Report.** Use one internal result per request. Separate facts, uncertainty, intent provenance, mapping source, reasons and editability. Distinguish a matched desired value from an actual change so equal values can explain a correct pin without inflating change counts. Sort by typed identity and field. Apply identity/reason filters before computing displayed counts, retaining relevant coverage gaps even when no item survives. [VERIFIED: 10-CONTEXT.md:25-33] [VERIFIED: docs/PRD-v0.1.md:65-69,95-101]
4. **Editor and impact.** Reuse the exact same screened selection as the report. Implement all four operations before wiring save. Keep the user-facing commands separate from optional AI, host collection, sync and provisioning. [VERIFIED: 10-CONTEXT.md:9-9,37-41,63-71]
5. **Public surface.** Route both new commands through the normal binary. Plan contract examples, parser errors, help and parity checks beside both entry points. Retain working forms such as `--profile=-team`. For a successful report follow the preview precedent of exit `0` even with conflicts, and use the existing `EXIT_HARD_FAILURE: i32 = 2` for unusable requests. [VERIFIED: README.md:76-80] [VERIFIED: src/main.rs:22-25,69-84]

### Four comparison modes

| Inputs | Decision rule |
|---|---|
| Two target assignments | Resolve each target from a fixed declaration, show its exact assignment and resulting origins. Require an expected assignment to match when supplied. Never use an ordered history record as the current assignment. [VERIFIED: src/profiles/resolve.rs:101-119] |
| Two revisions | Compare the union of effective keys. Preserve inherited, overridden, omitted and never-defined states. Include provenance-only differences even if the effective value agrees. [VERIFIED: src/profiles/resolve.rs:121-173] |
| Two saved observations | Resolve `id:SNAPSHOT_ID` or `baseline:NAME` to capture IDs. Compare retained fields independently of the availability of intent. Across targets display side facts and separate intent verdicts. Never call a cross-target difference a temporal addition or removal. [VERIFIED: docs/SPECIFICATION.md:358-364] [VERIFIED: 10-CONTEXT.md:17-25] |
| Saved observation and intent | Look up the capture’s exact revision directly. If the supplied declaration lacks it or the capture is `local-unassigned`, preserve observed facts and mark intent unknown. Label explicit alternative intent hypothetical. Reject malformed input separately from missing evidence. [VERIFIED: docs/SPECIFICATION.md:339-341] [VERIFIED: 10-CONTEXT.md:17-21] |

### Key mapping and reasons

- **Identity.** Capture target identity comes from the envelope. `LiveTarget` has `ThisMachine`. Use the full `LiveKey` fields `target`, `collector`, `scope`, `class`, `name` and `slot` plus a typed field. Treat no slot as an exact value. Do not join on a name, display label, array index or digest. Keep ambiguous or incomplete slots out of adoption. [VERIFIED: src/records/live.rs:485-501] [VERIFIED: src/scan/history/codec.rs:253-296]
- **Concrete A6 fixture.** Use two exact targets with the same installed toolchain directory name and one known older compiler version. Map the declaration key to `Collector::Rustup`, `LiveScope::User`, `ItemClass::LanguageRuntimes`, that exact name, `slot: None` and `versions`. The VM sets that version locally, the laptop inherits a different version. Verify both origins. A linked toolchain gives `Field::Unknown`, a useful negative control. This proves one installed version, with no claim about the default executable. [VERIFIED: src/scan/tools.rs:30-33,406-449,562-579] [VERIFIED: docs/PRD-v0.1.md:97-99]
- **Values.** Accept a unique, safe, representable scalar for adoption. A live version may contain characters such as `+` or `:` while declaration tokens accept `(1..=64)` bytes of ASCII alphanumerics and `b'.' | b'-' | b'_'`. Never truncate or concatenate a version list. Keep `Unknown` and `Withheld` distinct from absence. Without explicit scalar semantics treat multi-version mappings as ambiguous. [VERIFIED: src/records/live.rs:167-175,276-285,408-424] [VERIFIED: src/profiles/input.rs:179-208]
- **Attribution.** Compare exact mapped intent against each side individually. A match is intentional. A proven contradiction is drift. Require explicit, applicable provider correspondence for provisional substitution and positive evidence of unmanaged status for extras. Provider request flags `ByUser`, `Dependency`, `NotRequested` and `Unknown` describe request status only. Do not equate them with management. Treat unspecified keys, omissions without explicit prohibition semantics, missing edges and insufficient evidence as unknown for observed drift. Keep declared omission visible. [VERIFIED: src/records/live.rs:309-327] [VERIFIED: src/taxonomy/relationships.rs:1-16,29-49] [VERIFIED: 10-CONTEXT.md:25-29]
- **Absence.** Check compatibility, target and population before using the absent side’s complete coverage. Preserve known values beside unknown fields and a partial coverage gap. For desired-state absence require a mapping to the exact applicable population with that proof. Never silently substitute a last-complete capture. Distinguish explicit `PresenceKind::Absent` from an item missing in incomplete coverage. Configuration observations establish presence and kind only. [VERIFIED: src/scan/history/compare.rs:143-172,216-236,277-284] [VERIFIED: src/scan/history/scope.rs:270-278] [VERIFIED: docs/SPECIFICATION.md:323-325,362-364]

### Successor, conflicts and exact save

- Start from the destination’s local entries and original parent. Append one fresh revision under the destination profile. For copy, set only the selected safe value. For promotion, first prove that the chosen destination is a strict ancestor by exact revision. For revert, remove the local entry and resolve again. For omission, write `"op": "omit"` without a value. Keep old revisions, target order, assignments, ordered history and unrelated overrides. Reparse serialized output through the strict reader and catalog. In particular omit an absent label during serialization because `present_string` rejects null. Apply the existing `1024 * 1024` input limit to the full new declaration. [VERIFIED: src/profiles/input.rs:10-33,83-128,179-226] [VERIFIED: src/profiles/resolve.rs:15-82] [VERIFIED: README.md:74-76] [VERIFIED: 10-CONTEXT.md:37-41]
- Compare the proposed revision against its predecessor. Reuse `preview_updates` for immediate children, but separately enumerate targets pinned directly to the edited revision and traverse all linked descendants, including those with no assigned target. Use exact paths and bounded work. Keep `PREVIEW_LIMIT: usize = 10_000` as the existing precedent. `Self::Absent | Self::Omitted { .. } => None` collapses values in the old preview, so compare state and provenance explicitly in the new editor. A downstream conflict blocks a hypothetical advance. Leave it unresolved and never repin on save. [VERIFIED: src/profiles/preview.rs:7-29,79-83,129-143,162-195,251-292] [VERIFIED: docs/PRD-v0.1.md:73-75,99-99]
- Require explicit save and proof of the exact reviewed proposal. Recommend a deterministic digest over a versioned, unambiguous serialization of **fully screened** source and destination declarations, exact capture IDs and selected evidence, mapping and dependency evidence, operation, destination, successor, resulting declaration and impact. Exclude rendering choices. Reject unsafe input before digesting, including unrelated entries that would otherwise be copied. Never publish secret-derived fingerprints. Re-read, revalidate, recompute and compare before installing the same staged bytes. A changed unrelated override must also invalidate the preview. This detects stale inputs at recheck time. Do not promise locking of externally edited declarations. [VERIFIED: 10-CONTEXT.md:33-41] [VERIFIED: .planning/phases/09-snapshots-and-history/09-CONTEXT.md:48-50]
- Stage privately in the destination directory, bound writes, flush and sync before `persist_noclobber`. Reject existing destinations, source aliases, symlinks and competing creation without overwriting. Distinguish a pre-publication refusal from a post-publication output or sync failure. The library documents no overwrite and possible leftover links on some platforms. Avoid a universal atomic-cleanup claim. [VERIFIED: src/scan/history/store.rs:425-445,455-476,618-626] [CITED: [tempfile 3.27.0 documentation](https://docs.rs/tempfile/3.27.0/tempfile/struct.NamedTempFile.html#method.persist_noclobber)]

## Don't Hand-Roll

| Problem | Reuse | Why |
|---|---|---|
| Profile parsing and inheritance | `NamedObject`, `read_declaration`, `Catalog::new` | Preserve duplicate, shape, ancestry and historical reference checks. [VERIFIED: src/profiles/input.rs:131-153,211-256] [VERIFIED: src/profiles/resolve.rs:15-65] |
| Offline comparison | `align_records`, `confirms_absence`, `can_compare_retained` | Retain sorted identity alignment and compatibility checks. Keep the profile-only path portable because these exports are Linux-gated. [VERIFIED: src/records/model.rs:286-305] [VERIFIED: src/records/mod.rs:22-42] |
| Privacy | `Sanitizer::new()` and `scan_bytes` with checked identifiers | Use the local screening rules for outbound values as well as identifiers. [VERIFIED: src/profiles/mod.rs:41-62] [VERIFIED: src/sanitizer/mod.rs:237-275] |

## Common Pitfalls

1. **Equal values disappear.** Test the same compiler on both targets with different intent. Build the new result from checked observations before the existing change-only projection. [VERIFIED: src/scan/history/compare.rs:197-236] [VERIFIED: docs/PRD-v0.1.md:98-98]
2. **Hidden side channels.** Test invalid parser arguments, IDs, keys, labels, history records, filter strings, filenames and ambiguous adoption. Never print raw parse errors, private scope proofs, paths, rejected tokens or unscreened preview structures. Handle the new paths’ argument errors before an automatic parser diagnostic can echo a value. [VERIFIED: src/main.rs:69-84] [VERIFIED: src/profiles/input.rs:199-208] [VERIFIED: 10-CONTEXT.md:33-33]
3. **Accidental rewrite.** A resolved entry carries `state` and `origin`, while declaration entries require `key`, `op` and optional `value`. Use a dedicated declaration serializer. Never serialize the report as a new declaration. [VERIFIED: src/profiles/input.rs:116-125] [VERIFIED: src/profiles/resolve.rs:121-139]

## Code Examples

Existing patterns to extract within their current modules. [VERIFIED: src/scan/history/mod.rs:271-276] [VERIFIED: src/records/model.rs:286-288]

<!-- DATA_trh0hs8z_START -->
~~~rust
let before_selector = Selector::parse(before)?;
let after_selector = Selector::parse(after)?;
let reader = store::Reader::open()?;
let before_id = before_selector.resolve(&reader.catalog)?;
let after_id = after_selector.resolve(&reader.catalog)?;
let before = reader.read_capture(before_id)?;
~~~
<!-- DATA_trh0hs8z_END -->

Use the following test only after establishing comparable populations. [VERIFIED: src/scan/history/compare.rs:201-218]

<!-- DATA_rvmpaulj_START -->
~~~rust
pub(crate) fn confirms_absence(status: Option<CoverageStatus>, unresolved: bool) -> bool {
    status == Some(CoverageStatus::Complete) && !unresolved
}
~~~
<!-- DATA_rvmpaulj_END -->

## State of the Art

Phase 9 already supplies immutable checked observations and a factual comparison. Phase 10 adds explanation and explicit revision creation. Preserve the old comparison contract and prohibit implicit host collection, target changes and storage migration. [VERIFIED: .planning/ROADMAP.md:110-119,130-139] [VERIFIED: 10-CONTEXT.md:7-10,37-41]

## Assumptions Log

No assumed package, runtime compatibility or historical authenticity claims. The additional public input choice remains a proposal. [VERIFIED: 10-CONTEXT.md:21-21,43-45]

## Open Questions

1. **How should callers supply explicit key-to-field mappings and relationship evidence?** The approved commands and versioned output preserve existing formats. Declaration keys remain opaque and the taxonomy relationships are batch-local. Recommend an optional, bounded, versioned mapping input shared by the two new commands, scoped to exact revisions and capture identities. Validate each key, field, provider, slot, optional provisional alternative, management assertion and dependency endpoint. Reject duplicate or conflicting mappings for edits. Attribute supplied evidence in both renderers. Without mappings, continue direct declaration and factual comparisons and mark unsupported intent explanations unknown. Obtain an operator ruling before locking this additional public input. Do not silently introduce a new declaration member or reserved key convention. [VERIFIED: 10-CONTEXT.md:25-45] [VERIFIED: .planning/STATE.md:159-159] [VERIFIED: src/profiles/input.rs:13-20,116-125] [VERIFIED: src/taxonomy/relationships.rs:1-16,34-49]

## Environment Availability

| Dependency | Observation | Use |
|---|---|---|
| Rust, Cargo, nextest | `rustc 1.101.0`, `cargo 1.101.0`, `cargo-nextest 0.9.155` | Local command probes only. [VERIFIED: rustc --version, cargo --version, cargo nextest --version] |
| Build queue and checks | `buildq`, `cargo-clippy`, `cargo-deny`, `cargo-machete`, `cargo-mutants` and `cargo-llvm-cov` resolve on PATH | Availability only. No build or suite run during research. [VERIFIED: command -v, 2026-12-31] |

## Validation Architecture

### Test Framework

Use Rust integration tests and `proptest` `1.11.0`. Configure RED evidence through nextest JUnit. Keep tests independent of live providers, operator state and network. [VERIFIED: Cargo.lock:505-506] [VERIFIED: .config/nextest.toml:1-8] [VERIFIED: tests/phase09_properties.rs:30-60]

### Phase Requirements → Test Map

Commands below are proposed targets for Wave 0. Require nonzero selection separately for each suite. [VERIFIED: .github/workflows/property-tests.yml:29-46,59-71,119-129]

| Req ID | Behavior and failing controls | Test type | Proposed automated command | File exists? |
|---|---|---|---|---|
| DIFF-01 | All four modes, A3 deny and restore, complete removal control, different population, partial known changes, A5 later capture and reassignment replay, A6 same version with different pins. | Binary CLI | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail test_diff_cli_` | Extend existing target. |
| DIFF-01 | Change only the slot, available mapping, ownership evidence or provisional edge. Require unknown when evidence is removed. Check filters, gaps, safe origins and parity for A9. | Unit and property | `cargo nextest run --locked --test phase10_properties --no-tests=fail diff_` | Wave 0 |
| DIFF-02 | Copy, promotion, revert and omission. A7 direct and transitive conflicts, independent copy, stale confirmation, collision, symlink, oversize, interruption and concurrent saves. Reopen with the old resolver. | Binary CLI | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail test_profiles_edit_cli_` | Extend existing target. |
| DIFF-02 | Generated acyclic catalogs, invalid ancestry control, exact preservation of all unrelated entries, replayed edits and changed-input rejection. | Property | `cargo nextest run --locked --test phase10_properties --no-tests=fail edit_` | Wave 0 |

### Sampling Rate

- Per task run the relevant command above with a failing control first. Confirm the intended behavioral assertion fails, then passes. For privacy, prove the synthetic marker exists in a control and check both renderers, stderr, staged bytes and saved files. [VERIFIED: docs/PRD-v0.1.md:95-101] [VERIFIED: .config/nextest.toml:3-8]
- Per wave run `cargo test --locked --test '*_properties'` plus both CLI filters independently. Before completion run `cargo nextest run --locked --workspace --no-fail-fast --no-tests=fail`, formatting, lint, dependency checks, critical mutation and coverage checks. Run queued builds in the background with the host timeout. These are verification instructions, not measured timings. [VERIFIED: .github/workflows/property-tests.yml:29-41,92-129] [VERIFIED: operator-provided AGENTS.md, Work and verification]

### Wave 0 Gaps

- [ ] Add `tests/phase10_properties.rs` and distinct CLI filters above. Use the existing environment-cleared fixture strategy with temporary `HOME`, `PATH`, `XDG_CONFIG_HOME` and `XDG_STATE_HOME`. Keep high-case generation in-process and CLI witnesses small. [VERIFIED: tests/phase09_properties.rs:30-60] [VERIFIED: .planning/STATE.md:135-135,150-151]
- [ ] Extend the existing CI workflow with a named Phase 10 property check and separately counted CLI and relevant binary filters. Preserve the scan and history checks. Exercise empty selection and nonzero exit despite printed successes. Update verification records and the PR’s invariant coverage. [VERIFIED: .github/workflows/property-tests.yml:59-71,95-129] [VERIFIED: .planning/STATE.md:151-155]

## Security Domain

Apply the relevant [OWASP ASVS categories](https://cheatsheetseries.owasp.org/IndexASVS.html) to this offline CLI. Keep authentication, sessions, remote API and transport outside the implementation. [CITED: https://cheatsheetseries.owasp.org/IndexASVS.html] [VERIFIED: 10-CONTEXT.md:7-10] [VERIFIED: .planning/config.json:47-49]

| ASVS | Threat | Control to exercise |
|---|---|---|
| V1, V2 | Tampering or resource exhaustion | Strict named objects, bounds on bytes and expansion, exact field membership, cycle rejection. [VERIFIED: src/profiles/input.rs:131-153,211-228] [VERIFIED: src/profiles/resolve.rs:43-64] |
| V5, V15 | Replacement or concurrent creation | Same-directory private staged writes, no overwrite, distinct post-publication failures. [VERIFIED: src/scan/history/store.rs:426-432,455-476,618-626] |
| V11 | Stale preview | Reuse existing digest implementation over screened data. Treat the token as a comparison aid only. [VERIFIED: Cargo.toml:17-17] [VERIFIED: 10-CONTEXT.md:37-41] |
| V14, V16 | Information disclosure | Screen identifiers and values, suppress private population details and use fixed diagnostics on invalid input. Reject unsafe full declarations before save. [VERIFIED: src/sanitizer/mod.rs:237-275] [VERIFIED: 10-CONTEXT.md:33-41] |

## Sources

- Primary project evidence throughout uses original file and line ranges. `10-CONTEXT.md` denotes the Phase 10 context quoted above. [VERIFIED: .planning/phases/10-semantic-diffs-and-profile-editing/10-CONTEXT.md:1-10]
- Secondary, MEDIUM confidence, [version-specific file publication guarantees](https://docs.rs/tempfile/3.27.0/tempfile/struct.NamedTempFile.html#method.persist_noclobber) and [ASVS chapter mapping](https://cheatsheetseries.owasp.org/IndexASVS.html). [CITED: docs.rs/tempfile/3.27.0] [CITED: cheatsheetseries.owasp.org/IndexASVS.html]

## Metadata

Research date 2026-12-31. Recheck before 2027-01-30 or whenever input contracts change. MEDIUM for public integration pending the mapping choice. Repository definitions and tests are cited directly above. No runtime correctness claim is made for the proposed commands. [VERIFIED: .planning/STATE.md:158-159]
