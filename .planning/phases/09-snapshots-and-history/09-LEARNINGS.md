---
phase: 09
phase_name: "Snapshots and history"
project: "Eidetic"
generated: "2026-12-30"
counts:
  decisions: 3
  lessons: 3
  patterns: 2
  surprises: 2
missing_artifacts:
  - "09-UAT.md"
---

# Phase 09 Learnings

## Decisions

### Explicit local retention

Keep ordinary scans read-only. An explicit save publishes a screened, immutable capture with its own ID and optional exact profile pin.

**Rationale:** Equal item digests can represent different observations, coverage, or assignment revisions.

**Source:** [Phase context](09-CONTEXT.md) and [Plan 09-02 summary](09-02-SUMMARY.md).

### Preserve complete evidence by scope

Advance references only for complete observations with comparable scope evidence. Report gaps when that relationship cannot be established.

**Rationale:** A failed or partial observation cannot establish absence.

**Source:** [Plan 09-04 summary](09-04-SUMMARY.md) and [Plan 09-07 summary](09-07-SUMMARY.md).

### Scope filesystem witnesses to their purpose

Use bounded private numeric namespace witnesses for home-relative and inherited project labels. Check a selected executable within one attempt and use parent identity across stable scans.

**Rationale:** Directory and executable identities answer different questions about relocation, transient replacement, and stable upgrades.

**Source:** [Review fix report](09-REVIEW-FIX.md), issues [#24](https://github.com/denniyahh/eidetic/issues/24) and [#25](https://github.com/denniyahh/eidetic/issues/25).

## Lessons

### A writer and reader need producer-wide round trips

The checked decoder rejected legitimate rpm-ostree slots accepted by the writer. A real save and reopen test across collector variants caught the mismatch.

**Context:** For a versioned DTO that constrains a field by provider, retain positive specimens from every producer branch alongside invalid-input controls.

**Source:** [Initial review](09-REVIEW.pass-1.md), issue [#23](https://github.com/denniyahh/eidetic/issues/23).

### Stable identity cannot prove a textual label by itself

A rename can preserve a directory inode while changing a home-relative or inherited label. The focused regression must cover roots that extend another selected root beyond its traversal limit.

**Context:** A missing label only supports removal once the population and label namespace are comparable.

**Source:** [Second review](09-REVIEW.pass-2.md) and [final verification](09-VERIFICATION.md).

### Stage fallible catalog work before body installation

An ordinary catalog size rejection used to leave an inaccessible body on every retry. Validating and syncing the staged catalog first avoids this failure mode while preserving the atomic replacement point.

**Context:** Interrupted publication can still leave an inaccessible body. The safe reader and checked retry behavior apply to that distinct case.

**Source:** [Review fix report](09-REVIEW-FIX.md), issue [#26](https://github.com/denniyahh/eidetic/issues/26).

## Patterns

### Force publication boundaries

Use a disposable subprocess and bounded barriers to interrupt a writer at a named storage boundary. Reopen independently and require a corresponding failing control with one guard removed.

**When to use:** Verifying lock exclusion, retry safety, atomic visibility, and bounded first-publication races.

**Source:** [Plan 09-03 summary](09-03-SUMMARY.md).

### Test CI with positive and failing runner output

Execute the actual workflow step with a fake runner. Check zero tests, a missing target, and a failed process that prints a successful-looking summary.

**When to use:** Verifying a CI gate that depends on both process exit status and positive test discovery.

**Source:** [Plan 09-08 summary](09-08-SUMMARY.md).

## Surprises

### Sanitizer startup dominates some CLI properties

The initial generated CLI pin test exceeded eight minutes. A cheaper real-CLI model and a richer in-process property kept the original case counts.

**Impact:** The phase ran both generated suites at 1,024 cases and retained the normal CLI acceptance tests.

**Source:** [Plan 09-02 summary](09-02-SUMMARY.md) and [Plan 09-08 summary](09-08-SUMMARY.md).

### A later stage can stale valid verification evidence

DevFlow Validate rewrites the validation planning artifact after Code verification.

**Impact:** The fingerprint covers the implementation and stable evidence, and the final workflow verified the report remained fresh after the planning transition.

**Source:** [Phase verification](09-VERIFICATION.md).
