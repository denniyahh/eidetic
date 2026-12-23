---
phase: "07"
slug: canonical-representation-and-privacy
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-23"
---

# Phase 07 — Validation Strategy

## Test Infrastructure

| Property | Value |
|---|---|
| Framework | Rust test harness, cargo-nextest, and proptest |
| Config | `.config/nextest.toml` |
| Focused suite | `cargo nextest run --locked --no-tests=fail -E 'test(phase07)'` |
| Existing contract smoke | `cargo nextest run --locked --no-tests=fail -E 'test(profiles) or test(taxonomy)'` |
| Property suite | `cargo test --locked --test '*_properties'` |
| Full suite | `cargo nextest run --locked --no-tests=fail` |
| Runtime | 12 focused tests passed at `f728fd1` |

## Sampling Rate

Run each TDD task's focused nextest command on the intended failing assertion and again after implementation. Keep fresh JUnit evidence from `target/nextest/default/junit.xml` and preserve the actual exit code and exact test names. Run one control at a time and record a passing run after repairing it. A build failure, zero selected tests, timeout or fixture setup error does not establish an assertion failure.

Run the phase selection, existing contract smoke and full suite at each wave boundary. Run the property command when the property target exists. Before phase verification or a feature push, record the full and property suite results with exact counts and source SHA. Record hosted results against the exact PR head when available. A local run establishes local behavior. Required status and scheduled integration coverage depend on hosted evidence.

Run Cargo from the linked feature worktree root in every wave. Read planning inputs and previous summaries from the personal `workspace/denniyahh` checkout or the absolute planning paths the orchestrator supplies. The `origin/develop` base contains no `.planning` tree.

## Per-Task Verification Map

| Task | Wave | Requirement | Test or check | First RED and independent controls | Threats | Status |
| --- | --- | --- | --- | --- | --- | --- |
| 07-01-01 | 1 | DATA-01, DATA-02 | `records::fixtures::phase07_fixture_round_trip` | RED at `fixture emits one screened artifact`. Positive fixture traverses the real binding and sink. Vary only artifact selection and verify comparison bytes and permitted reports. | T-07-01, T-07-03 | Covered |
| 07-01-02 | 1 | DATA-01 / A1 | `records::fixtures::phase07_canonical_permutation`, `records::fixtures::phase07_significant_change`, `records::fixtures::phase07_incompatible_contract` | RED at `fixture order leaves canonical bytes unchanged`. Isolate ordering, each volatile field, sequence order, each changed axis, duplicate identity, coverage, keyed uncertainty and version controls. Pin current bytes and digest. | T-07-01, T-07-02, T-07-03 | Covered |
| 07-02-01 | 2 | DATA-02 | `records::fixtures::phase07_artifact_consent`, `records::fixtures::phase07_sensitive_projection` | RED at `selected unsafe artifact reports a bounded screening reason`. Vary per-artifact selection, applicable policy, classification, encoding eligibility and scanner outcome separately. Check direct preimage, safe metadata, actual sink and diagnostics with independent marker witnesses. | T-07-04, T-07-05 | Covered |
| 07-02-02 | 2 | DATA-02 / A9 | `records::fixtures::phase07_export_selection`, `records::fixtures::phase07_a9_safe_outputs` | RED at `selected safe reference appears in the preview`. Exercise independent export intent, selection and additional redaction. A9 varies only a marker and checks preimage, digest, reference, diagnostics, sink and both report formats. | T-07-04, T-07-05, T-07-06 | Covered |
| 07-03-01 | 3 | DATA-01, DATA-02 | `phase07_prop_canonical_equivalence`, `phase07_prop_contract_and_coverage`, `phase07_prop_retention_authorization`, `phase07_prop_export_authorization` | RED at `permuted captures have identical preimages` in the ordering control. Run generated version, coverage, consent and redaction controls independently. Revert local mutations before staging. | T-07-01 through T-07-07 | Covered |
| 07-03-02 | 3 | DATA-01, DATA-02 | `property-tests` workflow contract and locked Cargo property command | Missing workflow at baseline. Substitute a wrong target, swap schedule and event case counts, and swap their ref outcomes in separate copies. The respective `target`, `cases`, and `ref` assertions reject them. Verify Cargo rejects the wrong target. Restore the workflow and run the real command. | T-07-07, T-07-08, T-07-SC | Covered |

### Focused Commands

| Task | Automated command |
| --- | --- |
| 07-01-01 | `cargo nextest run --locked --bin ude --no-tests=fail -E 'test(=records::fixtures::phase07_fixture_round_trip)'` |
| 07-01-02 | `cargo nextest run --locked --bin ude --no-tests=fail -E 'test(=records::fixtures::phase07_canonical_permutation) or test(=records::fixtures::phase07_significant_change) or test(=records::fixtures::phase07_incompatible_contract)'` |
| 07-02-01 | `cargo nextest run --locked --bin ude --no-tests=fail -E 'test(=records::fixtures::phase07_artifact_consent) or test(=records::fixtures::phase07_sensitive_projection)'` |
| 07-02-02 | `cargo nextest run --locked --bin ude --no-tests=fail -E 'test(=records::fixtures::phase07_export_selection) or test(=records::fixtures::phase07_a9_safe_outputs)'` |
| 07-03-01 | `cargo nextest run --locked --test phase07_properties --no-tests=fail -E 'test(phase07_prop_)'` |
| 07-03-02 | The YAML contract command in [07-03-PLAN.md](07-03-PLAN.md), Task 2, followed by `cargo test --locked --test '*_properties'` |

