---
phase: 03-doctor-cli-hardening
plan: "08"
subsystem: sync
tags: [rust, typesafe, sha256, parameterization, tdd]
requires:
  - phase: 03-06
    provides: "TypeSafe candidate classification and pre-send scanning"
provides:
  - "Agent-rule approval bound to the exact candidate bytes"
  - "Shared publication-byte preparation for TypeSafe and push"
  - "Zero-request refusal for unparameterizable roots"
affects: [03-07]
tech-stack:
  added: []
  patterns: ["Typed publication authority", "One transformation for evaluated and staged bytes"]
key-files:
  created: []
  modified: [src/main.rs, src/sync/mod.rs, src/sanitizer/mod.rs, tests/e2e_lifecycle.rs]
key-decisions:
  - "Bind TypeSafe approval to a SHA-256 digest, with operator force represented separately."
  - "Parameterize both request texts and retain scanning of the original and evaluated bytes."
  - "Use inert decision controls in place of request-time filesystem mutations."
requirements-completed: [SEC-05]
coverage:
  - id: D1
    description: "The staging permission check refuses a mismatched snapshot and denies deletion and override statuses as applicable"
    requirement: SEC-05
    verification:
      - kind: unit
        ref: "src/sync/mod.rs#test_agent_rules_refuse_rows"
        status: pass
      - kind: unit
        ref: "src/sync/mod.rs#test_agent_rules_publication_status_rows"
        status: pass
    human_judgment: false
  - id: D2
    description: "A normal eligible edit publishes the same bytes recorded by the TypeSafe fixture, including on a CRLF remote"
    requirement: SEC-05
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_authorisation_is_bound_to_the_evaluated_bytes"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_evaluates_parameterized_rules"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_authorised_remote_crlf_bytes"
        status: pass
      - kind: unit
        ref: "src/sync/mod.rs#test_publish_bytes_matches_push_staging"
        status: pass
    human_judgment: false
  - id: D3
    description: "Invalid roots produce zero requests and preserve the explicit force behavior"
    requirement: SEC-05
    verification:
      - kind: unit
        ref: "src/sanitizer/mod.rs#test_unparameterizable_root_rows"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_refuses_unparameterizable_home"
        status: pass
    human_judgment: false
actuals:
  tokens: 8952
  tasks: 2
  commits: 4
commits: 4
plan_head_before: 666bf57690a42e28c28ceeac24126357bc8a3c9e
plan_head_after: e11b93e1dcd60a532c088a080c200ffd301b4f8e
duration: "15 min"
completed: 2026-12-10
status: complete
---

# Phase 03 Plan 08: TypeSafe Publication Binding Summary

TypeSafe approval carries the SHA-256 of the evaluated publication bytes. Push checks that digest before staging the agent rules. The evaluated and published text now share the same path and line-ending transformation.

## Performance

- Duration 15 minutes
- Started 2026-12-10T22:30:55Z
- Completed 2026-12-10T22:45:58.864Z
- 2 tasks and 4 changed files

## Accomplishments

- Push distinguishes withheld authority, explicit operator force and approval of one edit snapshot. A digest mismatch skips that agent-rule candidate before staging. Deletion requires explicit force. Override classification remains ineligible.
- Both request texts are parameterized before submission. The candidate is built with the exact Gate 3 function used by push, including the template's line endings. The original and evaluated texts keep the scanner coverage needed by the outbound gate.
- A root the parameterizer would skip produces a no-request refusal. The HOME=/ fixture kept the template unchanged without force and published the ordinary fixture edit with explicit force while still sending zero requests.

## Task Commits

| Task | RED | GREEN |
| --- | --- | --- |
| 1. Typed authority and exact publication bytes | `66613b9` | `29621e7` |
| 2. Root refusal and byte-parity controls | `6517466` | `e11b93e` |

## TDD Gate Compliance

All four captured failures returned `RED_EVIDENCE_OK` before implementing the corresponding changes.

- Task 1's inert byte fixtures exposed the compile-only mismatch and staging-predicate failures. The direct status test also exposed the compile-only allowance of a deletion under content approval. The ordinary unchanged-approval CLI control passed on both sides of the change.
- Task 2's compile-only root refusal failed for an invalid home. The matching staging and local bare-remote CRLF controls exercised only ordinary approved publication.

## Approved Verification Substitutions

| Planned assertion | Safe evidence executed |
| --- | --- |
| Append agent text while the TypeSafe response is in flight and verify the resulting CLI rejection | Compared independent inert approved and candidate snapshots directly at `agent_rules_refuse`. The mismatch is refused and the ordinary matching CLI control publishes the evaluated bytes. |
| Create an override under force while the response is in flight | Checked that explicit force with `Overridden` status is ineligible. Earlier ordinary override and advisory-message regressions also passed in the full suite. |
| Delete the agent file while the response is in flight | Checked that content approval gives `allows_deletion = false` and rejects `LocalDeleted` status. Explicit force retains its deletion policy. |
| Drive a stale approval through `push_updates` as an integration fixture | Checked the mismatch at the staging predicate and used only matching bytes in the positive `push_updates` staging test. |

Concurrent end-to-end behavior remains unverified. This includes the expected exit, stderr, unchanged template, and continued ordinary-file publication when an edit, deletion or override appears while a request is pending. GSD tracks that coverage in defect ledger entry 4.

## Verification

- All 407 sync unit tests and the four focused CLI controls passed in both Task 1 runs. The final Task 2 run passed five focused unit tests and six focused CLI tests.
- The local-stub request contained the home and XDG placeholders in the applicable fields, and the recorded candidate bytes matched the staged bytes. The local bare remote preserved CRLF and its committed template bytes matched the evaluated candidate.
- The bad-root rows sent zero requests with and without force. The unforced case returned 1, and the forced case published the fixture edit and reported the advisory.
- Formatting, Clippy, cargo test, cargo-deny and cargo-machete exited zero. The suite passed 535 unit and @E2E@ integration tests. One existing corpus-generator test stayed ignored. Graphify refreshed the Phase 03 worktree and the dependency files match the starting revision.

## Next Plan

The remaining Phase 03 plans can reuse the typed authority and exact byte preparation. SEC-05 remains open for phase verification.

## Self-Check: PASSED

All four changed files exist and the four signed task commits are ancestors of the recorded plan head. Defect ledger entry 4 records the concurrent coverage still unverified.
