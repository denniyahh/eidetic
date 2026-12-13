---
phase: "05"
slug: taxonomy-and-component-identity
status: secured
asvs_level: 1
threats_open: 0
created: "2026-12-13"
---

# Phase 05 — Data boundaries

Synthetic records flow into an in-memory model and then to the CLI. The implementation audit below applies to commit `d572059` and the synthetic demo boundary.

| ID | Risk | Severity | Required control and evidence |
|---|---|---|---|
| T-05-01 | Local host details leak through a demo or error | Medium | Fixed synthetic data only. Inject an inert marker into invalid input and confirm no echo. Run with isolated roots. |
| T-05-02 | Duplicate observations silently overwrite each other | Medium | Validate before indexing. Permuted duplicates produce the same error and no partial report. |
| T-05-03 | Incomplete relationship data implies capability satisfaction | Medium | Check endpoints after indexing, reject missing nodes and mark provider candidates unverified in both formats. |
| T-05-SC | Dependency tampering | High | All three plans use the existing lockfile and require no installs. Verify unchanged Cargo manifests and lockfile, run locked tests and the pinned dependency check. |

No host probes, writes, provider execution, account access or external input ingestion in this phase. Revisit the model when collectors are introduced.

## Implementation audit

| ID | Status | Evidence |
|---|---|---|
| T-05-01 | Closed | The CLI dispatches to embedded fixtures. `test_taxonomy_cross_platform_is_read_only` checks isolated filesystem inventories and output stability. `invalid_evidence_withholds_the_entire_report_and_marker` and `invalid_relationship_evidence_stays_out_of_both_formats` exercise safe diagnostics and withheld output. |
| T-05-02 | Closed | `index_batch` validates identity and rejects a repeated installation key. `duplicate_keys_fail_in_either_order_and_a_distinct_slot_repairs_the_batch` covers both input orders and restores a valid batch. |
| T-05-03 | Closed | `every_edge_requires_each_installation_in_the_same_batch` and `requires_and_provides_each_need_a_unique_declared_capability` check missing endpoints and declarations. The CLI tests confirm provider candidates remain unverified. `declared_capability_without_edges_reports_missing_provider` catches suppression of a declaration-only batch. |
| T-05-SC | Closed | Cargo.toml, Cargo.lock, and scanner pins match the phase baseline. All 814 nonignored locked Fedora tests passed at `fde15f7`. Pinned `mise run supply-chain` exited 0 at `3f8cae7` on the same dependency inputs, with existing duplicate and yanked-version warnings. |

## Security Audit 2026-12-13

| Metric | Count |
|---|---|
| Threats found | 4 |
| Closed | 4 |
| Open | 0 |
