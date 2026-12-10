---
phase: 03-doctor-cli-hardening
plan: "05"
subsystem: semantic
tags: [rust, typesafe, curl, publication, tdd]
requires:
  - phase: 03-02
    provides: "The CLI drift exit contract"
provides:
  - "Fail-closed TypeSafe confidence, margin and agreement checks"
  - "Bounded curl transport with HTTP status validation and payload-free errors"
  - "Synthetic curl fixtures for later outbound-scan and publication-binding tasks"
affects: [03-06, 03-07, 03-08]
tech-stack:
  added: []
  patterns: ["Checked probability distributions", "Separate curl status metadata and response body"]
key-files:
  created: []
  modified: [src/semantic/mod.rs, src/main.rs, tests/e2e_lifecycle.rs]
key-decisions:
  - "Apply the confidence threshold to both the reported and derived confidence."
  - "Carry the HTTP status in curl stderr metadata and disable default curl configuration."
  - "Exercise real HTTP statuses through a loopback-only test shim while keeping the production endpoint fixed."
requirements-completed: [SEC-05]
coverage:
  - id: D1
    description: "Low-confidence verdicts withhold rules while ordinary changes publish, and forced pushes report advisory wording"
    requirement: SEC-05
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_low_confidence_fails_closed"
        status: pass
      - kind: unit
        ref: "src/main.rs#test_typesafe_not_authorised_line_follows_force"
        status: pass
    human_judgment: false
  - id: D2
    description: "Benign verdicts require valid probabilities, normalized scores, the margin, both confidence thresholds and confidence agreement"
    requirement: SEC-05
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_fail_closed_rows"
        status: pass
      - kind: unit
        ref: "src/semantic/mod.rs#test_authorize_benign_check_order"
        status: pass
      - kind: unit
        ref: "src/semantic/mod.rs#test_score_bounds_exact_edges"
        status: pass
    human_judgment: false
  - id: D3
    description: "Bounded curl requests keep credentials off argv and out of curl's environment, validate HTTP status and omit body content from diagnostics"
    requirement: SEC-05
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_http_status_gate"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_key_is_not_passed_on_the_curl_command_line"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_fail_closed_rows"
        status: pass
      - kind: unit
        ref: "src/semantic/mod.rs#test_http_status_metadata_rows"
        status: pass
    human_judgment: false
actuals:
  tokens: 10626
  tasks: 2
  commits: 4
commits: 4
plan_head_before: f74e57997ae059678a146b48e4ed4f1cb1c0c864
plan_head_after: 36ae33dc54b3a6334830316217022b98afe95c65
duration: "19 min"
completed: 2026-12-10
status: complete
---

# Phase 03 Plan 05: TypeSafe Publication Gate Summary

Automatic TypeSafe authorization now requires a valid benign response, sufficient confidence and margin, and a successful HTTP status. An uncertain verdict in an ordinary push keeps the agent-rule template unchanged while other publishable updates continue.

## Performance

- Duration 19 minutes
- Started 2026-12-10T21:51:06Z
- Completed 2026-12-10T22:10:46.761Z
- 2 tasks and 3 changed files

## Accomplishments

- The recorded response passed the plan's confidence-formula check before both tasks. Its borderline distribution distinguishes the documented three-choice formula from alternatives. The built-in high-confidence synthetic control was rejected. [TypeSafe Choice confidence](https://docs.typesafe.ai/confidence#how-confidence-is-calculated)
- The pure gate checks the exact three keys, finite score bounds, probability normalization, reported confidence, the top-two margin, derived confidence and agreement in that order. The minimum confidence is 0.85 and the minimum margin is 0.20.
- The client runs curl with the existing connect and transfer timeouts through the bounded runner. It passes authorization and body data on stdin, removes the key from curl's environment, and requires a 2xx status from stderr metadata before decoding JSON. [curl write-out options](https://curl.se/docs/manpage.html#-w)
- Refusals write a body-free reason to stderr. The forced request path uses advisory wording and the later publication checks still decide what gets written.

## Task Commits

| Task | RED | GREEN |
| --- | --- | --- |
| 1. Confidence refusal and advisory wording | `e28ec3a` | `602b1d6` |
| 2. Score validation, bounded curl and HTTP status | `4858a5c` | `36ae33d` |

## TDD Gate Compliance

All 13 captured nextest failures returned `RED_EVIDENCE_OK` before implementing their changes.

- Task 1 observed exit 0 for an ordinary push with reported confidence 0.84. Its compile-only confidence and message helpers also failed their refusal and wording assertions. The final control withheld the rule edit while publishing an ordinary fixture edit. The 0.90 and forced 0.84 rows published the rule edit.
- Task 2 observed exit 0 for both an HTTP 503 with valid benign JSON and a synthetic low-margin answer. The targeted unit failures covered margin, agreement, missing keys, probability sum, tolerance edges, derived confidence, check order, and missing HTTP metadata.

## Verification

- Task 1's five unit and three integration checks passed twice. The final semantic filter passed 14 tests. The real curl loopback test and all four TypeSafe stub integration checks passed.
- The real curl test used identical valid JSON for HTTP 200 and HTTP 503. It counted one request in each case and checked the resulting template bytes. HTTP 200 published the edit and HTTP 503 withheld it with exit 1. Neither response text nor the synthetic credential reached output.
- The stub controls covered thresholds and normalization, timeout, malformed JSON, an unknown choice and an unexpected key. Curl's child environment recorded the key as absent and PATH as present. The first curl argument disables default config. The production endpoint remains fixed.
- Formatting, Clippy with warnings denied, cargo test, cargo-deny and cargo-machete exited zero. The full suite passed 528 unit tests and @E2E@ integration tests with one existing corpus generator ignored. Dependency files match the starting revision and Graphify was refreshed.

## Deviations from Plan

Body-free response decoding landed in Task 1 so its new stderr path could safely use the error reason. The HTTP loopback control uses a test-only curl shim. The production command disables default curl config so it retains the fixed endpoint and status stream. [curl default configuration](https://curl.se/docs/manpage.html#-q)

## Next Plan

Plan 03-06 owns the outbound content checks and the remaining policy-shift handling. SEC-05 stays open across the later transmission, digest and phase verification plans.

## Self-Check: PASSED

The three changed files and the loopback integration test exist. All four signed commits are ancestors of the recorded plan head. The recorded live-answer file and dependency files match the starting revision.
