# Phase 6: Profiles and targets — Context

**Gathered:** 2026-12-13
**Status:** Ready for planning

<domain>
## Phase Boundary

Declare versioned intent before a machine exists, resolve pinned profile inheritance with provenance, and preview parent updates against independently identified targets. Phase 6 implements PROF-01 and PROF-02 and supplies the profile and preview portions of A6 and A7.
</domain>

<decisions>
## Implementation Decisions

### Parent update previews

- **D-01:** Compare the pinned parent revision, the proposed parent revision, and the linked profile's local overrides or omissions in a read-only three-way preview.
- **D-02:** Flag overlapping incompatible edits and preserve explicit omissions in the preview.
- **D-03:** Identify affected linked targets. Preserve all assignment and profile pins and the independent target histories during preview.

### Inheritance and target identity

- **D-04:** Follow the PRD's distinction between standalone and linked profiles, per-value origins, and independent target identities and histories. Reject inheritance cycles.
- The planner owns routine, reversible choices within the PRD, including internal types, report formatting and fixture layout.
</decisions>

<canonical_refs>
## Canonical References

- `.planning/ROADMAP.md` — Phase 6 scope, dependency and acceptance coverage.
- `.planning/REQUIREMENTS.md` — PROF-01 and PROF-02.
- `docs/PRD-v0.1.md` — Domain model, R4 and acceptance scenarios A6 and A7.
- `docs/ENVIRONMENT_HISTORY.md` — Linked and independent configuration examples and conflicting edit behavior.
- `.planning/phases/05-taxonomy-and-component-identity/05-CONTEXT.md` — Logical component identity and compatibility decisions.
</canonical_refs>

<code_context>
## Existing Code Insights

- `src/taxonomy/identity.rs` establishes the separation of a logical component from a target-specific installation. Its fixture-local target type is scoped to the taxonomy module.
- `src/taxonomy/mod.rs`, `src/cli/mod.rs` and `src/main.rs` provide the existing read-only fixture demonstration pattern and text/JSON output.
- Keep profile and target intent separate from the existing UDE sync state in `src/sync/state.rs`.
</code_context>

<specifics>
## Specific Ideas

Start with the PRD's laptop, linked VM with an explicit compiler pin, and independent container. Show how the same compiler observation can have different intent origins and how the parent preview reports a conflicting edit without advancing the linked target.
</specifics>

<deferred>
## Deferred Ideas

Canonical digests and retention belong to Phase 7. Live collection, retained snapshots, full drift comparison, profile editing and clone resolution belong to later phases. Target provisioning belongs to v0.2.
</deferred>
