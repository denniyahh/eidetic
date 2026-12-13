---
phase: 02-sanitizer-boundaries-security-hardening
reviewed: 2026-12-10T19:40:37Z
depth: deep
files_reviewed: 3
files_reviewed_list:
  - src/sync/mod.rs
  - docs/ARCHITECTURE.md
  - .github/secret_scanning.yml
findings:
  critical: 0
  warning: 2
  info: 0
  total: 2
  necessity: 0
status: issues_found
---

# Phase 02 incremental code review

## Narrative Findings (AI reviewer)

## Summary

Reviewed the three-file diff from `adb020544115755dfd8b7edcaf3f619db55f6c84` to `4dfe168193fed84629eeccc34a81f370944594df`. GSD reported degraded phase-range scope. A direct Git comparison confirmed the three files. The review traced the publication gate, object listing and diff mapping, test assertions, and hosted secret scanning configuration. The refusal refactor preserves both mappings and the raw-diff parser fallback. Source inspection only. Hosted settings and fault injection were unverified.

## Warnings

### WR-800: The in-flight Git state tests can acknowledge a missed or failed write

**Severity:** WARNING
**File:** `src/sync/mod.rs:10182`, `src/sync/mod.rs:10193`, `src/sync/mod.rs:11855`
**Issue:** The background scripts reach the write and create the acknowledgement even when their wait loop expires without receiving the go signal. The commands are separated by semicolons and the fixture uses a plain shell, so the acknowledgement can also be created after a failed write. The replace rows separately prove the final replace ref is active, but they still use the same timing acknowledgement. The shallow rows check the acknowledgement and publication outcome without verifying the final shallow content, so a missed shallow write could leave them green.
**Fix:** Require a successful signal and write before creating the acknowledgement. Require the receiver side to observe the acknowledgement before continuing. Assert the resulting shallow entry matches the published commit in both shallow rows.

### WR-801: Hosted secret-scanning exclusion cites a digest assertion the checked-in CI does not run

**Severity:** WARNING
**File:** `.github/secret_scanning.yml:3`
**Issue:** The comment says an edit to the excluded file fails the build. The digest assertion runs in a Rust test at `src/sanitizer/gitleaks.rs:558`. The checked-in workflows run branch hygiene, Gitleaks and dependency checks, with no digest assertion. GitHub documents that the exclusion automatically closes affected alerts and also applies to push protection. The independent Gitleaks scan remains active, while the promised integrity assertion is absent from the checked-in CI path. [GitHub secret-scanning path exclusions](https://docs.github.com/en/code-security/how-tos/secure-your-secrets/customize-leak-detection/exclude-folders-and-files)
**Fix:** Run a targeted vendored-rules digest check in the relevant CI job and state what the job actually verifies. Keep the independent Gitleaks history scan.
