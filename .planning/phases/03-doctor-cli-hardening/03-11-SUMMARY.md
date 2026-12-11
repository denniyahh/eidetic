---
phase: 03-doctor-cli-hardening
plan: "11"
subsystem: doctor
tags: [rust, openssh, git, tdd]
requires:
  - phase: 03-01
    provides: Strict signer wire checks and a reproducible host fixture
  - phase: 03-07
    provides: The CLI exit contract and baseline guard tests
provides:
  - "Signer validation that treats free-text comments as opaque bytes"
  - "Effective global Git signing queries with fixed failure diagnostics"
affects: [03-VERIFICATION]
tech-stack:
  added: []
  patterns: ["Byte tokenization before strict structural decoding", "Status-aware NUL-framed Git queries"]
key-files:
  created: []
  modified: [src/audit/ssh.rs, src/audit/mod.rs, tests/e2e_lifecycle.rs]
key-decisions:
  - "Validate UTF-8 in principals, options, type and Base64 fields. Skip trailing and full-line comment bytes."
  - "Read all three global signing values with includes and preserve Git's output framing. Report fixed text for Git read failures."
requirements-completed: [CLI-01, CLI-04]
coverage:
  - id: D1
    description: "Doctor and OpenSSH accept both comment byte cases, and doctor reports malformed structure as Critical"
    requirement: CLI-01
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_accepts_opaque_signer_comments"
        status: pass
      - kind: unit
        ref: "src/audit/ssh.rs#test_signer_structure_requires_utf8_but_comments_are_opaque"
        status: pass
    human_judgment: false
  - id: D2
    description: "Doctor honors effective global signing settings and keeps malformed or failed Git lookups Critical"
    requirement: CLI-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_host_uses_effective_global_signing"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_rejects_malformed_global_git_queries"
        status: pass
    human_judgment: false
actuals:
  tokens: 7454
  tasks: 2
  commits: 4
commits: 4
plan_head_before: d9d5738f834f05064dafc9a7bf4e02278d53a1b0
plan_head_after: a2d68da5cf3cb2a9c8a43fa3ebfad06d9a5a4238
duration: "21 min"
completed: 2026-12-11
status: complete
---

# Phase 03 Plan 11: Host Doctor Verification Gaps Summary

Doctor accepts non-UTF-8 signer comments while validating the signer fields and key wire format. It reads effective global Git SSH signing settings with includes and typed boolean conversion. The changes address CR-09 and CR-07. [Issue #9](https://github.com/denniyahhco/universal-dev-env/issues/9)

## TDD Gate Compliance

| Task | Failing control | RED | GREEN |
| --- | --- | --- | --- |
| Opaque signer comments | OpenSSH accepted both paired fixtures. Doctor accepted ASCII and exited 2 when only the comment byte changed. Nextest exited 100. | `0025907` | `688c54e` |
| Effective global signing | Direct literal `true` passed. Independent Git queries returned `ssh` and canonical `true` for included `yes`, then doctor exited 2. Nextest exited 100. | `f53b799` | `a2d68da` |

Both failures returned `RED_EVIDENCE_OK` with fresh JUnit evidence. The signer tracer passed its exact checks twice after the fix. The malformed-body control exited 2 and named the file and line without exposing test input bytes. The signing tests passed for true and false aliases, precedence, unset and invalid values, malformed NUL framing, empty path, and unsuccessful Git reads.

## Verification

- The full Linux suite passed 543 unit tests and @E2E@ integration tests. One existing test stayed ignored.
- Formatting, Clippy, cargo-deny and cargo-machete exited 0. Cargo-deny still reported three yank warnings and one duplicate-dependency warning.
- Windows test compilation exited 0. Only Linux runtime behavior was exercised in this plan.
- Scoped nightly line and branch coverage exited 0 after 12 unit tests and 19 doctor integration tests. The report is `target/phase03-gap-11/coverage.txt`.

| Source | Lines | Branches |
| --- | --- | --- |
| `src/audit/mod.rs` | 47.39% | 64.42% |
| `src/audit/ssh.rs` | 99.53% | 98.28% |

| Local mutation scope | Candidates | Caught | Missed | Unviable | Timeout | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Changed signer parser functions | 52 | 47 | 0 | 4 | 1 | 3 |
| Host signing and Git lookup functions | 23 | 22 | 0 | 1 | 0 | 0 |

The signer scope's only timeout matched the known `split_unquoted` offset mutation. An anchored run selected exactly that candidate and reproduced its timeout with exit 3. The isolated and scoped timeout entries match. The reports are under `target/phase03-gap-11/`.

## Scope and Deviations

- The automatic review denied the Mac source transfer. The same scoped mutation tests ran on Linux against tracked snapshots. Mac runtime verification remains open.
- The tests verified the OpenSSH control locally. OpenSSH is used only by the integration fixture. [OpenSSH manual](https://man.openbsd.org/ssh-keygen.1)
- The Git fixture checked include precedence and typed output against Git itself. [Git config manual](https://git-scm.com/docs/git-config)
- The forced graph refresh resolved the new Git helper and integration test in the worktree graph. The plan's completion evidence is recorded here for the separate phase verification.

## Self-Check: PASSED

The three changed files and the coverage report were verified. All four signed task commits are ancestors of the recorded plan head.