## Wave 0 Requirements

- Task 07-01-01 creates the private fixture entry point and its test module before its tracer implements the behavior. The existing Rust harness and nextest JUnit configuration cover Wave 1.
- Task 07-03-01 creates the missing `tests/phase07_properties.rs` target before its property assertions. Task 07-03-02 adds and validates the narrow hosted job.
- Fixture inputs are compiled and synthetic. The retention sink is an in-memory vector. The existing compatibility suite uses its own isolated subprocess fixtures.

## Manual-Only Verifications

All Phase 07 behaviors are testable with synthetic fixtures. Live discovery starts in Phase 08 and full multi-machine acceptance belongs to Phase 13. GitHub reports zero required status checks on `develop`. The property job's hosted PR result and scheduled execution have separate evidence.

## Source Coverage Audit

| Source | Item | Plan tasks | Status |
| --- | --- | --- | --- |
| GOAL | Make equivalent content comparable and safe to retain, with A1 and A9 fixture evidence | 07-01-01, 07-01-02, 07-02-01, 07-02-02 | Verified locally |
| REQ | DATA-01 stable versioned bytes and digest, compatibility diagnostics | 07-01-01, 07-01-02, 07-03-01 | Verified locally |
| REQ | DATA-02 local privacy boundary, separate consent and checked output | 07-01-01, 07-02-01, 07-02-02, 07-03-01 | Verified locally |
| RESEARCH | Closed input and safe envelope, stable installation key, ordered bytes, known-answer digest, version mismatch and incomplete coverage | 07-01-01, 07-01-02, 07-03-01 | Verified locally |
| RESEARCH | Positive admission, real sanitizer, bounded reasons, actual sink and retained byte checks | 07-01-01, 07-02-01, 07-02-02 | Verified locally |
| RESEARCH | Independent consent and one filtered preview for both formats | 07-02-01, 07-02-02, 07-03-01 | Verified locally |
| RESEARCH | Existing Cargo graph, no public fixture entry, Profile compatibility, JUnit, standalone property target and hosted job | 07-01-01, 07-01-02, 07-03-01, 07-03-02 | Verified locally |
| CONTEXT | D-01 reproducible bytes and separate volatile evidence | 07-01-01, 07-01-02 | Verified locally |
| CONTEXT | D-02 independently versioned representation and normalization | 07-01-01, 07-01-02 | Verified locally |
| CONTEXT | D-03 checked projection, safe typed reference and omission | 07-01-01, 07-02-01, 07-02-02 | Verified locally |
| CONTEXT | D-04 explicit selection and policy prior to screening and retention | 07-01-01, 07-02-01 | Verified locally |
| CONTEXT | D-05 independent export, field selection and redaction | 07-01-01, 07-02-02 | Verified locally |
| CONTEXT | D-06 synthetic fixture controls and A1/A9 witnesses | 07-01-01, 07-01-02, 07-02-01, 07-02-02, 07-03-01 | Verified locally |

### Planning Decisions

- [auto] Register the fixture entry point only in the binary test harness and share the pure model and renderer modules with Cargo's standalone property crate. This exercises the actual implementation and preserves existing entry points.
- [auto] Encode the internal comparable projection as compact typed JSON and identify its exact bytes with the existing SHA-256 API. This gives the fixture a versioned, reproducible byte vector.
- [auto] Use an in-memory sink and a dedicated locked properties workflow. The sink makes the actual retention boundary observable and the job follows the existing GitHub runner convention.

## Validation Sign-Off

- [x] Each task has an automated test and a stated failing assertion.
- [x] The focused suite runs with no empty selections.
- [x] Full and property suites pass on the verified source commit.
- [x] Hosted property job evidence is recorded against the reviewed head when available.
- [x] Nyquist compliance is recorded after execution evidence is available.

## Execution Evidence

The three plan summaries record assertion-level RED, passing repairs, and control commands. The locked full suite passed 830 tests at `adb3517`, 834 at `cbfe515`, and 838 on the unchanged full retry at `f728fd1`, with one existing skip each. The four standalone properties passed at both 128 and 1024 cases. The workflow parser and Cargo target controls passed locally. The first Wave 3 run hit a transient TypeSafe loopback assertion. Its isolated rerun and the full retry both passed at `f728fd1`. The cause remains unverified.

## Validation Audit 2026-12-23

| Metric | Count |
|---|---|
| Gaps found | 0 |
| Resolved | 0 |
| Escalated | 0 |

After the review repairs, the final Linux host regression at `4825482` passed 840 tests with one existing ignored test. The separate locked property target passed 4/4. The 14 focused Phase 07 tests include the new unavailable-coverage and canonical-ordering regressions. See [07-REVIEW-FIX.md](07-REVIEW-FIX.md) for the assertion controls and fresh-target rerun.

## Hosted Evidence

Draft [PR #9](https://github.com/denniyahh/eidetic/pull/9) into `develop` has six successful checks at exact head `209f2cbf5a6fc6f19116ad11c45ffdc7df85f018`. The [property-tests job](https://github.com/denniyahh/eidetic/actions/runs/51435678840/job/158939718939) ran as a pull request with 128 cases per property and passed all four tests. GitHub reported no required check contexts on `develop`. The scheduled 1024-case job awaits the workflow on the default branch, `main`. The 1024-case configuration passed locally.

The DevFlow worktree's default Cargo target was rebuilt after its stale test artifact referenced the removed review worktree. The representative lifecycle test passed from that default target.
