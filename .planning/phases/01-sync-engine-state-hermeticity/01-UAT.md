---
status: testing
phase: 01-sync-engine-state-hermeticity
source: [01-VERIFICATION.md]
started: 2026-10-20T01:19:56Z
updated: 2026-12-11T20:18:49Z
---

## Current Test

number: 4
name: Whole-command remote cache contention
expected: |
  The second sync command waits to access the shared cache until the first releases its lock.
  The approved prefetch head read may occur before lock acquisition.
awaiting: user response

## Tests

### 1. Windows — bounded runner kills a hung git (JobObject branch)
expected: Compiles; the command returns within ~60 s with the timeout message and no git / git-remote-https process is left running (WINDOWS.md #1, T-01-04 / AR-01-01)
result: skipped
reason: "Deferred follow-up: waive windows for now but make sure to backlog it"
resolution: waived for now by the operator on 2026-10-20 ("waive windows for now but make sure to backlog it"); backlogged as Phase 999.1 in ROADMAP.md
note: compile part settled 2026-10-20 by the orchestrator — `cargo check` and `cargo clippy -D warnings --target x86_64-pc-windows-msvc --all-targets` pass at b75c186, cross-checked on Linux (no link, nothing run). The timeout and process-cleanup parts still need a Windows host.

### 2. Windows — remote cache lock released on process death
expected: Two `ude sync` commands on the same remote and branch; killing the first while it holds the lock lets the second proceed after waiting (std File::try_lock / LockFileEx) (WINDOWS.md #2)
result: skipped
reason: "Deferred follow-up: waive windows for now but make sure to backlog it"
resolution: waived for now by the operator on 2026-10-20 ("waive windows for now but make sure to backlog it"); backlogged as Phase 999.1 in ROADMAP.md

### 3. Windows — state.json replaced over an existing file
expected: `ude sync pull` in an initialized project replaces .ude/state.json (NamedTempFile persist over an existing file) and it reloads as version 2 (WINDOWS.md #3)
result: skipped
reason: "Deferred follow-up: waive windows for now but make sure to backlog it"
resolution: waived for now by the operator on 2026-10-20 ("waive windows for now but make sure to backlog it"); backlogged as Phase 999.1 in ROADMAP.md

### 4. Run two UDE CLI commands against the same disposable local remote and branch. Hold the first after it acquires the cache lock.
expected: The second command waits to access the shared cache until the first releases its lock. The approved prefetch head read may occur before lock acquisition.
result: pending

### 5. In a disposable project, stop pull between staged preparation and its first persist, terminate the process, and compare targets and state.json with the before snapshot.
expected: Managed targets and the existing ledger retain their bytes. Staging files may remain after process termination.
result: pending

### 6. Induce a ledger persist failure after successful sidecar removal in a disposable project with an open conflict, then run pull after restoring access.
expected: Resolve exits 2, the prior conflict record stays open, and the next pull recreates the sidecar.
result: pending

## Summary

total: 6
passed: 0
issues: 0
pending: 3
skipped: 3
blocked: 0

## Gaps

## Deferred Follow-Ups

- test: 1
  idea: "waive windows for now but make sure to backlog it"
  deferred_at: 2026-10-20
- test: 2
  idea: "waive windows for now but make sure to backlog it"
  deferred_at: 2026-10-20
- test: 3
  idea: "waive windows for now but make sure to backlog it"
  deferred_at: 2026-10-20
