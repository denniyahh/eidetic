---
phase: "06"
slug: "profiles-and-targets"
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-21"
---

# Phase 06 — Security

## Trust Boundaries

| Boundary | Data crossing |
| --- | --- |
| Explicit local declaration to catalog | Bounded profile revisions, local operations, targets, and ordered history pins |
| CLI selection to catalog lookup | Exact profile and revision pairs and exact target IDs |
| Borrowed catalog to rendering | Effective intent, candidate provenance, and affected-target paths |

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation and evidence | Status |
| --- | --- | --- | --- | --- | --- | --- |
| T-06-01 | I | Declaration decode | Medium | Mitigate | Typed shapes and ASCII tokens, unknown-field rejection, and stderr redaction controls in `test_profiles_resolve_standalone` | Closed |
| T-06-02 | T/D | Revision graph | Medium | Mitigate | Catalog validation rejects duplicate keys and revisions, broken exact pins, and cycles in `test_profiles_resolve_linked` | Closed |
| T-06-03 | D | File reader | Medium | Mitigate | Path and handle file-kind checks, stable directory and FIFO controls, and the 1 MiB read boundary in `test_profiles_resolve_standalone` | Closed |
| T-06-04 | T | Target history | Medium | Mitigate | Per-target record uniqueness, exact revision validation, and independent ordered histories in `test_profiles_target_history` | Closed |
| T-06-05 | I | Target display | Medium | Mitigate | Bounded metadata, strict decoding, and validation before rendering in `test_profiles_target_history` | Closed |
| T-06-06 | T | Parent proposal and candidate | Medium | Mitigate | Exact pair selection and three-way outcomes in `test_profiles_preview_three_way` | Closed |
| T-06-07 | T | Target history and project tree | High | Mitigate | Preview receives a borrowed catalog. `test_profiles_preview_target_impact` checks reassignment, history and isolated filesystem invariants in both formats. Its comparison detects a planted scratch change. | Closed |
| T-06-08 | D | Preview expansion | Medium | Mitigate | Shared entry and path budget, exact boundary and charge-removal controls in the two preview tests | Closed |
| T-06-SC | T | Package supply chain | High | Mitigate | No package installation task. Cargo manifest and lockfile match the phase baseline. The locked host suite and cargo-deny passed. | Closed |

The file-kind checks cover stable paths and the inspected handle. The token schema constrains shape and size. An accepted token can still contain sensitive data, so declarations require trusted non-secret intent.

## Accepted Risks Log

No accepted risks.

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
| --- | --- | --- | --- | --- |
| 2026-12-21 | 9 | 9 | 0 | GSD execute-phase |

## Sign-Off

- [x] All planned threats have a disposition and implementation evidence.
- [x] No high or critical threat from the planned register is open.
- [x] Verification refers to source commit `bb2c20e`.
