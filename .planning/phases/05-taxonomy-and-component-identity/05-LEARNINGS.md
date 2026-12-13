---
phase: "05"
phase_name: "Taxonomy and component identity"
project: "Eidetic"
generated: "2026-12-13"
counts:
  decisions: 1
  lessons: 2
  patterns: 1
  surprises: 1
missing_artifacts:
  - "05-UAT.md"
---

# Phase 05 Learnings

## Decisions

### Keep component identity independent of observations

An installation key uses the logical component, target, scope, provider and slot. An upgrade changes observed version evidence while preserving both keys.

**Source** [Phase context](05-CONTEXT.md) and [identity summary](05-02-SUMMARY.md).

## Lessons

### Share version evidence between comparison and reporting

A comparison by version and the corresponding observation should use the same normalized evidence. Regression tests now check agreement through the CLI and verify that missing states survive.

**Source** [Review fixes](05-REVIEW-FIX.md).

### Preserve test provenance across host reruns

Loopback-dependent legacy tests failed to bind inside the sandbox. The same check passed on the Linux host. Record the tested source SHA, parent exit status and JUnit inventory before drawing a suite-wide conclusion.

**Source** [Wave 1 summary](05-01-SUMMARY.md) and [phase verification](05-VERIFICATION.md).

## Patterns

### Validate an entire batch before rendering it

Index complete keys within each batch and validate both ends of every relationship before emitting output. Remove and restore one endpoint at a time in tests to verify the diagnostic and recovery.

**Source** [Relationship summary](05-03-SUMMARY.md).

## Surprises

### Valid observed strings can look like missing states

Bare observed values that matched a missing-state label collapsed in text while remaining distinct in JSON. Quoted observed labels retain the distinction.

**Source** [Review fixes](05-REVIEW-FIX.md).
