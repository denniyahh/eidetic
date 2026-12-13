---
status: complete
phase: 01-sync-engine-state-hermeticity
source: [01-VERIFICATION.md]
started: 2026-10-20T01:19:56Z
updated: 2026-12-11T23:33:39.415Z
---

## Current Test

[testing complete]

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
result: pass
source: orchestrator-run
note: run 2026-12-11 by Claude (operator asked "run the test for me") at a970b1f, debug build, disposable HOME/XDG dirs and a local bare remote under the session scratchpad. A git wrapper on PATH held process A's `git fetch` inside ensure_remote_repo; /proc/locks showed A's pid holding the flock on the remote-*.lock. Process B (second `ude sync status`, same remote and branch) started 0.07 s later and over 4.2 s ran no git command, had no children and opened no cache-checkout fd. After release, A finished (last git call 38.976) and B's first git call came at 39.030, so B entered the cache only after A's command ended. Both exited 1 (status: 1 file needs attention, expected). Covered `sync status` on both sides; pull/push were not separately exercised. No failing control (a lock-free build) was run.

### 5. In a disposable project, stop pull between staged preparation and its first persist, terminate the process, and compare targets and state.json with the before snapshot.
expected: Managed targets and the existing ledger retain their bytes. Staging files may remain after process termination.
result: pass
source: orchestrator-run
note: run 2026-12-11 by Claude (operator asked "run both tests") at a970b1f, debug build under gdb, disposable HOME/XDG dirs and local bare remote in the session scratchpad. After an initial pull, upstream changed .gitignore and scripts/hooks/pre-commit; pull stopped at a breakpoint on StagedTransaction::commit entry with three staged temps present (two targets plus .ude state) and was SIGKILLed. sha256 of both targets and .ude/state.json matched the before snapshot; status still reported both files as ready to pull. The three .tmp* staging files remained (allowed). Failing control: the same kill at StagedState::commit (after the file renames, before the state commit) changed both target hashes, so the harness detects a replaced target.

### 6. Induce a ledger persist failure after successful sidecar removal in a disposable project with an open conflict, then run pull after restoring access.
expected: Resolve exits 2, the prior conflict record stays open, and the next pull recreates the sidecar.
result: pass
source: orchestrator-run
note: run 2026-12-11 by Claude (operator asked "run both tests") at a970b1f, debug build under gdb in a disposable project. A divergent local/upstream .gitignore made pull exit 1 and write .gitignore.conflict. `ude sync resolve .gitignore` stopped at StagedState::commit; the sidecar was already gone; .ude was made read-only and the process continued. Resolve printed "Removed .gitignore.conflict but failed to save state: ... Permission denied ...; .gitignore is still unresolved" and exited 2. state.json still held the .gitignore conflict record unchanged. After restoring write access, pull exited 1, recreated .gitignore.conflict and kept the local .gitignore bytes. Observation, not part of the expectation: the failed persist left one orphan .ude/.tmp* file, which the recovery pull did not remove.

## Summary

total: 6
passed: 3
issues: 0
pending: 0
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
