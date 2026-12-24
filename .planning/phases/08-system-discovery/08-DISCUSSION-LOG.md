# Phase 8: System discovery - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md. This log preserves the alternatives considered.

**Date:** 2026-12-24
**Phase:** 08-system-discovery
**Mode:** `--auto`. The agent selected the recommended option for each question.
**Areas discussed:** Command surface, Collector set, Filesystem reach, Configuration and privacy, Scopes and exclusions, Coverage, Failure isolation, Host safety, Provenance and unclassified items, Record model, Verification

## Command surface

**Question:** How does a user run discovery?

| Option | Selected |
|---|---|
| Add a read-only `ude scan` with text and JSON output | ✓ |
| Extend `ude doctor` |  |
| Introduce an `eidetic` executable |  |

**Choice:** [auto] Add a read-only `ude scan` with text and JSON output (D-01)
**Reason:** Doctor audits a baseline, and the PRD leaves the executable rename undecided.

## Collector set

**Question:** What does the default scan cover?

| Option | Selected |
|---|---|
| One collector per SCAN-01 class | ✓ |
| Package managers only |  |
| Every provider found on the host |  |

**Choice:** [auto] One collector per SCAN-01 class (D-02)
**Reason:** This is the smallest set that meets the requirement.

## Filesystem reach

**Question:** How far do file-based collectors look?

| Option | Selected |
|---|---|
| Fixed allowlist plus explicit project roots | ✓ |
| Walk the home directory |  |

**Choice:** [auto] Fixed allowlist plus explicit project roots (D-03)
**Reason:** It bounds scan time and avoids collecting private paths.

## Configuration and privacy

**Question:** What is recorded from configuration, manifests and units?

| Option | Selected |
|---|---|
| Presence and approved metadata only | ✓ |
| Content digests |  |
| File content |  |

**Choice:** [auto] Presence and approved metadata only (D-04)
**Reason:** It carries forward Phase 07 D-03 and D-04.

## Scopes and exclusions

**Question:** How does a user narrow a scan?

| Option | Selected |
|---|---|
| Repeatable include and exclude flags by collector and scope | ✓ |
| A configuration file |  |

**Choice:** [auto] Repeatable include and exclude flags by collector and scope (D-05)
**Reason:** A first scan must work without setup.

## Coverage

**Question:** How is coverage reported?

| Option | Selected |
|---|---|
| The five PRD states with a safe reason | ✓ |
| Success or failure only |  |

**Choice:** [auto] The five PRD states with a safe reason (D-06)
**Reason:** Missing evidence must not look like removal.

## Failure isolation

**Question:** What happens when a collector fails or hangs?

| Option | Selected |
|---|---|
| Isolate it, keep other results and mark coverage | ✓ |
| Abort the scan |  |

**Choice:** [auto] Isolate it, keep other results and mark coverage (D-07)
**Reason:** Coverage carries the outcome, so automation should read it from JSON.

## Host safety

**Question:** How are host tools invoked?

| Option | Selected |
|---|---|
| Fixed read-only commands without network or elevation | ✓ |
| Inherit normal tool behavior |  |

**Choice:** [auto] Fixed read-only commands without network or elevation (D-08)
**Reason:** Some package-manager and runtime shims can change the host when invoked.

## Provenance and unclassified items

**Question:** How are ambiguous items shown?

| Option | Selected |
|---|---|
| Keep them visible with evidence and an unknown value | ✓ |
| Drop or guess |  |

**Choice:** [auto] Keep them visible with evidence and an unknown value (D-09)
**Reason:** It preserves Phase 05 identity and uncertainty rules.

## Record model

**Question:** How does live data meet the Phase 07 records?

| Option | Selected |
|---|---|
| Extend the records with validated open identifiers | ✓ |
| Create a separate scan model |  |

**Choice:** [auto] Extend the records with validated open identifiers (D-10)
**Reason:** One privacy and comparison boundary should serve live and fixture data.

## Verification

**Question:** How is live discovery tested?

| Option | Selected |
|---|---|
| Recorded synthetic outputs with fake tools, plus one opt-in host check | ✓ |
| Tests that read the host |  |

**Choice:** [auto] Recorded synthetic outputs with fake tools, plus one opt-in host check (D-11)
**Reason:** CI stays deterministic and no private inventory enters the repository.

## Deferred Ideas

See the deferred section of [08-CONTEXT.md](08-CONTEXT.md).
