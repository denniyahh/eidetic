# Phase 9: Snapshots and history - Research

**Researched:** 2026-12-30

**Domain:** Local observation history, interrupted writes, coverage-aware comparison

**Confidence:** HIGH for repository boundaries and Linux process-interruption primitives. MEDIUM for filesystem crash guarantees until the real store is exercised.

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

### Save and storage

- **D-01:** [auto] Keep `eidetic scan` print-only by default. Save only on an explicit request, in a local observation store separate from the project sync ledger. Persist only the screened projection and safe coverage and provenance metadata. This preserves the no-setup scan and keeps collected data outside sync publication.

### Identity and profile pins

- **D-02:** [auto] Give each saved capture a stable immutable ID that identifies its observation envelope independently of the reproducible-content digest. Record the target identity and the exact validated profile revision when assigned. Represent an unassigned scan explicitly and never resolve a stored revision through a current assignment. Equal item digests can carry different evidence, and later profile edits must leave the historical comparison reproducible.

### Named baselines

- **D-03:** [auto] Make a baseline an explicit name for a committed snapshot. A name collision preserves the existing mapping and reports it to the caller. A deliberately named partial snapshot must expose its coverage; naming it does not qualify its incomplete scopes as complete evidence. Stable names preserve the operator’s selected point of comparison.

### Atomic publication

- **D-04:** [auto] Publish the snapshot and any baseline or last-complete updates requested by that operation as one consistent commit. Interrupted or competing writers must leave a readable prior or fully committed view, with no visible dangling pointers. Unreadable or incompatible persisted state must produce a safe diagnostic. A half-published update could overwrite the last good reference or make history unreadable.

### Last complete by scope

- **D-05:** [auto] Save partial evidence with its actual coverage. Advance last-complete references independently for complete scopes, keyed by target, collector, scope and scan-policy compatibility where selection changes the observed population. Missing or incomplete scopes leave the earlier references available and do not serve as evidence of absence. An empty complete scope remains valid evidence. A recovered collector can compare against its earlier complete result without treating an interruption as a removal.

### Unstable observations

- **D-06:** [auto] Retry detected instability only in the affected observation or collector, within a finite attempt cap and the existing time and work budgets. If stability cannot be established, record an explicit safe uncertainty reason and leave the relevant last-complete reference intact. Other collectors can finish and the failure stays visible without unbounded scan time.

### Historical listing and comparison

- **D-07:** [auto] List retained snapshots and resolve either of two explicit IDs or baseline names for comparison without requiring the original providers or a current profile. Use compatible stored representation, normalization and scope evidence. If scope equivalence cannot be established, including ambiguous project root labels, label the gap and suppress removal claims. Text and JSON report the same changes, coverage and pinned revision references. A4 and A5 require durable evidence and a stable comparison after later scans and edits.

### Acceptance evidence

- **D-08:** [auto] Verify the normal entry point with synthetic inputs and disposable stores. Exercise interruption around the commit boundary, an unstable scope, baseline collisions, and a comparison repeated after a profile edit and new capture. Use a failing control for each guarded regression and property tests for persistence and coverage invariants in the required CI target. Repeatable fixtures exercise recovery without retaining operator inventory or relying on timing luck.

### the agent's Discretion

Research the store and transaction mechanism, validated selector syntax, safe comparison scope identity, and the retry cap within existing budgets. Bring forward any decision requiring a published contract change or migration of existing user data. Do not introduce raw path identifiers, unchecked caller strings or secret-derived fingerprints.

### Deferred Ideas

