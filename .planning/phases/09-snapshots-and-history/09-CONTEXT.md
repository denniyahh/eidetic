# Phase 9: Snapshots and history - Context

**Gathered:** 2026-12-30
**Status:** Ready for planning

<domain>
## Phase Boundary

Save local immutable snapshots, name baselines, list history and compare retained observations. Capture coverage and revision provenance, preserve the prior good state through interrupted writes, and keep the most recent complete evidence for each comparable scope. This phase covers HIST-01, HIST-02, A4 and A5.

</domain>

<decisions>
## Implementation Decisions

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

</decisions>

<canonical_refs>
## Canonical References

Downstream agents must read these before planning or implementing.

- `.planning/ROADMAP.md` — Phase 9 boundary and future phase ownership.
- `.planning/REQUIREMENTS.md` — HIST-01 and HIST-02.
- `.planning/PROJECT.md` — Local control and compatibility with existing UDE project state.
- `docs/PRD-v0.1.md` — R2, R3 and R6, with acceptance cases A4 and A5.
- `docs/ENVIRONMENT_HISTORY.md` — The Save and Compare workflow, comparable coverage and interrupted collection.
- `docs/SPECIFICATION.md` — Section 2.4 defines the existing scan CLI, resource limits and provisional report.
- `.planning/phases/06-profiles-and-targets/06-CONTEXT.md` — Exact revision pins and independent target histories.
- `.planning/phases/07-canonical-representation-and-privacy/07-CONTEXT.md` — Safe canonical projection, versioned comparison and independent retention and export consent.
- `.planning/phases/08-system-discovery/08-CONTEXT.md` — Collector coverage, scan limits and read-only defaults. The live binary is now `eidetic`.

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets

- `src/records/mod.rs` screens collector items before `src/records/live.rs` produces a versioned `ScanProjection`. The item digest excludes coverage and the capture timestamp.
- `src/records/model.rs` has Phase 07 comparison and compatibility logic. Use the applicable rules on the saved live projection and its coverage.
- `src/scan/engine.rs` shares a deadline across a collector's operations. `src/scan/coverage.rs` and `src/scan/report.rs` connect typed outcomes to the existing report.
- `src/profiles/resolve.rs` resolves exact revision references and exposes target metadata and history. `src/profiles/input.rs` validates bounded caller-supplied non-secret declarations.

### Established Patterns

- `src/sync/state.rs` uses a staged temp-file save for project sync state. It is a local reference for file publication. Research the durability and concurrency requirements of the new store separately.
- `tests/phase07_properties.rs` and `tests/phase08_properties.rs` show how the repository runs record and collector property checks.

### Integration Points

- `src/cli/mod.rs` and `src/main.rs` own command parsing and dispatch. `src/scan/mod.rs` assembles the live result for the existing text and JSON outputs.

</code_context>

<specifics>
## Specific Ideas

For A4, begin with a named good snapshot, then interrupt a candidate save and force one collector to remain unstable. Assert that the old name still resolves and that a subsequent partial save exposes its own coverage. For A5, compare two retained IDs, edit the profile declaration and take a third snapshot. Repeat the first comparison and assert that the changes and captured revision references agree.

</specifics>

<deferred>
## Deferred Ideas

- Handle [issue #20](https://github.com/denniyahh/eidetic/issues/20) on a separate sync fix. The issue records source tracing and a permission check, with a full push reproduction still pending. Snapshot history does not use the override publication path, so the issue need not precede Phase 9. Do not exercise the reported case through a real push.
- Continue reading legacy project names under the existing compatibility contract. Any sunset requires an explicit operator decision and its own compatibility scope.
- Phase 10 owns desired-state comparisons and profile editing. Phase 11 owns monitoring and gap reconciliation. Pruning and retention of real file contents require separate policy decisions.

</deferred>
