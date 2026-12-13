# Eidetic

## What This Is

Eidetic gives developers a local, reviewable record of their environments. It discovers system state, preserves comparable observations, explains changes, and previews how selected configuration and capabilities would carry to another machine.

## Core Value

Developers can understand what changed and decide what to reproduce before modifying a target.

## Requirements

### Validated

- The existing UDE CLI and state format provide the compatibility baseline. Prior verification belongs to the [UDE archive](archive/ude/ROADMAP.md).
- Phase 05 verified a read-only taxonomy demo with stable component and installation keys, validated relationships, and explicit evidence gaps using synthetic Fedora and macOS fixtures. [Phase verification](phases/05-taxonomy-and-component-identity/05-VERIFICATION.md)

### Active

- Discover, compare and record local environments with explicit coverage and platform limits.
- Edit versioned profiles and preview selective cloning. See the [active milestone requirements](REQUIREMENTS.md).

### Out of Scope

- Applying a cloning plan or provisioning a target in v0.1. These start in the [Reproduction milestone](MILESTONE-STRATEGY.md).

## Constraints

- Retain local control and avoid collecting secret values.
- Preserve existing UDE commands and state formats.
- Start Phase 05 with synthetic observations. Live discovery begins in Phase 08.

## Key Decisions

| Decision | Rationale |
|---|---|
| Plan against the full candidate PRD with research scoped to each phase | Preserve the agreed product direction while validating each phase against current evidence |
| End v0.1 at cloning previews | Users review what would change before later milestones apply changes |
| Use the root planning directory for Eidetic | DevFlow resolves phase files and plans relative to the repository planning root |

See the [candidate PRD](../docs/PRD-v0.1.md) and [roadmap](ROADMAP.md).

Last updated 2026-12-13 after Phase 05 verification.
