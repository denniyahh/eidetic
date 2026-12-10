---
phase: 03-doctor-cli-hardening
plan: "06"
subsystem: semantic
tags: [rust, typesafe, outbound-scan, publication, tdd]
requires:
  - phase: 03-05
    provides: "TypeSafe refusal messages, strict verdict checks and counting fixtures"
provides:
  - "Publish-path secret scanning of both TypeSafe inputs"
  - "Publish-candidate classification before any request"
  - "Publication and deletion reporting drawn from the successful push result"
affects: [03-07, 03-08]
tech-stack:
  added: []
  patterns: ["Reuse the push comparison for request eligibility", "Report publication from the observed push result"]
key-files:
  created: []
  modified: [src/main.rs, src/sanitizer/mod.rs, tests/e2e_lifecycle.rs]
key-decisions:
  - "Reuse the push scan and publication path for TypeSafe checks."
  - "Classify TypeSafe candidates only when configured and report skipped requests with their first reason."
  - "Report no-key publications and forced deletions only after a successful push outside proposal mode."
requirements-completed: [SEC-05]
coverage:
  - id: D1
    description: "A scanner finding on either TypeSafe input produces zero requests"
    requirement: SEC-05
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_upstream_secret_is_never_sent"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_never_sends_unscanned_or_unpublishable_text"
        status: pass
    human_judgment: false
  - id: D2
    description: "Only a locally modified publish candidate reaches the counting stub"
    requirement: SEC-05
    verification:
      - kind: unit
        ref: "src/main.rs#test_typesafe_send_refusal_rows"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_never_sends_unscanned_or_unpublishable_text"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_states_every_unevaluated_outcome"
        status: pass
    human_judgment: false
  - id: D3
    description: "TypeSafe refusal and publication output follows forcing, scan errors and proposal mode"
    requirement: SEC-05
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_policy_shift_and_force"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_after_push_line_is_absent_under_pr"
        status: pass
      - kind: unit
        ref: "src/main.rs#test_typesafe_after_push_line_rows"
        status: pass
    human_judgment: false
actuals:
  tokens: 11044
  tasks: 3
  commits: 6
commits: 6
plan_head_before: 7357568e6860e3d644fc47995ac6e4b523110284
plan_head_after: e20740e28529e1734dee676d4f908707fbbb32e8
duration: "15 min"
completed: 2026-12-10
status: complete
---

# Phase 03 Plan 06: TypeSafe Outbound Checks Summary

TypeSafe receives the agent-rule comparison only for eligible local edits after both texts pass the publish-path secret scan. The push reports skipped requests and states actual publications from its result after success.

## Performance

- Duration 15 minutes
- Started 2026-12-10T22:13:24Z
- Completed 2026-12-10T22:29:07.498Z
- 3 tasks and 3 changed files

## Accomplishments

- Both texts use `scan_bytes` with the same publish-relative path as push. Findings on either input withhold the request. Diagnostics name the applicable fixture rule and path without the matched content. The upstream finding permits the clean local replacement under `--force` without a request.
- The configured client checks symlink refusal, the push scan result and template logic before reading or evaluating the candidate. Local overrides, upstream-only changes, template logic and deletions receive their own reasons. The request payload remains limited to the fixed agent-rule path.
- No-key and forced-deletion messages use the actual push result after success. A proposal keeps its separate wording and leaves the canonical branch untouched. Policy shifts still refuse the whole unforced push, and project exceptions withhold the rules while allowing ordinary changes.

## Task Commits

| Task | RED | GREEN |
| --- | --- | --- |
| 1. Scan the upstream template and local text | `e9dd494` | `d6d9b4c` |
| 2. Evaluate only publish candidates | `13614a7` | `521db35` |
| 3. Report unevaluated and successful outcomes | `cc431a6` | `e20740e` |

## TDD Gate Compliance

All six recorded nextest failures returned `RED_EVIDENCE_OK` before implementation.

- Task 1 observed a request in the counting stub for an inert scanner marker in the upstream fixture. The same fixture later produced zero requests, with a one-request clean control.
- Task 2 observed a request for an overridden rule and a compile-only predicate that gave no refusal for template logic.
- Task 3 observed a missing no-key reason, an empty after-push message from its compile-only helper, and a successful direct local-remote push lacking the publication line. The proposal control and the policy decision cases exercised existing behavior.

## Verification

- The three Task 1 checks passed twice. The five Task 2 checks and six Task 3 checks passed. The 16 outcome rows produced zero TypeSafe requests, including non-UTF-8 local and upstream text, missing templates, symlinks and read failures.
- The unreadable fixtures verified that each read failed with the test user's permissions. Both CLI runs reported classification failure and exited 2.
- The bare-repo fixture used a local `gh` stub. Its proposal left the canonical branch untouched and omitted the publication line. The direct-push control advanced the canonical branch and reported publication.
- The CLI has no remaining bare exit-1 or exit-2 literals. Formatting, Clippy, cargo test, cargo-deny and cargo-machete exited zero. The full suite passed 530 unit tests and @E2E@ integration tests, with one existing corpus generator ignored.
- Graphify refreshed the final code and found one production semantic-evaluation call site. The dependency files match the starting revision. TypeSafe tests used only local stubs or the existing loopback fixture with synthetic credentials.

## Deviations from Plan

The unevaluated-outcome test also covers forced non-UTF-8 local and upstream inputs and a forced missing-template control. The generic configured-client banner was removed so a skipped request gets its own single reason.

## Next Plan

Plan 03-08 binds authorization to the published bytes. The shared SEC-05 requirement stays open pending that work and phase verification.

## Self-Check: PASSED

The three changed files and the outcome checks exist. All six signed commits are ancestors of the recorded plan head. The dependency files and recorded live-answer fixture match the starting revision.
