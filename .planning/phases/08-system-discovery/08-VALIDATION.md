---
phase: "08"
slug: "system-discovery"
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2026-12-24"
---

# Phase 08 — Validation Strategy

Per-phase validation contract. The full requirement map and test design notes are in [08-RESEARCH.md](08-RESEARCH.md), under Validation Architecture.

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust tests with cargo-nextest and proptest |
| **Config file** | `.config/nextest.toml` |
| **Quick run command** | `cargo nextest run --locked --bin ude --no-tests=fail -E 'test(scan::)'` |
| **Full suite command** | `cargo nextest run --locked` |
| **Estimated runtime** | Not yet measured. A cold build takes several minutes. |

## Sampling Rate

- **After every task commit:** run the quick command for the changed module.
- **After every plan wave:** run the full suite.
- **Before `/gsd-verify-work`:** the full suite must be green.

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| Filled once plans pass verification | — | — | SCAN-01, SCAN-02 | — | — | — | — | — | ⬜ pending |

## Wave 0 Requirements

- [ ] `tests/phase08_properties.rs` for ordering, coverage and privacy
- [ ] `src/scan/` test modules and a fake-host helper
- [ ] A CI step for `scan::` with a nonzero-pass guard

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Useful inventory on the Fedora host | SCAN-01, SCAN-02 | CI has no Fedora tools and private inventory must not be committed | Run a release build twice. Record time, coverage statuses, exit code and whether digests match. Do not save the output. |

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Wave 0 covers all missing references
- [ ] No watch-mode flags
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
