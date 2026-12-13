---
phase: 05-taxonomy-and-component-identity
status: ready-for-planning
source: docs/PRD-v0.1.md
---

# Phase 05 — Taxonomy and component identity

<domain>
## Phase Boundary

Give the future scanner and profile editor a common language for identifying installations and comparing capabilities. Start with deterministic synthetic fixtures. Preserve all existing UDE commands and state formats. The approved PRD defines the scope. Implementation choices below are proposed planning defaults.
</domain>

<decisions>
## Implementation Decisions

### Classification
- **D-01:** Model the PRD classes and independent dimensions. Distinguish unknown evidence from absence. Unknown utilization carries no policy authority.
- **D-02:** Separate a logical component from its target-specific installation. A stable scope, provider and installation slot distinguish side-by-side instances. Version, content hash, timestamp and observed usage stay outside identity.
- **D-03:** Model dependency and capability relationships explicitly. Provider alternatives remain unverified until a later behavioral check. Ambiguity and dangling references require deterministic diagnostics.
- **D-04:** Use synthetic Fedora and macOS fixtures in a read-only, deterministic demonstration. Include an upgrade, parallel installs, different scopes, missing evidence and provider alternatives. Keep raw private data out of fixtures and diagnostics.

### Discretion
The planner owns internal Rust type names and module boundaries. Treat fixture formats as provisional until Phase 07. Preserve the current CLI name.
</decisions>

<canonical_refs>
## Canonical References

- docs/PRD-v0.1.md — Domain model, classification, R1–R6 and A1, A6, A8, A9.
- docs/ENVIRONMENT_HISTORY.md — Comparison semantics and absent evidence.
- docs/host-probes.md — Fedora field examples.
- docs/data-model-proposal.md — Historical storage option.
</canonical_refs>

<deferred>
## Deferred Ideas

Inheritance belongs to 06, persistent digests and retention to 07, live collection to 08, comparisons and monitoring to 09–11 and target resolution to 12. Provisioning starts in v0.2.
</deferred>
