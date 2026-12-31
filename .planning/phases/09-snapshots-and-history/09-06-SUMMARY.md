---
phase: 09-snapshots-and-history
plan: "06"
subsystem: scan-history
tags: [rust, homebrew, receipts, coverage]
requires:
  - phase: 09-snapshots-and-history
    provides: Provider work limits and complete-only scope references from plans 09-04 and 09-05
provides:
  - Witnessed receipt reads with one retry under the original deadline and aggregate byte allowance
  - Partial Homebrew coverage and preserved last-complete evidence after unresolved receipt changes
affects: [09-07, 09-08]
actuals:
  tokens: 47562
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 729fa49d5ed6fb60ba269caacd41ab3392f29970
plan_head_after: 84b96752c564336980f4d9ca4861f0821c496527
key-files:
  created:
    - src/scan/history/tests/receipt_stability_cases.rs
    - src/scan/history/tests/unstable_observation_cases.rs
  modified:
    - src/scan/host.rs
    - src/scan/tools.rs
    - src/scan/history/tests.rs
    - docs/SPECIFICATION.md
key-decisions:
  - "[auto] Track attempts and actual bytes by receipt pathname on ProviderWork so both the receipt retry and a provider retry draw from one original allowance."
  - "[auto] Bound the read by its witnessed length. The descriptor and pathname rechecks detect growth or replacement without an extra read at the byte boundary."
requirements-completed: [HIST-02]
coverage:
  - id: receipt-bounds
    description: "Stable receipts read once. Replacement or mutation can retry within the original limits. Unstable, expired, oversized, and nonregular input yields no bytes."
    requirement: HIST-02
    verification:
      - kind: unit
        ref: "src/scan/history/tests/receipt_stability_cases.rs#receipt_stability_reopens_a_replaced_receipt"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests/receipt_stability_cases.rs#same_length_edit_gets_at_most_one_retry"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests/receipt_stability_cases.rs#elapsed_deadline_prevents_retry"
        status: pass
      - kind: unit
        ref: "src/scan/history/tests/receipt_stability_cases.rs#retry_respects_aggregate_bytes"
        status: pass
    human_judgment: false
  - id: receipt-coverage-history
    description: "A stable retried receipt contributes screened values. An unresolved change appears in text, JSON and saved coverage, leaves the Homebrew last-complete pointer intact, and allows the directories scope to advance."
    requirement: HIST-02
    verification:
      - kind: integration
        ref: "src/scan/history/tests/unstable_observation_cases.rs#unresolved_receipt_preserves_the_prior_complete_snapshot"
        status: pass
      - kind: integration
        ref: "src/scan/history/tests/unstable_observation_cases.rs#stable_second_attempt_supplies_the_screened_receipt_values"
        status: pass
      - kind: integration
        ref: "src/scan/history/tests/unstable_observation_cases.rs#provider_retry_does_not_grant_a_third_receipt_attempt"
        status: pass
    human_judgment: false
duration: 92min
completed: 2026-12-30
status: complete
---

# Phase 09 Plan 06 Summary

Eidetic checks the receipt it opened against its pathname before and after reading. It retries a detected change within the collector deadline and one per-receipt allowance. An unresolved change makes Homebrew partial while the prior complete observation remains available.

## Task commits

| Task | RED | GREEN |
| --- | --- | --- |
| Bounded receipt reads | `ecb235d` | `a4df55f` |
| Collector and retained coverage | `1018b19` | `84b9675` |

All four commits have verified local SSH signatures. Duration includes host queue waits. Actuals approximate the plan estimate scale using changed source, relevant code reads, and captured verification output.

## Verification

- Nextest run `67f406c1-ba61-4b4c-8fda-6fc0b459aca2` returned the old bytes after replacing the receipt pathname. GSD confirmed the targeted assertion with `RED_EVIDENCE_OK`.
- Nextest run `56a7984c-e60c-4934-bfb6-bf8426423a7e` reported Homebrew complete after a deterministic receipt edit. GSD confirmed the targeted assertion with `RED_EVIDENCE_OK`.
- Five isolated failing controls removed the post-read witness, refreshed the byte allowance, bypassed the deadline, reset the receipt ledger during a provider retry, and replaced the typed instability reason. Each control failed its selected assertion. The restored sources passed the exact selectors.

| Filter in `cargo nextest run --locked --bin eidetic --no-tests=fail -E <filter>` | Passed |
| --- | ---: |
| `test(history::tests::receipt_stability_)` | 6 |
| `test(history::tests::unstable_observation_)` | 3 |
| `test(scan::tools::tests::homebrew_)` | 19 |
| `test(scan::tests::docs::)` | 1 |

- The combined tools and history binary regression selectors passed 74 cases. The Phase 08 property target passed seven cases, and the history and ordinary scan CLI selectors passed 17 cases.
- Formatting, Linux workspace Clippy with warnings denied, Machete, and the offline dependency audit passed. The audit reported duplicate Syn and yanked Serde versions already present in the lockfile.
- Offline all-target compile checks passed for `x86_64-apple-darwin` and `x86_64-pc-windows-msvc`, with warnings in process and sync code outside this plan. Runtime checks cover Linux. Hosted and other runtime results remain unverified.

## Decisions and evidence limits

- Linux and macOS receipt witnesses use the Unix device and inode plus length and modification and change times. Other ordinary scan builds use size and the portable timestamps Rust provides. The stronger Windows file-index methods require nightly Rust. Saved snapshot history is Linux-only. [Unix file metadata](https://doc.rust-lang.org/std/os/unix/fs/trait.MetadataExt.html), [Windows file metadata](https://doc.rust-lang.org/std/os/windows/fs/trait.MetadataExt.html)
- Receipt metadata checks detect witnessed changes. The existing scan worker bounds how long the report waits for a blocked filesystem operation.
- The first grouped collector check stopped after its two failing controls because its scratch selector list inserted an invalid token. The corrected selector invocation passed on the restored sources.

## Advisory self-check

- The specification records 1 MiB per read, 2 MiB total, and at most two attempts under the original collector deadline. The coverage documentation test passed.
- The real collector fixture verified that text, JSON and retained bytes omit its marker and fixture path. Staged Gitleaks scans reported zero leaks.
- The repository's required scan binary CI selector includes the generated budget invariant. This evidence is local and uses disposable fixtures.

## Self-Check: PASSED

Both created test modules exist, all recorded commits are reachable, and the coverage block reflects observed passing tests.
