---
schema_version: 1
open_count: 0
waived_count: 0
fixed_count: 1
total_count: 1
last_updated: 2026-12-13T15:01:19.149Z
---

# Broken Windows Ledger

> Cross-phase defect register. With `workflow.windows_enforce` enabled, `/gsd-ship` blocks while `open_count > 0`.
> Waive with `gsd-tools windows waive <id> "<reason>"` (reason required).
> Mark fixed with `gsd-tools windows fixed <id>`.

| id | phase | kind | file | line | description | status | reason | recorded_at | resolved_at |
|----|-------|------|------|------|-------------|--------|--------|-------------|-------------|
| 1 | 05 | unrun-verify | src/taxonomy/relationships.rs |  | Mutation testing remains unverified because automatic approval review denied the Mac source transfer. | fixed |  | 2026-12-13T14:01:41.567Z | 2026-12-13T15:01:19.149Z |

````json
[
  {
    "id": 1,
    "kind": "unrun-verify",
    "phase": "05",
    "file": "src/taxonomy/relationships.rs",
    "line": null,
    "description": "Mutation testing remains unverified because automatic approval review denied the Mac source transfer.",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-12-13T14:01:41.567Z",
    "resolved_at": "2026-12-13T15:01:19.149Z",
    "milestone": "v0.1"
  }
]
````
