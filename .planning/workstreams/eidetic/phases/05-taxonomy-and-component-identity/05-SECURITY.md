---
phase: "05"
slug: taxonomy-and-component-identity
status: draft
asvs_level: 1
threats_open: 0
created: "2026-12-13"
---

# Phase 05 — Data boundaries

Synthetic records flow into an in-memory model and then to the CLI. Review the following planned controls during implementation. Zero blocking threats at planning time conveys no implementation verdict.

| ID | Risk | Severity | Required control and evidence |
|---|---|---|---|
| T-05-01 | Local host details leak through a demo or error | Medium | Fixed synthetic data only. Inject an inert marker into invalid input and confirm no echo. Run with isolated roots. |
| T-05-02 | Duplicate observations silently overwrite each other | Medium | Validate before indexing. Permuted duplicates produce the same error and no partial report. |
| T-05-03 | Incomplete relationship data implies capability satisfaction | Medium | Check endpoints after indexing, reject missing nodes and mark provider candidates unverified in both formats. |
| T-05-SC | Dependency tampering | High | All three plans use the existing lockfile and require no installs. Verify unchanged Cargo manifests and lockfile, run locked tests and the pinned dependency check. |

No host probes, writes, provider execution, account access or external input ingestion in this phase. Revisit the model when collectors are introduced.
