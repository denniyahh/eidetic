---
phase: 03-doctor-cli-hardening
plan: "01"
subsystem: doctor
tags: [rust, openssh, git, base64, tdd]
requires:
  - phase: 02
    provides: "Bounded child processes and isolated Git test fixtures"
provides:
  - "Strict allowed signers parsing and configured path selection"
  - "Reusable isolated DoctorHome fixture for later doctor plans"
affects: [03-02, 03-03, 03-07]
tech-stack:
  added: [base64ct]
  patterns: ["Pure signer parsing with fixed diagnostic kinds", "One fixture shared by Rust tests and OpenSSH verification"]
key-files:
  created: [src/audit/ssh.rs, tests/fixtures/allowed_signers_rows.txt]
  modified: [src/audit/mod.rs, tests/e2e_lifecycle.rs, Cargo.toml, Cargo.lock]
key-decisions:
  - "Preserve the named Allowed SSH Signers file check and expose the selected path and source in a separate path report."
  - "Upgrade serde_json to 1.0.157 in a separate lockfile-only commit for issue #6, as authorized by the operator."
requirements-completed: [CLI-01]
coverage:
  - id: D1
    description: "Doctor validates the effective allowed signers file and reports malformed lines without key body text"
    requirement: CLI-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_reports_truncated_ed25519_signer_as_critical"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_configured_signer_path"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_empty_allowed_signers_exits_code_2"
        status: pass
    human_judgment: false
  - id: D2
    description: "Signer line grammar agrees with OpenSSH and all seven planned types receive structural validation"
    requirement: CLI-01
    verification:
      - kind: unit
        ref: "src/audit/ssh.rs#test_signer_rows_fixture_matches_parser"
        status: pass
      - kind: unit
        ref: "src/audit/ssh.rs#test_parse_signer_line_other_key_types"
        status: pass
      - kind: integration
        ref: "OpenSSH_10.6p2 match-principals probe over tests/fixtures/allowed_signers_rows.txt and generated-key doctor probe"
        status: pass
    human_judgment: false
  - id: D3
    description: "The parser accepts synthetic Ed25519 keys and handles arbitrary strings and wire bytes without panicking in the property tests"
    requirement: CLI-01
    verification:
      - kind: unit
        ref: "src/audit/ssh.rs#prop_parse_signer_line_never_panics"
        status: pass
      - kind: unit
        ref: "src/audit/ssh.rs#prop_runtime_ed25519_lines_parse"
        status: pass
    human_judgment: false
  - id: D4
    description: "The targeted serde_json upgrade clears the three issue #6 advisory errors"
    verification:
      - kind: other
        ref: "cargo deny --format json check"
        status: pass
    human_judgment: false
actuals:
  tokens: 9935
  tasks: 2
  commits: 5
commits: 5
plan_head_before: 62737bc0e957024d4f0733c593dc563e45304932
plan_head_after: f69563f5d43c62b5cc88937b129e7fb9cf3bf47a
duration: "20 min"
completed: 2026-12-10
status: complete
---

# Phase 03 Plan 01: SSH Signer Validation Summary

Doctor now checks the allowed signers file selected by global Git config, validates the supported OpenSSH line and wire formats, and reports malformed entries with the path, line number and error kind.

## Performance

- Duration 20 minutes
- Started 2026-12-10T20:42:04Z
- Completed 2026-12-10T21:02:11.105Z
- 2 tasks
- 6 files changed before this summary

## Accomplishments

- Replaced the signer substring check with strict padded Base64 decoding, bounds-checked wire fields and fixed error messages. Every malformed entry makes the check Critical in JSON and text. The empty-file message remains available for a file containing only comments or blank lines.
- Resolved Git path values and includes through the bounded command runner. The doctor identifies the source and path in both formats. Only an unset Git setting selects the XDG baseline.
- Added an isolated DoctorHome with its own Git config and tool PATH, plus a 53-row fixture shared by Rust and OpenSSH checks.

## Task Commits

