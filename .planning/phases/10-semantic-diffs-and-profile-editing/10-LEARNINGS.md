---
phase: 10
phase_name: "Semantic diffs and profile editing"
project: "Eidetic"
generated: "2027-01-01"
counts:
  decisions: 2
  lessons: 3
  patterns: 2
  surprises: 2
missing_artifacts: ["10-UAT.md"]
---

# Phase 10 Learnings

## Decisions

### Explicit correspondence

The operator approved an optional versioned mapping file. Opaque keys cannot establish an observed identity. Keep missing links unknown and label supplied or hypothetical intent.

**Source** [D-08 and D-09](10-CONTEXT.md)

### Preview and confirm

Bind the mapping and candidate from the same checked read. Recheck before installing a fresh file so later changes require another preview. The check does not lock external inputs.

**Source** [Save evidence](10-07-SUMMARY.md)

## Lessons

### Separate explanation from adoption

A unique version can explain drift even when the profile grammar cannot express it. Only advertise selection when the editor can consume the same evidence, including dependencies in other revisions.

**Source** [Review fixes](10-REVIEW-FIX.md), [issue #37](https://github.com/denniyahh/eidetic/issues/37)

### Compare stable identities

A profile change keeps the same target. Check coverage against the specific population. A successful singleton probe cannot establish absence for arbitrary names.

**Source** [Issue #36](https://github.com/denniyahh/eidetic/issues/36) and [review](10-REVIEW.md)

### Recheck dispatch sites between waves

The executor needed revised plans for the edit request constructor in src/profiles/mod.rs and the mapping reader in src/profiles/evidence.rs. Reconcile plan paths with the preceding implementation before dispatch.

**Source** [Edit plan](10-06-PLAN.md) and [confirmation plan](10-07-PLAN.md)

## Patterns

### Independent CI witnesses

Keep generated groups identifiable by prefix. Check every finite failure combination deterministically. Apply this when one matching ordinary test could hide an empty property group.

**Source** [Validation](10-VALIDATION.md), commits c0418fe and 9c2f6fd

### Shared bounded traversal

Charge source, destination, dependencies and descendants to one budget for a preview. A separate limit per traversal allows a larger total than the command promises.

**Source** [Review fixes](10-REVIEW-FIX.md), commit 6238db1

## Surprises

### Runner behavior

The optimized parallel Cargo run reported history.busy in three history properties. The same code passed nextest and serial Cargo. The cause remains unknown. Test-profile optimization and a parallel focused job kept hosted checks within ten minutes.

**Source** [Issue #38](https://github.com/denniyahh/eidetic/issues/38) and [issue #35](https://github.com/denniyahh/eidetic/issues/35)

### Evidence paths

The phase completion scanner reported three missing relative paths. Verified the actual local files at `.gsd/tdd-evidence/10-04/mutation-guard/mutants.out/outcomes.json`, `.gsd/tdd-evidence/10-05/mutation/mutants.out/outcomes.json` and `src/profiles/mod.rs`. The first two are local evidence only.

**Source** [Filtering](10-04-SUMMARY.md), [previews](10-05-SUMMARY.md) and [save](10-07-SUMMARY.md)
