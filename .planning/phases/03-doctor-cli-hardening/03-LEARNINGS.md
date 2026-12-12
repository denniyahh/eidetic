---
phase: "03"
phase_name: "Doctor & CLI Hardening"
project: "Universal Development Environment (UDE)"
generated: "2026-12-11"
counts:
  decisions: 3
  lessons: 3
  patterns: 3
  surprises: 3
missing_artifacts: []
---

# Phase 03 Learnings: Doctor & CLI Hardening

## Decisions

### Give exit codes consistent operational meanings

Use exit 0 for informational outcomes, 1 when an operator needs to act, and 2 when a hard failure prevents the operation. Apply the same contract to doctor text and JSON output and to sync status.

**Rationale:** Scripts and CI need to distinguish actionable drift from an operation that failed.
**Source:** 03-02-PLAN.md, 03-02-SUMMARY.md, 03-07-SUMMARY.md

### Bind TypeSafe approval to the evaluated content

Scan both prepared texts before evaluation, bind approval to the evaluated candidate digest, and represent explicit force separately. Check exact raw hashes at the local replacement boundary and use the established EOL normalization at the Git blob boundary.

**Rationale:** Approval needs a specific candidate and a matching publication path, including when source files change or Git normalizes line endings.
**Source:** 03-06-SUMMARY.md, 03-08-SUMMARY.md, 03-14-SUMMARY.md

### Coordinate local pushes through one canonical template root

Use a stable lock file under the canonical template directory and hold it across the local push lifecycle. The operator accepted this scope for cooperating UDE pushes. Concurrent external writes remain unverified and are tracked in issue #12.

**Rationale:** Pushes that share a template tree can coordinate through the same lock across classification, replacement, and ledger handling.
**Source:** 03-15-SUMMARY.md, 03-UAT.md, 03-VERIFICATION.md

## Lessons

### Preserve Git's output framing and native paths

Read Git's NUL-delimited values and preserve native path bytes on Unix. Resolve effective paths from the correct worktree and compare existing targets by filesystem identity.

**Context:** Embedded newlines, non-UTF-8 paths, symlink aliases, and linked worktrees all affected the include or hooks path verdict.
**Source:** 03-03-SUMMARY.md, 03-09-SUMMARY.md, 03-12-SUMMARY.md

### Keep failure and absence separate

Treat only `NotFound` as an absent managed file. Keep Git read failures visible in doctor and skip the post-push state handler when there are no updates or deletions.

**Context:** The phase found init and push paths where read or persistence failures could appear successful and no-op pushes could touch the ledger.
**Source:** 03-09-PLAN.md, 03-10-SUMMARY.md, 03-11-SUMMARY.md

### Carry limitations through substituted verification

Use inert snapshots and focused staging controls to establish the decision and replacement behavior. Record the remaining runtime scenario in the verification report and preserve the operator's accepted scope in UAT.

**Context:** The substituted tests covered stale inputs and ordinary matching cases. Runtime timing with a writer outside the UDE lock remained outside the evidence. Final verification recorded 46 of 47 must-haves verified.
**Source:** 03-08-SUMMARY.md, 03-14-SUMMARY.md, 03-VERIFICATION.md, 03-UAT.md

## Patterns

### Check the CLI contract with controlled failures

Run exact CLI cases for healthy, actionable, and hard-failure outcomes. Execute the documented shell example against clean, modified, and corrupt fixtures. Where one condition should drive the result, remove that condition and confirm recovery.

**When to use:** Exit codes and printed diagnostics are part of a public contract used by scripts.
**Source:** 03-07-SUMMARY.md, 03-13-SUMMARY.md, 03-15-SUMMARY.md

### Audit both disk and Git index

Observe the hook on disk and in the index independently, retaining both applicable findings. Validate index record shape and use exact-path index stages for the hook verdict.

**When to use:** A hook's runtime executability and its tracked mode or merge state need independent evidence.
**Source:** 03-04-PLAN.md, 03-12-SUMMARY.md, 03-15-SUMMARY.md

### Exercise HTTP classifications without changing the production endpoint

Use a loopback-only test shim for real HTTP status handling. Keep HTTP status available in separate curl metadata and disable default curl configuration for the request.

**When to use:** Transport and HTTP failures affect authorization and need reproducible local coverage.
**Source:** 03-05-SUMMARY.md

## Surprises

### OpenSSH accepted opaque bytes in signer comments

Local OpenSSH and doctor accepted the opaque comment variant alongside the ASCII control. The malformed-structure control still failed.

**Impact:** Validate UTF-8 in principals, options, key type, and Base64 fields while treating comment bytes as opaque.
**Source:** 03-11-SUMMARY.md, 03-VERIFICATION.md

### Git can return a descendant for a hook path

A valid index record beneath the hook path can appear in Git's result. In the fixture, the on-disk hook location was a directory.

**Impact:** Validate descendant records and keep their stages outside the exact hook verdict. The case yields a nonregular disk warning.
**Source:** 03-15-SUMMARY.md

### Scoped mutation testing found seven surviving gaps on its first pass

The first pass missed five audit mutants and two CLI mutants. Added controls caught all seven on rerun. One SSH mutation still timed out in isolation.

**Impact:** The additions covered Git failure output and repository configuration cases the existing suite missed. The timed-out mutant remains a distinct result.
**Source:** 03-07-SUMMARY.md
