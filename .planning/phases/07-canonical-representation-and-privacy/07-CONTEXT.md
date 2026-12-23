# Phase 7: Canonical representation and privacy - Context

**Gathered:** 2026-12-23
**Status:** Ready for planning

<domain>
## Phase Boundary

Define and verify comparable, versioned Eidetic records and the privacy boundary before retention or export. Deliver DATA-01 and DATA-02 with synthetic fixtures. Live discovery starts in Phase 8. The existing UDE command and state formats and the prior Eidetic CLI contracts remain compatible.

</domain>

<decisions>
## Implementation Decisions

### Comparable content

- **D-01:** [auto] Use a deterministic projection of privacy-safe reproducible fields. Sort unordered records by stable keys and retain the order of sequences where it carries meaning. Keep capture timestamps, usage and collector diagnostics in the observation envelope. It makes equivalent captures comparable and keeps coverage evidence available.

### Schema compatibility

- **D-02:** [auto] Version the representation and normalization rules. Compare only under a supported, common contract and identify the incompatible version when comparison is unavailable. It prevents version differences from being reported as content drift.

### Sensitive fields

- **D-03:** [auto] Build a safe projection before serialization, fingerprinting or rendering. Known sensitive values become absent values or safe typed references. Unknown or unscreenable content is omitted with a safe reason. Reference identifiers must contain approved metadata and must never derive from the sensitive value. It keeps raw values and their fingerprints out of comparison, retention and diagnostics.

### Content retention

- **D-04:** [auto] Default to metadata and safe references. Require per-artifact selection and an explicit retention policy for eligible content. Apply the same screening boundary before any retained bytes or content digest are created. Exercise this gate with synthetic artifacts. It permits intentional retention without recording file contents by default.

### Export

- **D-05:** [auto] Require explicit export intent and field selection. Derive preview, JSON and human-readable output from the same safe record and apply further redaction before rendering. Consent to retain content does not authorize exporting it. It keeps both formats consistent and gives the user control of disclosure.

### Verification

- **D-06:** [auto] Use the existing fixture-first pattern. Check permutation and timestamp invariance, significant content changes and incompatible versions. Exercise a synthetic sensitive marker through both output formats, diagnostics, digest input and the content retention gate. Include controls that fail if a boundary is bypassed. It covers A1 and A9 at fixture scope without reading host data.

### Planner Discretion

Choose internal types, serialization details, version field names and fixture entry points. Reuse established digest and screening implementations where appropriate. Keep the Phase 07 format internal to the fixture and subsequent in-repository consumers until the public contract is approved. Preserve Phase 06's caller-supplied non-secret profile intent contract.

</decisions>

<canonical_refs>
## Canonical References

Read these before planning or implementing.

- `.planning/ROADMAP.md` — Phase 7 scope and the handoffs to discovery and snapshots.
- `.planning/REQUIREMENTS.md` — DATA-01 and DATA-02.
- `.planning/PROJECT.md` — UDE compatibility, local control and live discovery boundary.
- `docs/PRD-v0.1.md` — Reproducible content, privacy and fixtures for A1 and A9.
- `docs/ENVIRONMENT_HISTORY.md` — The distinction between comparable content, evidence and retained files.
- `.planning/phases/05-taxonomy-and-component-identity/05-CONTEXT.md` — Identity, uncertainty and fixture conventions.
- `.planning/phases/06-profiles-and-targets/06-CONTEXT.md` — Pinned revisions and independent target history.
- `.planning/phases/06-profiles-and-targets/06-LEARNINGS.md` — Existing operator decision on caller-supplied profile intent.

</canonical_refs>

<code_context>
## Existing Code Insights

- `src/taxonomy/identity.rs` separates component identity from installation identity and sorts validated fixture observations. Build on those semantics when choosing comparison keys.
- `src/taxonomy/classification.rs` has typed evidence and safe-reference concepts. Check each projected field independently before it becomes comparable or exportable.
- `src/taxonomy/mod.rs` demonstrates common text and JSON fixture output.
- `src/sanitizer/mod.rs` provides byte screening and findings that omit matched values. Use it as an additional check at the privacy boundary.
- `src/sync/state.rs` owns the existing UDE sync format. Eidetic observation records have their own compatibility contract.

</code_context>

<specifics>
## Specific Ideas

Use shuffled fixture observations with changed capture timestamps as the A1 case. Use an otherwise comparable fixture containing a synthetic sensitive setting as the A9 case. Check that both report formats give consistent coverage and change counts at fixture scope.

</specifics>

<deferred>
## Deferred Ideas

- Phase 8 owns live discovery and collector selection.
- Phase 9 owns durable snapshot history, baselines and atomic interruption recovery.
- Confirm any policy for pruning real retained content, including shared artifact lifetime, before operating on user data.

</deferred>

*Context gathered 2026-12-23.*
