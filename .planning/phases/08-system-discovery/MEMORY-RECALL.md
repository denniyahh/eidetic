# Memory Recall (MemPalace)

_Wing: eidetic · Mode: augment · Transport: mcp_

## Prior decisions

- Unknown evidence is distinct from absence, and version stays outside identity. (05-CONTEXT.md, drawer_eidetic_decisions_68273997cbdca137ceb3a31a)
- An unresolved identity downgrades complete coverage to partial. Arbitrary collector content stays outside the safe envelope and only typed diagnostics are allowed. (07-01-PLAN.md, drawer_eidetic_planning_c86962f4b0f056da25e97e2d)
- Phase 8 owns live discovery and collector selection. Phase 9 owns durable history. (07-CONTEXT.md, drawer_eidetic_decisions_fa848db1cf579cae0b6f800a)

## Patterns

- Pair generated property cases with deterministic failing controls for each prerequisite. (07-LEARNINGS.md, drawer_eidetic_milestones_9f237245884f2c3e07520779)
- Pin a multi-record known answer when ordering is part of a versioned contract. (07-LEARNINGS.md, drawer_eidetic_milestones_bbfda2f3b4b8d49c695bbcc1)

## Surprises / gotchas

- A batch with no input must report uncollected coverage and must not disappear. (261213-ifp-SUMMARY.md, drawer_eidetic_milestones_fdb6b651f45ac17dc039727e)
- A scope observed without a coverage declaration also disappeared from reports. Keep it visible as unavailable. (07-REVIEW-FIX.md, drawer_eidetic_problems_4b6f0b2c52d8e21c9863aa85)
- A shared Cargo target can keep a removed checkout path. Isolate targets across temporary worktrees. (07-LEARNINGS.md, drawer_eidetic_milestones_9f237245884f2c3e07520779)
