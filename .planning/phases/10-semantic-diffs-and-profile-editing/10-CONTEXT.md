# Phase 10: Semantic diffs and profile editing - Context

**Gathered:** 2026-12-31
**Status:** Ready for planning

<domain>
## Phase Boundary

Deliver DIFF-01 and DIFF-02 through offline explanation and selective profile revisions. No provisioning, monitoring or data migration.
</domain>

<decisions>
## Implementation Decisions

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

### Operator-approved public interface

- **D-08:** Add `eidetic diff` and `eidetic profiles edit` with versioned JSON. Default to preview. Only explicit save may create a new declaration file. Preserve existing commands and formats.
- **D-09:** Allow an optional versioned mapping file on these new commands for exact observed fields, alternative providers, unmanaged items and dependencies. Missing evidence stays unknown. Do not infer a link from names or change stored profiles and history to add one.

### the agent's Discretion

Internal module boundaries, fixture layout and test helpers. Public CLI and wire changes require operator approval.
</decisions>

<canonical_refs>
## Canonical References

- `.planning/ROADMAP.md` — Phase 10 scope and acceptance
- `.planning/REQUIREMENTS.md` — DIFF-01 and DIFF-02
- `docs/PRD-v0.1.md` — R3 and R4, A3, A5–A7 and A9
- `docs/ENVIRONMENT_HISTORY.md` — Effective values and reversal
- `docs/SPECIFICATION.md` — Existing scan, pin and coverage contracts
- `.planning/phases/09-snapshots-and-history/09-CONTEXT.md` — Historical comparison boundary

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `src/profiles/input.rs` accepts string keys and set or omit operations. `src/profiles/resolve.rs` tracks origins. Reuse `src/profiles/preview.rs` for linked impact.
- `src/scan/history/compare.rs` and `src/scan/history/scope.rs` handle saved evidence and population checks.

### Established Patterns
- Follow `src/records/live.rs` for screened live observations. Keep optional TypeSafe judgments in `src/semantic/mod.rs` outside deterministic comparisons.

### Integration Points
- Check `src/cli/mod.rs` and `src/main.rs` for routing. Establish tested mappings between opaque profile keys and supported facts before inferring drift.
</code_context>

<specifics>
## Specific Ideas

Exercise the same older compiler on a pinned VM and an unpinned laptop. Deny then restore collector access. Replay immutable inputs after a later edit. Preview a conflicting child and an independent copy. Check both renderers and errors with a synthetic secret.
</specifics>

<deferred>
## Deferred Ideas

Phase 11 owns monitoring. Phase 12 owns cloning. Leave provider verification and provisioning to later work.
</deferred>
