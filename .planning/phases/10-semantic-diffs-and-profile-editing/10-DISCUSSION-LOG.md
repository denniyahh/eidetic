# Phase 10: Semantic diffs and profile editing - Discussion Log

**Date:** 2026-12-31

[--auto] Selected all gray areas — Comparison inputs, Historical intent, Evidence, Explanation, Reports, Editing, Impact. All selections below are recommended defaults.

## Comparison inputs

Which references govern a comparison?

| Option | Description | Selected |
|---|---|---|
| Recommended | Compare two exact target assignments, two resolved revisions, two saved observations, or a saved observation against desired intent. Resolve baselines to IDs and show both sides and origins. Label an explicitly selected alternative as hypothetical. | [auto] ✓ |
| Alternative | Use the latest assignment | |

Moving assignments would rewrite the explanation.

## Historical intent

What can a stored pin prove?

| Option | Description | Selected |
|---|---|---|
| Recommended | Use the capture’s exact pin for historical intent. Require the matching declaration and identify it as supplied evidence. A pin alone cannot authenticate past content. With missing or unassigned intent, report unknown and preserve factual comparisons. | [auto] ✓ |
| Alternative | Infer from current target | |

History retains IDs only.

## Evidence

When does absence count?

| Option | Description | Selected |
|---|---|---|
| Recommended | Match stable components and fields with explicit provider and slot identity. Require comparable populations and complete relevant coverage on the absent side for absence claims. Across targets show side-by-side facts without inferring temporal removal. Keep known changes alongside gaps. | [auto] ✓ |
| Alternative | Treat missing as removed | |

Denied scopes and unrelated populations would create false removals.

## Explanation

How should a difference be classified?

| Option | Description | Selected |
|---|---|---|
| Recommended | Separate factual changes from reasons. Show origins for inherited, overridden and omitted intent. A matching pin is intentional. A proven contradiction is drift. Require explicit correspondence for provisional substitutions and known unmanaged status for extras. Ambiguous mappings or unavailable facts stay unknown. | [auto] ✓ |
| Alternative | Compare strings alone | |

The same compiler version can satisfy one target and violate another.

## Reports

What can reviewers see and select?

| Option | Description | Selected |
|---|---|---|
| Recommended | Render stable text and versioned JSON from one screened result with matching counts, coverage, reasons, sources and safe before/after values. Filter by stable setting identity or reason while retaining relevant gaps. Withhold sensitive or ambiguous values from output, diagnostics and adoption. | [auto] ✓ |
| Alternative | Render formats independently | |

One projection keeps counts and privacy consistent.

## Editing

What changes for one selected key?

| Option | Description | Selected |
|---|---|---|
| Recommended | Copy a safe explicit value to a chosen revision’s successor, promote to a chosen shared ancestor’s successor, revert by dropping the local entry, or omit with an explicit tombstone. Preserve every unselected entry, the source, old revisions, assignments and observations. Never apply host changes. | [auto] ✓ |
| Alternative | Rewrite the resolved profile | |

Flattening would erase inheritance and unrelated overrides.

## Impact

When is saving safe?

| Option | Description | Selected |
|---|---|---|
| Recommended | Preview the effective change, origins, known dependencies, affected targets, linked descendants and conflicts. Mark missing dependency information unknown. Show hypothetical repins separately. Block ambiguous or stale edits and invalid ancestry. Require explicit save of the exact preview to a fresh revision. No automatic repins or conflict resolution. | [auto] ✓ |
| Alternative | Cascade to linked targets | |

A shared edit must leave pinned descendants and independent copies fixed.

## the agent’s Discretion

Internal structure and fixtures.

## Deferred Ideas

Monitoring, cloning and provisioning.

## Operator decision on the public interface

The operator chose additive `eidetic diff` and `eidetic profiles edit` commands with versioned JSON. Preview by default and save only explicitly to a new declaration file. Preserve existing commands and formats.

## Operator decision on mapping evidence

The operator approved the optional versioned mapping file for both new commands. It can identify exact fields, alternative providers, unmanaged items and dependencies. Missing evidence stays unknown. This resolves the research question without reserving existing profile keys.
