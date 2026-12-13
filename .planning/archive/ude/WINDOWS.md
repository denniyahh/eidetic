---
schema_version: 1
open_count: 6
waived_count: 0
fixed_count: 0
total_count: 6
last_updated: 2026-12-12T02:36:30.392Z
---

# Broken Windows Ledger

> Cross-phase defect register. With `workflow.windows_enforce` enabled, `/gsd-ship` blocks while `open_count > 0`.
> Waive with `gsd-tools windows waive <id> "<reason>"` (reason required).
> Mark fixed with `gsd-tools windows fixed <id>`.

| id | phase | kind | file | line | description | status | reason | recorded_at | resolved_at |
|----|-------|------|------|------|-------------|--------|--------|-------------|-------------|
| 1 | 01 | unrun-verify | src/process.rs |  | 01-01 Task 2 human-check not run: Windows JobObject branch of run_bounded never compiled or executed (no Windows target/host); needs cargo check --target x86_64-pc-windows-msvc and a timeout run on Windows | open |  | 2026-10-18T17:33:35.943Z |  |
| 2 | 01 | unrun-verify | src/sync/mod.rs |  | 01-03: RemoteLockGuard std File::try_lock path (and the removed non-Unix no-op branch) never compiled or run on Windows; lock tests are cfg(target_os = linux) or ran only on Linux | open |  | 2026-10-18T19:12:45.428Z |  |
| 3 | 01 | unrun-verify | src/sync/state.rs |  | Windows: staged state.json write (NamedTempFile persist over an existing file, no mode handling) never compiled or run; test_state_save_mode and test_state_save_refuses_symlinked_ude_dir are Unix-only | open |  | 2026-10-18T19:23:59.347Z |  |
| 4 | 03 | unrun-verify | tests/e2e_lifecycle.rs |  | Plan 03-08 used inert mismatch, deletion and override decision controls in place of request-time mutation tests. Concurrent CLI publication, diagnostics and partial-success behavior remain unverified. | open |  | 2026-12-10T22:46:09.141Z |  |
| 5 | 04 | stub | src/main.rs |  | _effective_config bound in Init arm, consumed by 04-02/04-10 | open |  | 2026-12-12T02:36:30.147Z |  |
| 6 | 04 | stub | src/manifest/mod.rs |  | ProjectKind::as_str has no caller until 04-02 | open |  | 2026-12-12T02:36:30.392Z |  |

````json
[
  {
    "id": 1,
    "kind": "unrun-verify",
    "phase": "01",
    "file": "src/process.rs",
    "line": null,
    "description": "01-01 Task 2 human-check not run: Windows JobObject branch of run_bounded never compiled or executed (no Windows target/host); needs cargo check --target x86_64-pc-windows-msvc and a timeout run on Windows",
    "status": "open",
    "reason": "",
    "recorded_at": "2026-10-18T17:33:35.943Z",
    "resolved_at": null,
    "milestone": null
  },
  {
    "id": 2,
    "kind": "unrun-verify",
    "phase": "01",
    "file": "src/sync/mod.rs",
    "line": null,
    "description": "01-03: RemoteLockGuard std File::try_lock path (and the removed non-Unix no-op branch) never compiled or run on Windows; lock tests are cfg(target_os = linux) or ran only on Linux",
    "status": "open",
    "reason": "",
    "recorded_at": "2026-10-18T19:12:45.428Z",
    "resolved_at": null,
    "milestone": null
  },
  {
    "id": 3,
    "kind": "unrun-verify",
    "phase": "01",
    "file": "src/sync/state.rs",
    "line": null,
    "description": "Windows: staged state.json write (NamedTempFile persist over an existing file, no mode handling) never compiled or run; test_state_save_mode and test_state_save_refuses_symlinked_ude_dir are Unix-only",
    "status": "open",
    "reason": "",
    "recorded_at": "2026-10-18T19:23:59.347Z",
    "resolved_at": null,
    "milestone": null
  },
  {
    "id": 4,
    "kind": "unrun-verify",
    "phase": "03",
    "file": "tests/e2e_lifecycle.rs",
    "line": null,
    "description": "Plan 03-08 used inert mismatch, deletion and override decision controls in place of request-time mutation tests. Concurrent CLI publication, diagnostics and partial-success behavior remain unverified.",
    "status": "open",
    "reason": "",
    "recorded_at": "2026-12-10T22:46:09.141Z",
    "resolved_at": null,
    "milestone": null
  },
  {
    "id": 5,
    "kind": "stub",
    "phase": "04",
    "file": "src/main.rs",
    "line": null,
    "description": "_effective_config bound in Init arm, consumed by 04-02/04-10",
    "status": "open",
    "reason": "",
    "recorded_at": "2026-12-12T02:36:30.147Z",
    "resolved_at": null,
    "milestone": null
  },
  {
    "id": 6,
    "kind": "stub",
    "phase": "04",
    "file": "src/manifest/mod.rs",
    "line": null,
    "description": "ProjectKind::as_str has no caller until 04-02",
    "status": "open",
    "reason": "",
    "recorded_at": "2026-12-12T02:36:30.392Z",
    "resolved_at": null,
    "milestone": null
  }
]
````
