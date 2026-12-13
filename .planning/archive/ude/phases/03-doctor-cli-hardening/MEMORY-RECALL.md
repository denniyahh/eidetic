# Memory Recall (MemPalace)

_Wing: universal-dev-env · Mode: augment · Transport: mcp_

Control: a nonsense query scored best distance 0.797; hits below are 0.32–0.58 (lower = closer). Most top hits are this phase's own 03-CONTEXT.md, already filed; only items that add to it are listed.

## Prior decisions
- Exit 1 for drift/refusal, exit 2 for hard failure; push skips-and-reports then exits 1 (P01 D-10) — kg fact, valid_from 2026-10-16
- Bounded subprocesses via process-wrap; kill the whole process group on timeout (P01 D-03); non-sync git spawns in main.rs init and audit doctor were moved onto run_bounded in P01 — kg fact 2026-10-16; drawer_universal-dev-env_planning_cee3b7d398f58a054ca656ad
- P02 D-02 amended: ssh entropy exemption covers only the key body after a key type (incl. key:: prefix) — kg fact, valid_from 2026-10-23
- Post-commit publication gate violations exit 2 through PushRemoteError::Failed with rollback — drawer_universal-dev-env_planning_03b93943e80fbcf5cfd768d4

## Patterns
- Byte-level scan_bytes is the single outbound secret scanner; no lossy UTF-8 decode on any outbound path (P02 prohibition) — reuse it for the SEC-05 two-sided pre-transmission scan rather than a new scanner — drawer_universal-dev-env_planning_5c1ba5684b3c487974eba1f7, _adb4c107b6556aeb67ec0034
- Every guard test keeps a negative control and asserts on the intended failure text — drawer_universal-dev-env_decisions_75e77d5271abb59ce9bde89e

## Surprises / gotchas
- In git's index, the last entry for a path wins (`git show :<path>`); hooks fire on `git status`/`git add`/`git write-tree` — relevant when reading index modes for CLI-02 — drawer_universal-dev-env_planning_493b6f91e75a06a67b43c1de
