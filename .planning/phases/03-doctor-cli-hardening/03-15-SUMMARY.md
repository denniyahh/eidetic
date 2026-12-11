---
phase: 03-doctor-cli-hardening
plan: "15"
subsystem: sync
tags: [rust, locking, typesafe, git, doctor, tdd]
requires:
  - phase: 03-12
    provides: Exact Git index stages and dual hook observations
  - phase: 03-14
    provides: Coherent TypeSafe inputs and checked replacement boundaries
provides:
  - "Bounded same-root local push coordination at CLI dispatch"
  - "Shared fail-closed agent override metadata observation"
  - "Exact hook mode and stage decisions from valid Git index records"
affects: [03-VERIFICATION]
tech-stack:
  added: []
  patterns: ["Canonical scoped advisory lock", "Fallible component-wise metadata checks", "Validate Git headers before exact path selection"]
key-files:
  created: []
  modified: [src/main.rs, src/sync/mod.rs, src/audit/mod.rs, tests/e2e_lifecycle.rs]
key-decisions:
  - "Use a stable file under the canonical template directory and retain the lock through the local push scope."
  - "Use the same conservative agent override probe for classification and replacement."
  - "Validate descendant records and leave their stages outside the exact hook verdict."
requirements-completed: [CLI-02, CLI-04, SEC-05]
coverage:
  - id: D1
    description: "Pure no-op CLI local pushes respect the shared lock and the production scope retains it through ledger handling"
    requirement: CLI-04
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_sync_local_push_coordinates_on_template_root"
        status: pass
      - kind: unit
        ref: "src/sync/mod.rs#test_local_template_push_lock_spans_lifecycle"
        status: pass
    human_judgment: false
  - id: D2
    description: "An uncertain override prevents a request, including force and keyless paths"
    requirement: SEC-05
    verification:
      - kind: unit
        ref: "src/sync/mod.rs#test_agent_override_probe_reports_metadata_failure"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_override_metadata_failure_never_reaches_transport"
        status: pass
    human_judgment: false
  - id: D3
    description: "A valid descendant of a hook-named directory leaves a disk warning and exact hook records retain their stage checks"
    requirement: CLI-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_doctor_hook_index_ignores_tracked_descendants"
        status: pass
      - kind: unit
        ref: "src/audit/mod.rs#test_hook_index_records_preserve_stages_and_reject_invalid_output"
        status: pass
    human_judgment: false
actuals:
  tokens: 17889
  tasks: 3
  commits: 7
commits: 7
plan_head_before: 939b1abe6bb40ad54a0bc7b2323d092a5316b053
plan_head_after: 998cbdab3355e37413e4780ea45d1ac505e92e8b
duration: "23 min"
completed: 2026-12-11
status: complete
---

# Phase 03 Plan 15: Local Push and Hook Follow-Up Summary

Ordinary local pushes now take a bounded lock on the canonical template root through classification, application and state handling. The agent override probe fails closed for uncertain metadata. Doctor validates Git index headers and uses only the exact hook path for mode and stage decisions. [TypeSafe issue #11](https://github.com/denniyahhco/universal-dev-env/issues/11) · [Doctor issue #9](https://github.com/denniyahhco/universal-dev-env/issues/9)

## TDD Gate Compliance

| Control | Observed RED | Signed RED | Signed GREEN |
| --- | --- | --- | --- |
| `test_sync_local_push_coordinates_on_template_root` | Both clean local pushes exited 0 while a separately opened handle held the lock. The same template and ledger bytes remained intact. | `d929c92` | `aaff96f` |
| `test_agent_override_probe_reports_metadata_failure` | The production scan treated a loop in the override locator as absence. The isolated scan performed no request or write. | `886b7b5` | `b6e0072` |
| `test_doctor_hook_index_ignores_tracked_descendants` | Git listed a valid descendant and doctor reported Fail as though the index output were malformed. The exact executable hook control passed. | `908becd` | `aa2c3e9` |

Each named RED used `cargo nextest run --no-tests=fail` with its CLI or binary test target, exited 100 and received `RED_EVIDENCE_OK` against fresh JUnit evidence. The RED reports and command records are in `.gsd/tdd-evidence/03-15/`. The local lock tracer checks passed twice.

## Evidence Scope

- The independently held local lock made both the keyed and forced keyless clean CLI runs time out with exit 2 at the 10-second acquisition budget. Removing the hold alone restored exit 0. Neither the managed template nor ledger changed. The production scope's second handle saw WouldBlock before classification and after the in-scope ledger handling, then acquired after return.
- Git confirmed the path below the tool-owned ignore file was ignored. Alias, nonregular and symlinked metadata controls passed. Reacquisition preserved the lock inode, existing bytes and a compatible CRLF ignore-all file. The remote cache regression and proposal controls passed.
- Each override locator fault stopped all keyed, forced and keyless runs before the counting stub received a request. Removing just the fault allowed one request and a matching local application. The final stale replacement and ordinary TypeSafe outcome checks passed.
- The valid Git descendant gave a single nonregular disk warning with exit 1. Unit controls retained malformed descendant rejection, non-UTF-8 path bytes, exact mode and stage validation, and duplicate-stage rejection for the exact hook.

## Verification

- The full Linux suite passed 557 unit and 157 integration tests, with one existing test ignored. Formatting, Clippy, dependency checks, and Windows test compilation exited 0. The dependency scan reported zero advisory errors, three yank warnings and one duplicate-dependency warning. Native macOS and Windows runtime behavior remain unverified. The final focused run passed 8 unit tests and 14 CLI tests. The source exit guard also exited 0. See `target/phase03-gap-15/gates.tsv` and `target/phase03-gap-15/focused-exits.tsv`.
- Scoped nightly branch coverage exited 0 after 8 unit and 6 integration tests. The report is `target/phase03-gap-15/coverage.txt`.

| Source | Lines | Branches |
| --- | --- | --- |
| `src/main.rs` | 36.45% | 38.22% |
| `src/sync/mod.rs` | 8.14% | 17.53% |
| `src/audit/mod.rs` | 41.90% | 46.97% |

| Safe mutation scope | Candidates | Caught | Missed | Unviable | Timeout | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Initial lock scope | 20 | 14 | 5 | 1 | 0 | 2 |
| Final lock, override and hook parser decisions | 55 | 52 | 0 | 3 | 0 | 0 |

The initial lock run exposed uncovered filesystem-result branches. Deterministic metadata callbacks test permission failures, confirmed absence and the idempotent creation result without timing or request transport. The final scope caught the five previously surviving decisions and also exercised the override and exact hook parser predicates. The candidate lists and logs are in `target/phase03-gap-15/`.

The verified repair tree was `998cbda`. Tools included Rust and Cargo 1.100.1, Rust nightly 1.102.0 for coverage, Git 2.56.1, nextest 0.9.152, cargo-mutants 27.1.0, cargo-llvm-cov 0.9.4, and cargo-deny 0.22.3.

The graph was refreshed and resolves the changed functions. The advisory lock coordinates cooperating UDE local pushes that share the same canonical template root. Noncooperating external writers and request-time concurrent CLI edits remain unverified. CR-02, CR-08 and the remote success wording warning remain outside this plan. Phase verification remains open.

## Self-Check: PASSED

The changed files, three RED records, seven signed task commits, and runtime reports were verified. The documented counts match the completed logs.
