---
schema_version: 1
open_count: 0
waived_count: 0
fixed_count: 4
total_count: 4
last_updated: 2026-12-25T11:10:39.611Z
---

# Broken Windows Ledger

> Cross-phase defect register. With `workflow.windows_enforce` enabled, `/gsd-ship` blocks while `open_count > 0`.
> Waive with `gsd-tools windows waive <id> "<reason>"` (reason required).
> Mark fixed with `gsd-tools windows fixed <id>`.

| id | phase | kind | file | line | description | status | reason | recorded_at | resolved_at |
|----|-------|------|------|------|-------------|--------|--------|-------------|-------------|
| 1 | 05 | unrun-verify | src/taxonomy/relationships.rs |  | Mutation testing remains unverified because automatic approval review denied the Mac source transfer. | fixed |  | 2026-12-13T14:01:41.567Z | 2026-12-13T15:01:19.149Z |
| 2 | 08 | stub | src/scan/report.rs |  | Coverage reasons are always an empty list. Plan 08-02 adds the typed reasons. | fixed |  | 2026-12-24T19:50:21.893Z | 2026-12-24T20:22:16.475Z |
| 3 | 08 | stub | src/records/live.rs |  | withheld_values and duplicate_identities are always 0. Plan 08-04 fills them. | fixed |  | 2026-12-24T19:50:22.357Z | 2026-12-24T20:49:26.822Z |
| 4 | 08 | unrun-verify | .github/workflows/property-tests.yml |  | The property-tests run on GitHub with nonzero counts for the Phase 8 filters has not happened, because plan 08-10 does not push | fixed |  | 2026-12-25T02:50:25.404Z | 2026-12-25T11:10:39.611Z |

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
  },
  {
    "id": 2,
    "kind": "stub",
    "phase": "08",
    "file": "src/scan/report.rs",
    "line": null,
    "description": "Coverage reasons are always an empty list. Plan 08-02 adds the typed reasons.",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-12-24T19:50:21.893Z",
    "resolved_at": "2026-12-24T20:22:16.475Z",
    "milestone": "v0.1"
  },
  {
    "id": 3,
    "kind": "stub",
    "phase": "08",
    "file": "src/records/live.rs",
    "line": null,
    "description": "withheld_values and duplicate_identities are always 0. Plan 08-04 fills them.",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-12-24T19:50:22.357Z",
    "resolved_at": "2026-12-24T20:49:26.822Z",
    "milestone": "v0.1"
  },
  {
    "id": 4,
    "kind": "unrun-verify",
    "phase": "08",
    "file": ".github/workflows/property-tests.yml",
    "line": null,
    "description": "The property-tests run on GitHub with nonzero counts for the Phase 8 filters has not happened, because plan 08-10 does not push",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-12-25T02:50:25.404Z",
    "resolved_at": "2026-12-25T11:10:39.611Z",
    "milestone": "v0.1"
  }
]
````
