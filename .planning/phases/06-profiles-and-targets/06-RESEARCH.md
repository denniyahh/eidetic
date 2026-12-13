# Phase 06: Profiles and targets — Research

**Researched:** 2026-12-13
**Domain:** Pinned local intent, target identity and read-only update previews
**Confidence:** High for phase contracts and repository patterns. Implementation shapes below are recommendations for the planner.

<user_constraints>
## User Constraints

### Parent update previews

- **D-01:** Compare the pinned parent revision, the proposed parent revision, and the linked profile's local overrides or omissions in a read-only three-way preview.
- **D-02:** Flag overlapping incompatible edits and preserve explicit omissions in the preview.
- **D-03:** Identify affected linked targets. Preserve all assignment and profile pins and the independent target histories during preview.

### Inheritance and target identity

- **D-04:** Follow the PRD's distinction between standalone and linked profiles, per-value origins, and independent target identities and histories. Reject inheritance cycles.
- The planner owns routine, reversible choices within the PRD, including internal types, report formatting and fixture layout.

### Deferred Ideas

Canonical digests and retention belong to Phase 7. Live collection, retained snapshots, full drift comparison, profile editing and clone resolution belong to later phases. Target provisioning belongs to v0.2.
</user_constraints>

## Summary

Model profile revisions, targets, and historical assignment references as distinct objects. Resolve the exact parent chain before rendering either format. Compute a preview from immutable inputs, using the pinned parent's resolved values as the base, the proposed parent's resolved values as incoming state, and the selected child's declared changes as local intent. Report outcomes by stable intent key and attach profile revision provenance. Preserve all stored decisions and history.

A6 can be exercised using synthetic compiler evidence: show different desired values and origins for the laptop and the explicitly pinned VM, with an expectation-match assertion for the demonstration. Live collection and general drift classification belong to later phases. A7 requires a fixture that compares a conflicting linked profile and an independent container under the same parent proposal, reporting the conflict and proving both histories and pins stay fixed. [VERIFIED: docs/PRD-v0.1.md:98-99,108-115] Acceptance phrases include “Both show the origin of the requested version” and “An independent clone stays fixed.”

**Primary recommendation:** Add an isolated domain module and a thin read-only `ude` entry point. A small explicitly supplied local intent document, or an equivalent user-callable input boundary, lets callers declare their own profiles and target assignments before observations exist. Use the synthetic story as an executable fixture, keeping the input format provisional until Phase 7.

## Architectural Responsibility Map

| Capability | Primary tier | Boundary |
| --- | --- | --- |
| Open and decode a local declaration | CLI adapter | Accept an explicitly selected source, validate shape, and pass checked data to the domain |
| Revision index and effective intent | Local Rust domain | Exact reference lookups, cycle diagnosis, explicit omissions and source revision per effective value |
| Target identity and history | Local Rust domain | Target IDs and current/historical assignment references independent of profile IDs and display names |
| Parent update preview | Local Rust domain | Compare supplied revisions and local intent over immutable data |
| Text and JSON presentation | CLI adapter | Render the same validated report, with stable row order and an unambiguous invalid-input exit |
| Storage, collection, and applying changes | Later phases | Preserve UDE sync state and host state during this phase |

<phase_requirements>
## Phase Requirements

| ID | Description | Research support |
| --- | --- | --- |
| PROF-01 | Standalone and linked profiles pin a revision. Resolve inheritance and omissions with per-value provenance and reject cycles. | Immutable composite revision keys, explicit local operations, graph validation, and source attribution |
| PROF-02 | Targets retain independent identities, profile assignments and history. Preview conflicting parent updates without advancing children. | Independently keyed targets, pinned historical references, three-way classification and read-only test |
</phase_requirements>

## Standard Stack

