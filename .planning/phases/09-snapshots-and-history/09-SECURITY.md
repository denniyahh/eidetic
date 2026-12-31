---
phase: "09"
slug: snapshots-and-history
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-30"
---

# Phase 09 Security Audit

The planned threat register was checked against signed implementation `f6f59da0e8cfa743c011f9f1ada3c0616a23caa3` and its Linux test results. The lockfile and dependency manifest are identical to the integration baseline.

The phase review reproduced additional gaps after the first audit. The corrected implementation was independently re-reviewed at signed head `ac874b22f8eb14f1f2d2004ac6bb019c103f5102`. The targeted regression tests and failing controls substantiate the updated threat dispositions.

## Trust Boundaries

| Boundary | Data crossing | Control |
| --- | --- | --- |
| Collector to projection | Raw names, state and coverage | Screen items before rendering or retention |
| Caller to history | Selectors, baseline names and profile declarations | Bounded typed input and fixed diagnostics |
| Process to local store | Capture bodies and publication metadata | Private checked paths, stable writer lock and atomic catalog publication |
| Local store to report | Committed metadata, retained bodies and comparison evidence | Bounded decode, membership and digest validation, and a restricted public report |

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Verified mitigation | Status |
| --- | --- | --- | --- | --- | --- | --- |
| T-09-01 | I | Saved inventory | high | mitigate | Projection supplies screened records to the writer. The save lifecycle test checks private markers and ordinary scans. | closed |
| T-09-02 | T | Catalog and snapshot files | high | mitigate | The store validates managed paths and modes and installs a catalog generation under its writer lock. Publication tests cover replacement, collision and unsafe paths. | closed |
| T-09-03 | I | Profile declarations | high | mitigate | The profile-pin acceptance and refusal tests cover exact screened references and safe errors. | closed |
| T-09-04 | T | Body decoder | high | mitigate | Stored-body tests cover invalid shapes, membership and canonical digest verification. The rpm-ostree lifecycle test also reopens every supported slot after issue #23. | closed |
| T-09-05 | T | Baseline collision | high | mitigate | A locked catalog update rejects an existing name. The lifecycle control checks the prior mapping and candidate acquisition. | closed |
| T-09-06 | D | Interrupted or competing writes | high | mitigate | Synchronized subprocess tests cover first-save and existing-history interruptions, reader visibility and writer exclusion. The release smoke check exercised test-only environment variables. | closed |
| T-09-07 | T | Scope evidence and absence | high | mitigate | Last-complete references require complete, comparable evidence. Root and ancestor relocation controls preserve the prior reference, including nested roots outside HOME and legacy proofs without a namespace witness. | closed |
| T-09-08 | I | Project population | high | mitigate | Private scope evidence uses numeric identity and bounded topology. History tests verify that comparison reports omit private evidence and markers. | closed |
| T-09-09 | T | Provider relocation | high | mitigate | Provider scope controls cover ambiguous PATH and replacement. Issue #25 adds tests for same-directory reselection and an in-place executable change during one attempt. | closed |
| T-09-10 | D | Receipt churn | high | mitigate | Receipt tests enforce shared byte, deadline and attempt limits. The retained-history fixture also checks an independently healthy collector. | closed |
| T-09-11 | I | Receipt replacement | high | mitigate | The reader checks descriptor and pathname witnesses. Fixed instability and marker controls cover the public report. | closed |
| T-09-12 | T | Coverage-aware comparison | high | mitigate | Generated and lifecycle tests require matched evidence and complete missing-side coverage before claiming removal. Issue #24 adds root and ancestor relocation controls with a stable complete-to-empty witness. | closed |
| T-09-13 | I | Historical reports and selectors | high | mitigate | The CLI invalid-input fixtures cover safe selector and retained-body errors. Comparison output contains typed public values. | closed |
| T-09-14 | T | Required verification | high | mitigate | Both CI contract tests reject missing, empty and failing results independently. | closed |
| T-09-15 | I | Fixtures and examples | medium | mitigate | Generated and lifecycle tests use disposable paths and synthetic markers. The specification uses invented examples. | closed |
| T-09-SC | T | Cargo dependencies | high | mitigate | The locked dependency graph is unchanged. Cargo Machete and offline Cargo deny passed with existing duplicate Syn and yanked Serde warnings. | closed |

## Accepted Risks

No risk acceptance was used to close a threat.

## Scope of Evidence

The interruption tests exercise production publication through disposable processes. They establish the observed process-interruption behavior. Power-loss behavior is derived from the documented filesystem primitives. Hosted and non-Linux runtime checks are pending.

## Security Audit Trail

| Audit date | Threats total | Closed | Open | Run by |
| --- | --- | --- | --- | --- |
| 2026-12-30 | 16 | 16 | 0 | Codex |
| 2026-12-30 | 16 | 13 | 3 | GSD phase review |
| 2026-12-30 | 16 | 16 | 0 | GSD final re-review and targeted controls |
