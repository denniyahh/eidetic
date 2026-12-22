---
phase: "06"
phase_name: "Profiles and targets"
project: "Eidetic"
generated: "2026-12-22"
counts:
  decisions: 2
  lessons: 2
  patterns: 1
  surprises: 1
missing_artifacts: []
---

# Phase 06 Learnings

## Decisions

### Pin exact revisions

Targets retain independently ordered histories. Parent previews show conflicts and exact downstream paths without changing any assignment, history, or profile.

**Rationale** Reviewers can compare proposed intent while retaining the source of every value or omission.

**Source** [Phase context](06-CONTEXT.md) and [preview evidence](06-03-SUMMARY.md).

### Scope declarations to caller-supplied non-secret intent

DevFlow operator denniyahh accepted caller-supplied non-secret values in decision `18f167b4f4a8aa95`. The CLI checks bounded structure and redacts rejected input.

**Rationale** Credential semantics cannot be determined from the shape of an allowed token.

**Source** [Verification override](06-VERIFICATION.md) and [operator decision record](06-UAT.md).

## Lessons

### Test the serialized record shape at each boundary

Serde derives accepted positional arrays for declarations with named record fields. The independent shape-only controls failed before `a5ca21b` and passed after the map-only guard.

**Context** Typed fields still need container-shape checks. Forward map access to the derived parser to preserve unknown and duplicate-member checks.

**Source** [Review fixes](06-REVIEW-FIX.md).

### Record verification against the source that passed

The review remediation changed the test count from 824 to 826. The verifier independently reran all eight profile CLI tests and checked the recorded full-suite result against the remedied source.

**Context** DevFlow Validate rewrites its own artifact. The verification fingerprint covers implementation and stable evidence.

**Source** [Verification report](06-VERIFICATION.md).

## Patterns

### Use failing controls for safety and resource claims

The two preview-limit tests fail when their respective charges are removed. The before-and-after snapshot detects a planted file change and returns to equality after it is restored.

**When to use** When a read-only operation claims filesystem invariance or a bound shared across report sections.

**Source** [Preview evidence](06-03-SUMMARY.md).

## Surprises

### Local host tests cover loopback setup

The sandbox blocked a loopback fixture. The Linux host rerun exercised it and passed the full suite. Native macOS and hosted CI remain unverified.

**Impact** Use host evidence for the affected integration fixture and preserve the sandbox failure as a separate result.

**Source** [Wave 1 evidence](06-01-SUMMARY.md) and [phase verification](06-VERIFICATION.md).