| Existing tool | Locked or observed version | Role |
| --- | --- | --- |
| Rust standard library | Cargo reports `1.100.1` | Typed IDs, ordered indexes and sets, bounded local read |
| `clap` | `4.6.7` | Derive-based CLI, [VERIFIED: Cargo.lock:129-130] `name = "clap"`, `version = "4.6.7"` |
| `serde` and `serde_json` | `1.0.229`, `1.0.157` | Typed local declarations and report serialization, [VERIFIED: Cargo.lock:639-640,669-670] `name = "serde"`, `version = "1.0.229"`, `name = "serde_json"`, `version = "1.0.157"` |
| `tempfile` | `3.27.0` | CLI fixture roots, [VERIFIED: Cargo.lock:730-731] `name = "tempfile"`, `version = "3.27.0"` |
| cargo-nextest | Local `0.9.152` | Targeted JUnit-backed RED/GREEN and full-suite run, measured with `cargo nextest --version` |

Use the existing lockfile. No new packages or installation steps are needed for the recommended design.

## Architecture Patterns

### Revision and target identity

Keep profile ID, revision ID, and target ID distinct. Index profile revisions by the pair of profile and revision IDs. A linked revision pins an exact parent pair. Standalone data is self-contained and can be resolved without any target. Do not derive target identity from hostname, machine ID, profile assignment, or observed values. Permit two targets to pin the same profile revision and keep each history independent.

Use a logical component or declared setting key. The existing taxonomy distinguishes that concept from an installation. [VERIFIED: src/taxonomy/identity.rs:9-13,21-22,53-60] `struct ComponentId` has `class: &'static str` and `name: String`. The fixture has `pub(super) struct TargetId(&'static str)` and a private-field `pub(super) struct InstallationKey` containing `component: ComponentId`, `target: TargetId`, `scope: ScopeId`, `provider: ProviderId` and `slot: SlotId`. A general profile should not depend on this fixture-only target or installation representation.