- Handle [issue #20](https://github.com/denniyahh/eidetic/issues/20) on a separate sync fix. The issue records source tracing and a permission check, with a full push reproduction still pending. Snapshot history does not use the override publication path, so the issue need not precede Phase 9. Do not exercise the reported case through a real push.
- Continue reading legacy project names under the existing compatibility contract. Any sunset requires an explicit operator decision and its own compatibility scope.
- Phase 10 owns desired-state comparisons and profile editing. Phase 11 owns monitoring and gap reconciliation. Pruning and retention of real file contents require separate policy decisions.
</user_constraints>

## Summary

Use an explicit saved-scan path backed by one versioned catalog. Store each screened snapshot as an immutable body, and use one catalog replacement to publish the new snapshot ID, any baseline name, and all eligible last-complete pointers. Use the same local-filesystem locking primitive the sync engine uses, with private diagnostics and a bounded wait. A probe on this host’s Btrfs scratch filesystem verified writer exclusion, prior-state visibility after process exit before rename, and old/new reader consistency. It exercised filesystem primitives, with Eidetic implementation and power-loss verification still to come. [VERIFIED: disposable Linux process probe in this research session] [CITED: https://man7.org/linux/man-pages/man2/rename.2.html] [CITED: https://man7.org/linux/man-pages/man2/fsync.2.html]

Persist the finalized scan evidence and the exact declared target/profile pin independently of the item digest. Compare saved evidence offline through a shared comparison path. Give absence claims a separate scope-equivalence gate, with a safe unknown outcome whenever source or root identity cannot be established. [VERIFIED: src/scan/mod.rs:220-255] [VERIFIED: src/records/model.rs:269-289,371-409] [VERIFIED: src/profiles/resolve.rs:101-118]

## Architectural Responsibility Map

| Capability | Primary tier | Secondary tier | Responsibility |
| --- | --- | --- | --- |
| Explicit save, baseline naming, list and compare | CLI | History domain | Validate caller intent, dispatch operations and keep the existing scan read-only. |
| Capture, provenance and bounded retry | Scan and profiles | Records | Collect per-scope evidence, resolve an exact profile pin once and screen before persistence. |
| Publish snapshots and reference updates | History store | OS filesystem | Serialize cooperating writers, stage content, and publish one consistent catalog view. |
| Historical comparison | Records | History store | Load stored facts and evaluate both coverage and comparability. |
| Text and JSON | Report | CLI | Render one comparison result with the same claims and reasons. |

<phase_requirements>
## Phase Requirements

| ID | Description | Research support |
| --- | --- | --- |
| HIST-01 | Save immutable snapshots and named baselines atomically with coverage and profile revision. Preserve the last good state through interrupted writes. | One publication point, immutable screened body, explicit baseline collision handling, independent target/profile pin and process fault controls. |
| HIST-02 | Compare retained scans after later edits and bound retries for unstable observations. Retain the last complete observation per scope. | Offline historical comparison, typed source compatibility and uncertainty, a bounded receipt retry, and complete-only updates keyed by target and scope policy. |
</phase_requirements>

## Project Constraints (from AGENTS.md)

- Honor the Fedora Atomic host and user privilege boundary. Use read-only collectors. Inspect Homebrew through receipts. Keep privileged commands, interactive credential prompts and raw unbounded logs out of the phase. Chezmoi inspection must skip credentials. [VERIFIED: AGENTS.md:29-49]
- Give callers structured JSON or a deterministic CLI and give people an auditable report. The SQLite query in AGENTS.md is an example. [VERIFIED: AGENTS.md:9,22-25,42-49]
- Keep planning on the personal workspace branch and implementation in an isolated linked worktree. Keep personal planning files out of integration changes. Check integration ancestry before code execution. [VERIFIED: AGENTS.md section 4]
- Follow operating rules supplied with the task. Use buildq for builds and tests, make failure controls sensitive to the invariant, add production-code property tests, keep secret material out of artifacts and use signed, checked commits and the approved PR route. Capture current-head verification before publication.

## Standard Stack

| Use | Existing component | Evidence and application |
| --- | --- | --- |
| CLI, serialization | `clap 4.6.7`, `serde 1.0.229`, `serde_json 1.0.157` | [VERIFIED: Cargo.lock:128-135,661-668,691-701] Add typed CLI arguments and bounded, validated DTOs. |
| Local state location | `directories 6.0.0` | [VERIFIED: Cargo.lock:221-228] Use `BaseDirs::state_dir` on Linux, with the XDG absolute-path/fallback rules. [CITED: https://docs.rs/directories/6.0.0/directories/struct.BaseDirs.html#method.state_dir] [CITED: https://specifications.freedesktop.org/basedir-spec/latest/] |
| Same-directory staging | `tempfile 3.27.0` | [VERIFIED: Cargo.lock:752-763] Use `NamedTempFile::new_in`, `persist_noclobber` for immutable bodies and `persist` for catalog replacement. Sync the staged data and the containing directories explicitly. A no-clobber implementation may leave an extra staging name, so the catalog must control visibility. [CITED: https://docs.rs/tempfile/3.27.0/tempfile/struct.NamedTempFile.html#method.persist] |
| Writer coordination | Rust `File::try_lock` | Rust documents it as stable since 1.89. The project already matches `TryLockError::WouldBlock` in `RemoteLockGuard`. Retain the lock descriptor without cloning or unlinking the lock path. Reuse the pattern and keep store diagnostics private. [VERIFIED: src/sync/mod.rs:590-652] [CITED: https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock] |
| Property testing | `proptest 1.11.0` | [VERIFIED: Cargo.lock:504-520] Keep properties in a required integration target matched by `*_properties`. [VERIFIED: .github/workflows/property-tests.yml:29-58] |

**Installation:** None. Existing locked dependencies supply the needed primitives. SQLite gives transactional writes and indexed reads as one library-backed operation. A separate SQLite design would add the production dependency, packaging and filesystem compatibility work. Revisit it if catalog size or retrieval cost becomes material. Both approaches depend on storage and locks behaving correctly. Scope this phase’s durable writes to supported local Linux filesystems and report unsupported synchronization errors. [CITED: https://www.sqlite.org/atomiccommit.html] [CITED: https://www.sqlite.org/useovernet.html]

## Architecture Patterns

```text
scan inputs -> validate explicit write intent and target pin -> read-only collectors
  -> screen records and finalize per-scope evidence -> render ordinary scan
                                                  -> explicit save: immutable body + catalog publication
history list / baseline / compare -> one catalog view -> immutable bodies
  -> validated comparison result -> text or JSON
```

### 1. Shared collection and typed retained evidence

- Split acquisition from rendering at `run_with`. It currently assembles items, coverage and reasons separately and calls `project_scan(items, coverage, env.captured_at)` before rendering. Keep one final scan result and feed it to both existing report paths and the explicit persistence path. Validate argument dependencies and target pins before collecting. [VERIFIED: src/scan/mod.rs:207-255]
- Store items only after `project_scan` and retain the effective coverage outcome after privacy downgrades, typed reason codes and all omission counts. The live capture currently uses `representation_version: 2`, `normalization_version: 2`, and `LiveTarget::ThisMachine`. Carry the declared target pin in the envelope so its presence leaves existing canonical bytes intact. Keep a separate storage schema version. [VERIFIED: src/records/mod.rs:29-50] [VERIFIED: src/records/live.rs:469-485,503-511,537-563,590-623] [VERIFIED: src/records/model.rs:371-383]
- Retain typed safe evidence, including fixed source vocabulary or a versioned source identity, at the time of capture. A strict on-disk DTO should validate record keys, field role constraints, limits, membership, duplicate records, versions and content digest before a loaded body becomes trusted output. Keep `SafeId` construction checked, including the path-label form as well as character rules. The existing `IdRule::Path` accepts ASCII graphic characters, so character checks alone are insufficient to enforce a reserved label prefix and relative path components on load. [VERIFIED: src/records/live.rs:138-193,223-237] [VERIFIED: src/scan/report.rs:83-156] [CITED: https://cheatsheetseries.owasp.org/cheatsheets/Input_Validation_Cheat_Sheet.html]
- Expose a narrow profiles query around `read_declaration` and `Catalog::new` to obtain the active exact `RevisionRef { profile_id, revision_id }` for the requested target. Its reader caps input at `1024 * 1024` bytes, checks tokens, and the catalog validates ancestry and pin existence. Persist only screened target and assignment IDs plus an explicit unassigned state for a local capture. Publish no caller input files, labels, profile entries or declaration paths. Compare original pins from the saved envelope even if their declaration is gone. [VERIFIED: src/profiles/input.rs:10-11,63-75,199-257] [VERIFIED: src/profiles/resolve.rs:15-40,101-118]
- Suggested additive command surface for planning is `eidetic scan --save [--baseline NAME] [--profile-input FILE --target ID]`, and `eidetic history list`, `eidetic history baseline NAME SNAPSHOT_ID`, `eidetic history compare BEFORE AFTER --format text|json`. Use visibly disjoint selector namespaces such as `id:…` and `baseline:…`; never use an unvalidated name as a filesystem path. Preserve the existing `Scan(ScanArgs)` arguments, ordinary output and exit behavior. Read-only history opens must avoid store initialization. [VERIFIED: src/cli/mod.rs:18-59] [VERIFIED: src/main.rs:69-91] [VERIFIED: docs/SPECIFICATION.md:195-204,298-314]

### 2. Atomic, durable publication with one visible catalog

1. Resolve a dedicated per-user directory such as `$XDG_STATE_HOME/eidetic/history`, falling back to `$HOME/.local/state/eidetic/history`. These are proposed locations. Use private directories and files with Linux modes `0700` and `0600`, refuse unexpected symlinks or non-regular store entries, and keep root, path and underlying error text out of diagnostics. Use a scratch XDG state directory for tests. [CITED: https://docs.rs/directories/6.0.0/directories/struct.BaseDirs.html#method.state_dir] [CITED: https://specifications.freedesktop.org/basedir-spec/latest/]
2. Acquire a fixed writer lock on a separate stable inode, then validate the existing catalog and baseline collisions. For the first implementation, acquire the lock before explicit saved collection and keep it through publication. The existing collector deadline limits the time a stalled provider can keep subsequent writes waiting. Use a bounded lock wait or a typed busy response. Serializing explicit saves gives a stable observation order even when timestamps tie or the wall clock moves backward. Plain scans and existing readers need no writer lock on supported Linux filesystems. [VERIFIED: src/scan/engine.rs:19-44,47-94] [CITED: https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock]
3. On first write, establish a durable empty catalog before creating immutable bodies. If a body exists but the committed catalog is missing, treat the store as invalid. Only a new store or interrupted bootstrap with no bodies may read as empty. Sync any freshly created managed directory entries in their parents.
4. Generate a collision-checked snapshot ID independent of item contents and timestamps. A sufficiently long random temporary suffix from existing `tempfile::Builder::rand_bytes` can supply the opaque ID. Use no-clobber installation and reject collisions. Flush and sync the complete body, publish it under its ID, then sync its parent before any catalog can refer to it. Use same-directory staging for both files. [CITED: https://docs.rs/tempfile/3.27.0/tempfile/struct.Builder.html#method.rand_bytes] [CITED: https://docs.rs/tempfile/3.27.0/tempfile/struct.NamedTempFile.html#method.persist_noclobber] [CITED: https://man7.org/linux/man-pages/man2/fsync.2.html]
5. Stage a catalog containing snapshot metadata in committed order, unique name-to-ID links, and last-complete references. Sync it, atomically replace its visible name and sync its directory before acknowledging success. A reader opens one catalog generation and resolves both selectors from it. Immutable bodies and catalog-only listing make pre-commit orphans unreachable. Leave unreferenced bodies alone in this phase. Distinguish definite failures before publication from a directory-sync failure after the visibility point. In the latter case return an explicit uncertain-commit diagnostic with the safe candidate ID and check that ID before any retry. [CITED: https://docs.rs/tempfile/3.27.0/tempfile/struct.NamedTempFile.html#method.persist] [CITED: https://man7.org/linux/man-pages/man2/fsync.2.html] [CITED: https://man7.org/linux/man-pages/man2/rename.2.html]
6. Validate count and size limits, duplicate IDs/names and pointer membership on load. Keep the catalog metadata-only so reads never load all historical bodies. Select a body limit from the maximum encoded scan or cleanly reject oversized candidates before publication. Keep a stable list order independent of wall clocks. The append-only body/index format is a private implementation detail behind versioned reports.

**Filesystem probe:** A disposable subprocess opened a competing lock and returned the fixture busy status. Disabling only the contender’s lock reached staging and the fixture’s exit marker. The existing index survived a process exit after a staged file sync but before replacement. A reader that had already opened the old index still read that version after a later synced replacement, and a newly opened reader saw the new version. This checks process and visibility behavior on the observed Btrfs mount. Power-loss and other filesystem behavior need separate evidence. [VERIFIED: disposable Linux process probe in this research session]

### 3. Coverage, scope comparability and immutable comparison

- Track completeness and comparability separately. A complete empty scope can advance the reference when its compatibility key is known. Use capture target, collector, scope and policy version plus effective population evidence. Changes to unrelated included/excluded collectors do not change the key for a scope that ran. An excluded, failed, unsupported, absent or withheld scope leaves prior pointers intact. The scan plan already separates `Run`, `NotSelected` and `ExcludedByRequest`, with exclusions taking precedence. The coverage vocabulary is `Complete, Excluded, Failed, Partial, Unsupported, Unavailable`. [VERIFIED: src/scan/plan.rs:23-29,56-77] [VERIFIED: src/records/model.rs:156-165]
- Project labels are positional. `Labels::new` keeps outermost roots while the walk still visits nested roots. `label` emits `~/{}` or `<root-{number}>/{}`. An empty capture has no project item whose label could prove the searched root. Capture the effective ordered root set, including nested roots, as checked scope evidence inside the projects collector. A conservative Linux identity uses numeric directory device/inode and available birth identity, plus the home-label relationship and collector policy version, as private metadata. Capture it around the actual work within the same budget. Include only label topology and numeric identity, with no absolute paths or hashes of paths. Scope incompatible or unproven when any evidence is missing, the pre/post identity differs, or a path population cannot be mapped safely. Direct comparison can still explain the coverage gap. [VERIFIED: src/scan/projects.rs:71-117,147-165,200-230] [CITED: https://doc.rust-lang.org/std/os/unix/fs/trait.MetadataExt.html] [CITED: https://doc.rust-lang.org/std/fs/struct.Metadata.html#method.created]
- Apply the same principle to provider relocation. Type fixed sources separately from configurable populations. Qualify the actual source selection for Homebrew, Flatpak, mise and rustup, and the home identity for scopes defined relative to it. Effective overrides that cannot be identified privately become unknown. Source selection metadata is outside the reproducible bytes. Add direct controls for alternate project roots with the same ordinal, nested-root differences, differing target IDs, and different provider roots with equal rendered items or equal content digest. [VERIFIED: src/scan/mod.rs:39-49,139-159] [VERIFIED: src/scan/host.rs:131-151] [VERIFIED: src/scan/tools.rs:295-307]
- Reuse the record layer’s version check, deterministic merge of checked keys and absence rule. `summarize_changes` currently checks `before.confirms_absence` for additions and `after.confirms_absence` for removals. Require scope compatibility before aligning live historical keys and validate completeness on the missing side. Keep gaps separate from real changes, and treat unknown field transitions as uncertainty. Store evidence and record origins once so report versions and reasons do not depend on later live providers or a mutable profile. Preserve Phase 07’s own known-answer fixture through any shared helper change. [VERIFIED: src/records/model.rs:269-289,386-409,444-467] [VERIFIED: src/records/mod.rs:1-24]

### 4. Detect instability where the collector has a stable read contract

- The current Homebrew collector obtains a `Budget` through its registry call but its callback `collect: |env, _| homebrew(env)` does not use it. The receipt reader calls `read_regular` with `MAX_RECEIPT_BYTES: u64 = 1024 * 1024`; the helper verifies regular-file type and uses one bounded read. It does not bracket the read with identity and metadata checks. The receipt is a practical A4 witness without opening any new host configuration file. [VERIFIED: src/scan/tools.rs:46-51,82-86,242-249] [VERIFIED: src/scan/host.rs:184-202]
- Check the opened handle before and after the read and recheck the named path with non-following metadata to catch atomic replacement. Compare file identity, length, and available modification/change time transiently. Parse only the stable read. Use at most one retry with the original deadline and one shared byte allowance across attempts. Read with the same no-untrusted-link/non-regular-file safeguards, and do not launch any package manager. Unresolved churn produces a new fixed uncertainty reason such as `unstable-observation`, preserves other collector results, and makes the affected scope ineligible to advance its pointer. This establishes bounded detection for observations with an appropriate stability witness, with external provider output and full filesystem quiescence outside that claim. [VERIFIED: src/scan/engine.rs:24-44] [VERIFIED: docs/SPECIFICATION.md:225-243] [CITED: https://doc.rust-lang.org/std/os/unix/fs/trait.MetadataExt.html]

## Don't Hand-Roll

| Concern | Use |
| --- | --- |
| Serialization and filesystem primitives | Existing Serde, tempfile, std locking and directory sync. Keep one catalog visibility point. |
| Profile validation | Existing bounded profile parser and catalog. Expose a narrow checked result. |
| Canonical digest and change rules | Existing checked record representation and coverage logic, extended for stored scope compatibility. |
| Output privacy | Existing sanitizer and typed coverage reasons. Keep scan reports separate from the private storage codec. |

## Common Pitfalls

- Separate renames for the history list, baseline and pointers allow a visible inconsistent state. Keep them in a single commit. Test before and after its exact visibility point with independent readers.
- Using the content digest as a snapshot ID collapses captures with distinct timing, coverage or pins. Keep distinct IDs and verify equal-digest captures survive independently.
- Building from raw collector output or letting `Deserialize` instantiate unchecked strings as `SafeId` weakens the retention boundary. Exercise a synthetic marker at the actual CLI store, staged data and diagnostics. [VERIFIED: src/records/mod.rs:29-50] [VERIFIED: src/records/live.rs:223-237]
- Treating all dropped records as removals confuses partial collection, incompatible policy and true absence. Include complete-to-empty, incomplete-to-empty, partial-with-observed-item and return-to-complete controls.
- Extending a timeout for every retry creates a new global workload bound. Pass the original budget and count bytes and attempts across calls.
- A write can commit before stdout fails or the calling process exits. Document how the user can resolve a candidate ID or requested name and avoid blindly repeating a save.
- If the plan itself renames old test selectors, use the current `--bin eidetic` and `CARGO_BIN_EXE_eidetic` wiring. Prior Phase 08 artifacts can name the old binary. [VERIFIED: Cargo.toml:1-4] [VERIFIED: .github/workflows/property-tests.yml:89-103]

## Validation Architecture

**Environment:** The research shell reported `rustc 1.101.0` and `cargo-nextest 0.9.155`. These are local observations. CI uses its independently reported toolchain. No new executable is required. [VERIFIED: rustc -V and cargo nextest --version in this session] [VERIFIED: .github/workflows/property-tests.yml:14-34]

| Requirement | Observable control | Suggested verification after implementation |
| --- | --- | --- |
| HIST-01 | Exercise default no-write, explicit save, named partial snapshot, collision refusal, malformed catalog/body refusal, independent reader, process interruption and competing writers. | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(test_history_cli_) or test(test_scan_cli_directories_round_trip)'` plus a targeted store fault suite. |
| HIST-02 | A5 compare original IDs or names after editing/deleting the declaration, adding a new save and making providers unavailable. Verify comparison byte stability for the same output mode. | Same CLI suite, with explicit tests for incompatible schema and incomparable roots. |
| A4 | Block at an injected test synchronization point, interrupt the helper, then reopen with a new process. Inject a metadata change between receipt checks and verify one retry/exhaustion with a real receipt fixture. | Targeted binary tests through `cargo nextest run --locked --bin eidetic --no-tests=fail -E 'test(history::) or test(unstable_observation)'`. |
| Invariants | Generate repeated saves, baseline collisions, complete/partial combinations, policy changes and same-digest captures. Check all references target committed snapshots, complete-only advancement, stable stored round trips, privacy and no false absence. | Add `tests/phase09_properties.rs` and run `cargo test --locked --test phase09_properties`. Required CI already runs the properties glob. Require a positive target count, even if the file is renamed. |

Existing evidence to reuse includes `test_scan_cli_directories_round_trip`, its disposable roots and pre/post tree snapshots, and the path-loaded production record modules in `tests/phase08_properties.rs`. The suggested history filters are prospective and must match the tests as written. Each guarded regression should have a failing control that removes the specific guard. Add deterministic interleaving and commit-fault controls to the property examples. Use the build queue for heavy verification and run the current head’s full locked suite before any push. Record the invariant evidence in the project’s verification artifacts and PR template as applicable. [VERIFIED: tests/e2e_lifecycle.rs:1565-1596] [VERIFIED: tests/phase08_properties.rs:1-47] [VERIFIED: .github/workflows/property-tests.yml:29-58]

## Security Domain

| Concern | Applies | Control |
| --- | --- | --- |
| Access and file safety | Yes | Private per-user directory, regular-file and symlink handling, fixed internal filenames and strict selectors. |
| Input validation and integrity | Yes | Bounded store/declaration reads, exact schema checks, invariant validation and fail-closed diagnostics. |
| Sensitive data and audit output | Yes | Screen before staging, persist only approved evidence, and use typed errors without raw path, receipt, profile contents or tool output. |
| Web authentication, sessions and network transport | Outside the local CLI domain | Preserve the noninteractive local boundary. |

OWASP ASVS is a web application and service standard. The input-validation guidance applies to the untrusted CLI and file boundary here. Scope-source identifiers are evidence for comparison. They carry no authorization and must never be derived from private path strings. The store does not rely on cryptographic signatures for same-user files. [CITED: https://asvs.owasp.org/] [CITED: https://cheatsheetseries.owasp.org/cheatsheets/Input_Validation_Cheat_Sheet.html]

## Assumptions Log

No training-only claims are necessary to plan. Proposed data structures and limits are design recommendations. Filesystem power-loss behavior is expressly scoped to documented primitives and verified separately from process-interruption tests.

## Open Questions

None. The context delegates the store choice, new selector spelling, scope identity and retry cap. The recommendations preserve the existing scan contract and introduce a new local store. No existing data migration or release action is needed for planning.

## Sources

- [Rust File API](https://doc.rust-lang.org/std/fs/struct.File.html) and Context7 `/rust-lang/rust` for lock and sync semantics.
- [tempfile 3.27.0 NamedTempFile](https://docs.rs/tempfile/3.27.0/tempfile/struct.NamedTempFile.html) and [Builder](https://docs.rs/tempfile/3.27.0/tempfile/struct.Builder.html) for staging and identifier construction.
- [Linux fsync](https://man7.org/linux/man-pages/man2/fsync.2.html) and [rename](https://man7.org/linux/man-pages/man2/rename.2.html) for namespace visibility and durability boundaries.
- [directories 6.0.0 API](https://docs.rs/directories/6.0.0/directories/struct.BaseDirs.html#method.state_dir) and [XDG Base Directory Specification](https://specifications.freedesktop.org/basedir-spec/latest/) for per-user state.
- [SQLite atomic commit](https://www.sqlite.org/atomiccommit.html) for comparative transaction semantics and filesystem limits.
- [OWASP ASVS](https://asvs.owasp.org/) and [OWASP Input Validation Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Input_Validation_Cheat_Sheet.html) for defense-in-depth guidance.