| Task | RED | GREEN |
| --- | --- | --- |
| 1. Validate Ed25519 and the effective Git-configured path | `c33e04d` | `6216830` |
| 2. Cover OpenSSH grammar and supported key layouts | `b459ee7` | `f69563f` |

The operator-authorized `serde_json` update was committed separately as `6c56e47` and addresses the three advisory errors. [Issue #6](https://github.com/denniyahhco/universal-dev-env/issues/6)

## TDD Gate Compliance

All nine captured nextest JUnit failures returned `RED_EVIDENCE_OK` before their implementations.

- Task 1 RED ran `test_doctor_reports_truncated_ed25519_signer_as_critical`, `test_doctor_configured_signer_path`, `test_audit_host_malformed_signer_is_critical_without_key_bytes`, `test_parse_signer_line_ed25519_rows` and `test_audit_allowed_signers_numbers_lines`. The existing doctor returned Pass for malformed data and ignored the configured file. The compile-only parser scaffold accepted bad Base64 and counted the truncated data as a second valid key.
- Task 2 RED ran `test_signer_rows_fixture_matches_parser`, `test_parse_signer_line_other_key_types`, `test_parse_signer_line_reject_rows` and `test_valid_openssh_time_rows`. The Ed25519 tracer treated options and RSA or ECDSA as unknown types. The time scaffold failed the minimum month and day control.
- Both GREEN runs passed their RED targets. The final focused run passed all 10 matching tests, including both properties and the fixed diagnostic table. The full suite also exercised the configured path, repaired-file, missing-file and empty-file controls.

## Verification

- OpenSSH_10.6p2 returned the recorded exact exit for all 53 fixture rows. Doctor matched every recorded verdict.
- Generated Ed25519, RSA 3072 and ECDSA 256, 384 and 521 public keys each passed through the built binary. Removing content from each encoded blob made the expected line Critical. The diagnostics omitted each key body. The temporary `target/ssh-probe-03-01-*` directory and all throwaway keys were removed.
- The two FIDO-backed types were exercised with synthetic wire layouts. Hardware-backed key generation was unverified. [OpenSSH PROTOCOL.u2f](https://github.com/openssh/openssh-portable/blob/master/PROTOCOL.u2f)
- `cargo tree -e build -i base64ct` returned no build dependency edges for the crate. Cargo metadata for base64ct 1.8.3 contained no custom build target.
- Final `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test`, `cargo deny --format json check` and `cargo machete` exited zero. The full suite passed 498 unit and 116 integration tests. One existing corpus-generation test stayed ignored. Graphify was refreshed in the Phase 03 worktree.
- On starting revision `62737bc0e957024d4f0733c593dc563e45304932`, the advisory gate exited 1 for RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659 on serde_json 1.0.151. The operator assigned the upgrade during this plan. The same advisory check exited zero on 1.0.157 with zero errors. The existing duplicate and yanked warnings remained. [Issue #6](https://github.com/denniyahhco/universal-dev-env/issues/6)

## Deviations from Plan

The operator authorized the lockfile-only dependency upgrade to clear the pre-existing advisory gate. The generated-key probes used a disposable directory under `target` whose removal was verified.

## Issues Encountered

The default sandbox denied the existing HTTP fixture's loopback bind. The isolated failing test passed when the full suite was rerun with loopback access. The advisory scanner also used its existing database with approved access.

GSD could not advance the legacy `Plan: Not started` field. The GSD state commands set the starting position to `1 of 10` and advanced it to `2 of 10`.

## Threat Flags

| Flag | File | Description |
| --- | --- | --- |
| threat_flag: file path selection | src/audit/mod.rs | Global Git config and its includes select the signer file. The process is bounded and lookup failures are Critical. |

## Next Plan

Plan 03-02 can reuse DoctorHome. The shared CLI-01 requirement remains open until the phase's final verification plan records completion.

## Self-Check: PASSED

The created files exist, the 53-row fixture count matches the probe and all five signed commits are ancestors of the recorded plan head.