Index with duplicate checks rather than last-writer-wins insertion. Check missing parent, assignment, and history references before output. Follow exact parent pairs with an active/visited set. Repeating a revision on the active path is a cycle, including a direct self-loop. Shared ancestors across different resolution requests are valid. An iterative single-parent walk avoids unbounded recursion. An ordered map iterates by key, supporting deterministic output without canonical digest work. [CITED: https://doc.rust-lang.org/std/collections/struct.BTreeMap.html]

### Local intent and provenance

Keep three different situations representable: no local entry (inherit), an explicit set (including a pin equal to the old parent), and an explicit omission. Resolve ancestors first, then apply child operations. Carry the exact originating profile and revision for every set value and explicit omission. An inherited value from a grandparent retains the grandparent origin. An override erased from local declarations reverts to inheritance, while an explicit omission remains visible. Do not use a JSON null or missing output row to represent every kind of absence.

A target's current assignment and each historical record carry exact revision references. A later supplied assignment can point to another revision without rewriting older records. Use opaque synthetic observation identifiers or references to illustrate history while leaving snapshot retention to Phase 9. A profile revision is resolvable without targets or a live machine. These recommendations follow the product's pinned inheritance and independent history contracts. [VERIFIED: docs/ENVIRONMENT_HISTORY.md:20-29,31-41] “Multiple targets can use the same configuration” and “Compare each scan with the effective configuration assigned at scan time.”

### Parent update preview

Validate that the proposal belongs to the pinned parent's profile and use exact revision IDs for both inputs. Compare effective parent values by logical setting, with provenance kept separately so a new origin with the same desired value does not invent an incompatible edit. Use a common-base comparison as a conceptual pattern. Git documents three-way merge over a base and two inputs. Its object-writing merge command is unnecessary for a pure domain calculation. [CITED: https://git-scm.com/docs/git-merge-tree.html]

| Pinned to proposed parent value | Local declaration | Expected preview result |
| --- | --- | --- |
| Unchanged | Explicit set or omit | Preserve and explain the local intent |
| Changed | No declaration | Show the proposed inherited value, or show removal if the proposal lacks it |
| Changed | Explicit set agrees with the proposal | Preserve local origin and report agreement |
| Changed | Explicit set differs from the proposal, including proposed removal | Flag incompatible overlap and show the retained local value |
| Parent removes the setting | Explicit omission | Preserve the omission and report agreement on effective absence |
| Parent adds or changes a value | Explicit omission | Preserve the omission and report incompatible overlap |

Build one report containing exact base/proposal/child references, affected target IDs using the selected child revision, and rows with base, proposal, local operation/result and reason. If the preview covers multiple linked children, enumerate each child with an applicable pinned parent and map each result to its assigned targets. A target pinned to another child revision does not inherit the preview through a matching label. Any transitive impact report should disclose the exact link path and never simulate silent advancement. Omit a write/apply operation. A valid report containing conflicts is a reviewable result. Decide exit semantics explicitly in the plan and use a separate error outcome for invalid data.

### Repo integration

The entry point is `ude` under the current `Commands` enum. Add a domain branch alongside the taxonomy pattern and avoid changing existing CLI handlers. [VERIFIED: src/cli/mod.rs:4-15,17-51; src/main.rs:65-76] The analog is `Taxonomy(TaxonomyCommands)` → `TaxonomyAction::Demo { format }` → `taxonomy::run_demo(format)`; it uses `#[arg(long, value_enum, default_value = "text")]` for a `TaxonomyFormat` of `Text` or `Json`. In the taxonomy renderer, validated rows are sorted and both formats derive from one report. [VERIFIED: src/taxonomy/mod.rs:154-199] Reuse the approach represented by `rows.sort();`, `serde_json::to_string(&report)` and `write_report(fixtures::batches(), format, io::stdout().lock())`. Maintain the existing UDE state boundary. [VERIFIED: src/sync/state.rs:47-64] `ProjectState` is documented as “Project synchronization state persisted in `.ude/state.json`.”

## Don't Hand-Roll

| Problem | Use |
| --- | --- |
| CLI parsing and format choices | Existing clap derive approach |
| Structured safe serialization | Existing serde and serde_json |
| Deterministic maps and membership checks | Standard ordered collections |
| Process-level hermetic test setup | Existing temporary directories, isolated HOME/XDG and `CARGO_BIN_EXE_ude` |
| Generic text merge for typed setting intents | A small explicit three-way decision table over the domain values |

## Common Pitfalls

- Missing values, unknown observations and explicit omissions are separate. Unknown evidence has no authority to remove intent.
- Compare semantics before provenance, while preserving explicit local declarations even when the local value equals the old parent.
- Test dangling pins and cycles before emitting report rows. Check duplicates before an index could discard evidence.
- Report target impact from exact pinned assignment edges. A label match, endpoint kind or shared profile name proves no relationship.
- Keep preview arguments borrowed and isolate the output writer. Avoid host configuration discovery, subprocess-based comparison and accidental writes through existing synchronization machinery.
- Provisional JSON is a Phase 6 input/output contract. Keep canonical hashing, formal schema migration, arbitrary secret-bearing config, clone resolution and writes to target environments out of it.

## Project Constraints (from AGENTS.md)

- Preserve the current Rust CLI and compatibility with the existing UDE state contract.
- Supply deterministic structured output and human-readable results.
- Fedora Atomic work runs without `dnf` or privileged host operations. No host scanning, package management, service changes, credential prompts, or unbounded log reads are needed.
- Use controlled synthetic fixtures. Keep secret values out of inputs, logs and reports. Do not invoke chezmoi as part of this phase.
- Follow normal project entry points, named regression controls and tracked check conventions. Changes and pushes belong to later execution.

## Validation Architecture

### Test framework

| Property | Value |
| --- | --- |
| Framework | Existing Rust test harness, cargo-nextest `0.9.152` on this host |
| Config | [VERIFIED: .config/nextest.toml:3-8] `[profile.default.junit]` and `path = "junit.xml"` |
| Quick run | `cargo nextest run --locked --no-tests=fail -E 'test(profiles::) | test(test_profiles_)'` after the corresponding tests are authored |
| Full suite | `cargo nextest run --locked --no-tests=fail` |
| Formatting and lint at execution | `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings`; follow the Rust verification skill and project Git gates |

### Phase requirements to test map

| Requirement | Test evidence | Proposed targeted command | Scaffold |
| --- | --- | --- | --- |
| PROF-01 | Resolve a standalone revision with zero targets. Resolve multi-hop linked inheritance, exact historical parent rather than newest, an override, and an explicit omission with origins. Cycle and dangling pin report bounded errors; removing the offending edge fixes the otherwise identical graph. | `cargo nextest run --locked --no-tests=fail -E 'test(profiles::)'` | In-task Rust tests |
| PROF-02 | Compare old parent, proposal and child local intent. Cover incompatible/equal edits, incoming removal, omission persistence and exact affected-target list. Changing only the incoming value to agree with the local value removes the conflict. Shared profile assignments preserve independent histories. | `cargo nextest run --locked --no-tests=fail -E 'test(profiles::)'` | In-task Rust tests |
| PROF-01 / PROF-02 | Real CLI fixture shows the A6 intent origins and A7 conflict/path with text/JSON parity. Reorder declarations and repeat to compare bytes. Snapshot the scratch tree and compare before/after, and compare all assigned revision/history values. Duplicate and cyclic variants give a nonzero exit and empty stdout. | `cargo nextest run --locked --test e2e_lifecycle --no-tests=fail -E 'test(test_profiles_)'` | Extend existing integration test target |

Use exact per-task test names or filtersets so RED proves a named assertion fails. An empty selection, compile error, or timeout is not failing-behavior evidence. `--no-tests=fail` makes an empty selection exit with code 4. [CITED: https://nexte.st/docs/running/#other-runner-options] For a first CLI tracer, assert a missing or wrong response and then rerun the identical fixture after implementing the handler, so the test detects the intended behavior. For read-only checks, plant a benign control file and snapshot an isolated tree, including input and history files. The existing analog [VERIFIED: tests/e2e_lifecycle.rs:58-70,454-476] already uses `env!("CARGO_BIN_EXE_ude")` and `assert_eq!(snapshot_tree(root.path()), before);`.

Run targeted tests per task and the full suite at the phase gate. The existing runner and test targets suffice. Add new fixtures and behavior tests in their implementation tasks rather than creating standalone runner infrastructure. No Phase 6 Rust tests were executed during planning research.

## Security Domain

The local CLI has an input validation and host boundary. No authentication, session, network or cryptographic feature is required by the proposed solution. Treat user-supplied identifiers and files as data ([VERIFIED: docs/PRD-v0.1.md:83-87] “exclude raw credentials and private keys from snapshots, logs and exports”).

| Threat pattern | STRIDE | Control and evidence |
| --- | --- | --- |
| Duplicate IDs, forged reference or cycle | Tampering / denial of service | Check uniqueness and reference validity, terminate a cyclic walk and emit no partial success report. Include repaired controls. |
| File or preference contents echoed in diagnostics | Information disclosure | Constrain accepted intent fields and identifiers, reject unsupported fields, and keep messages free of raw input bytes. Use a benign invalid-input marker to test omission from stderr. |
| Unexpected file or target updates during preview | Tampering | Open the declaration read-only, run a pure preview and compare the scratch tree and historical refs before and after. |
| Excessive local input | Denial of service | For file input, set and test a documented byte bound and use iterative graph traversal. A bounded domain model needs no host probes or recursive expansion of includes. |

## Sources and verification

- Repository sources and locked dependencies cited at the claims above.
- [Rust standard-library ordered map docs](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html).
- [cargo-nextest runner docs](https://nexte.st/docs/running/).
- [Git's three-way comparison documentation](https://git-scm.com/docs/git-merge-tree.html).
- Context7 lookup returned `fetch failed` in this environment. Official documentation and installed tool versions supplied the relevant facts. No current branch knowledge graph was present according to GSD's graph status check.
