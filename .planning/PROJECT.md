# Eidetic

## What This Is

Eidetic gives developers a local, reviewable record of their environments. It discovers system state, preserves comparable observations, explains changes, and previews how selected configuration and capabilities would carry to another machine.

## Core Value

Developers can understand what changed and decide what to reproduce before modifying a target.

## Requirements

### Validated

- The Eidetic CLI reads project state and configuration saved under the former UDE names. Prior verification belongs to the [UDE archive](archive/ude/ROADMAP.md).
- Phase 05 verified a read-only taxonomy demo with stable component and installation keys, validated relationships, and explicit evidence gaps using synthetic Fedora and macOS fixtures. [Phase verification](phases/05-taxonomy-and-component-identity/05-VERIFICATION.md)

- Phase 06 verified exact profile revisions, inheritance and omissions with provenance, independent target histories, and read-only parent update previews. [Phase verification](phases/06-profiles-and-targets/06-VERIFICATION.md)

- Phase 07 verified versioned canonical capture bytes, coverage-aware comparisons, and separate screened retention and selected export using synthetic records. [Phase verification](phases/07-canonical-representation-and-privacy/07-VERIFICATION.md)

- Phase 08 verified a read-only system scan for Fedora Atomic with selectable scopes, per-collector coverage and withheld private names. [Phase verification](phases/08-system-discovery/08-VERIFICATION.md)

- Phase 09 verified explicit local saves, immutable named baselines and exact profile pins, and offline comparison with scope evidence and interruption controls. [Phase verification](phases/09-snapshots-and-history/09-VERIFICATION.md)

- Phase 10 verified semantic comparisons, explicit evidence mappings and selective edits with preview and confirmed save. [Phase verification](phases/10-semantic-diffs-and-profile-editing/10-VERIFICATION.md)

### Active

- Recover persistent changes across optional monitoring gaps.
- Preview selective cloning. See the [active milestone requirements](REQUIREMENTS.md).

### Out of Scope

- Applying a cloning plan or provisioning a target in v0.1. These start in the [Reproduction milestone](MILESTONE-STRATEGY.md).

## Constraints

- Retain local control and avoid collecting secret values.
- Preserve project state compatibility with existing UDE installations.
- Live discovery covers Fedora Atomic only. Phases 05-07 used synthetic observations.

## Key Decisions

| Decision | Rationale |
|---|---|
| Plan against the full candidate PRD with research scoped to each phase | Preserve the agreed product direction while validating each phase against current evidence |
| End v0.1 at cloning previews | Users review what would change before later milestones apply changes |
| Use the root planning directory for Eidetic | DevFlow resolves phase files and plans relative to the repository planning root |
| Pin exact revisions and preserve histories during preview | A proposal shows conflicts and affected target paths before any assignment changes |
| Use caller-supplied non-secret profile intent | The CLI controls token shape and diagnostics. The operator accepted the declaration boundary in Phase 06. |
| Preserve the v1 canonical key order across code declaration changes | Reproducible bytes carry a version contract and need a multi-record known answer |
| Require independent retention and export choices | A user can keep screened material locally while sharing a redacted view |
| Print a scan by default and save only on explicit request | Discovery needs no setup and retention stays under local user control |
| Report every gap in a scan with a typed reason | Unreadable or skipped data must never look absent |
| Identify each saved capture independently of its item digest | Equal content can carry distinct coverage, source evidence and exact profile pins |
| Advance a scope reference only after a complete, comparable observation | A partial read or changed population cannot establish absence |

See the [candidate PRD](../docs/PRD-v0.1.md) and [roadmap](ROADMAP.md).

---
*Last updated: 2026-12-30 after Phase 09*
