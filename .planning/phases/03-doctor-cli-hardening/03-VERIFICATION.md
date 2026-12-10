---
phase: 03-doctor-cli-hardening
verified: 2026-12-10T23:50:04Z
status: gaps_found
score: 24/30 must-haves verified
behavior_unverified: 1
overrides_applied: 0
verified_revision: 017f869537c0692d019e9f9cf7af43cfbace7b59
covered_files:
  - ".planning/phases/03-doctor-cli-hardening/03-01-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-01-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-02-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-02-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-03-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-03-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-04-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-04-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-05-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-05-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-06-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-06-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-07-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-07-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-08-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-08-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-09-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-09-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-10-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-10-SUMMARY.md"
  - "Cargo.lock"
  - "Cargo.toml"
  - "README.md"
  - "src/audit/mod.rs"
  - "src/audit/ssh.rs"
  - "src/cli/mod.rs"
  - "src/main.rs"
  - "src/process.rs"
  - "src/sanitizer/mod.rs"
  - "src/semantic/mod.rs"
  - "src/sync/mod.rs"
  - "src/sync/staging.rs"
  - "tests/e2e_lifecycle.rs"
  - "tests/fixtures/allowed_signers_rows.txt"
covered_digest: "v4:sha256:7ddb666f55a9fff66f5e3c9af436a5e15b29b0069d689ee8e84cdca9d8c5d621"
decision_coverage:
  honored: 21
  total: 21
  not_honored: []
must_haves:
  truths:
    - "Host doctor verifies OpenSSH public keys against standard ssh-ed25519 wire formats and catches malformed or corrupted keys."
    - "Repository doctor audits both filesystem executable bits and Git index modes for all hook templates."
    - "Repository doctor resolves the project config include canonically from Git's reported config origin and works from subdirectories."
    - "All CLI invocations return 0 on clean success, 1 on warning or drift, and 2 on critical security or system failure."
    - "TypeSafe fails closed below the confidence or margin threshold, scans both texts, and excludes local-only or overridden content."
    - "For UTF-8 signer files, the CLI rejects the specified malformed principals, options, times and key wire formats and reports path, line and error kind without key bytes."
    - "The ordinary UTF-8 signer fixture agrees with OpenSSH and supported non-Ed25519 key wire structures are covered."
    - "The host fixture isolates PATH and repository discovery, and a missing or signer-free file remains Critical."
    - "Doctor text and JSON share the severity mapping, with optional tools informational and diagnostics matching the tested outcome."
    - "Sync status reports drift through exit 1 with its count and clean state through exit 0, retaining exit 2 for scan or state failures."
    - "Doctor uses the discovered top level for each audit and diagnoses repository and Git lookup failures."
    - "Doctor reads local and enabled worktree include origins, accepts the intended root or main-worktree target, and leaves the config unchanged."
    - "For regular nonempty hooks with a resolved or empty index, disk and index mismatches report the corresponding remedies."
    - "A non-not-found metadata error is Fail and the output contains one ordered report per hook."
    - "Benign approval requires valid scores, agreement, both confidence checks and the top-two margin."
    - "Invalid or unavailable verdicts withhold the ordinary edit and explicit force remains advisory."
    - "TypeSafe transport is bounded and diagnostic output omits response content and credentials."
    - "Both original representations and the exact changed request texts are secret-scanned with the publish-relative path."
    - "Stable overrides, local-only paths, template logic, upstream-only changes, absence of a key and deletion skip transport in the tested cases."
    - "The stable deletion, unreadable, non-UTF-8, symlink, policy-shift and missing-key cases follow the planned refusal and explicit-force rules."
    - "PR mode creates only a proposal and suppresses the direct-publication notice."
    - "The exit-contract table checks the reachable set, outcomes, diagnostics and README example, and process exits use named constants or the doctor result."
    - "Scoped mutation and coverage artifacts exist and the phase regression and lint gates pass."
    - "The stable request uses the same candidate transformation as staging, preserves the upstream line-ending style and withholds requests for unparameterizable roots."
    - "The staging predicate accepts an approved candidate digest only for matching bytes, while deletion requires force and overridden status remains ineligible."
    - "The CLI preserves the intended exit status, stderr, target state and ordinary-file behavior when agent rules are edited, deleted or overridden while the request is pending."
    - "Doctor rejects unsupported formats and init propagates failed registration, chmod and Git query steps to exit 2."
    - "Init keeps existing include values, skips absent hooks, and only chmods scripts it creates."
    - "A push with changes to record returns exit 2 on state save failure, and a no-op push skips the state save."
    - "Init returns exit 2 on a required read or missing-file comparison failure and skips truly absent files."
gaps:
  - truth: "Host doctor verifies OpenSSH public keys against standard ssh-ed25519 wire formats and catches malformed or corrupted keys."
    status: failed
    reason: "Whole-file UTF-8 decoding rejects a valid OpenSSH signer when only its trailing comment contains legacy-encoded bytes. The paired offline control demonstrated the false Critical and exit 2."
    artifacts:
      - path: "src/audit/mod.rs"
        issue: "UTF-8 decoding precedes structural parsing and comment handling."
      - path: "src/audit/ssh.rs"
        issue: "The structural parser receives a string only after full-file decoding."
    missing:
      - "Preserve free-text comment compatibility through the host entry point while continuing strict checks on structural key fields."
      - "Cover the acceptance case with an independent OpenSSH control."
  - truth: "Repository doctor audits both filesystem executable bits and Git index modes for all hook templates."
    status: failed
    reason: "The doctor loop can omit the index observation and the index parser omits merge stage. The hooks-path report can also accept a different effective path."
    artifacts:
      - path: "src/audit/mod.rs"
        issue: "Disk diagnostics short-circuit Git index status, merge stage is discarded, and the configured hooks path is trimmed."
    missing:
      - "Observe both disk and index for every supported hook and retain the highest applicable severity."
      - "Require a resolved index entry for a passing tracked hook and apply Git's effective hooks-path semantics."
  - truth: "All CLI invocations return 0 on clean success, 1 on warning or drift, and 2 on critical security or system failure."
    status: failed
    reason: "A skipped hook-index check can downgrade a required operational failure. Valid global signing configuration can be reported as Critical. Local PR mode can return success after a direct template update."
    artifacts:
      - path: "src/audit/mod.rs"
        issue: "The global signing checks bypass Git include expansion and boolean parsing, and some hook states omit the index check."
      - path: "src/main.rs"
        issue: "The local-template push path has no PR dispatch or precondition."
    missing:
      - "Keep critical Git read failures visible in doctor and use effective, typed Git signing settings."
      - "Require a valid proposal target before accepting PR mode."
  - truth: "TypeSafe fails closed below the confidence or margin threshold, scans both texts, and excludes local-only or overridden content."
    status: failed
    reason: "Classification and request reads are independent. The candidate-only approval does not certify the original policy at local publication."
    artifacts:
      - path: "src/main.rs"
        issue: "Eligibility and the request payload do not share an immutable source snapshot."
      - path: "src/sync/mod.rs"
        issue: "Automatic approval is scoped to the candidate digest."
      - path: "src/sync/staging.rs"
        issue: "The local replacement has no original-content precondition."
    missing:
      - "Apply eligibility, transformation, and scanning to a consistent original and candidate snapshot."
      - "Carry both identities in automatic approval and enforce the original-version precondition through local publication."
      - "Establish full request-time CLI evidence through an approved inert verification method."
  - truth: "PR mode creates only a proposal and suppresses the direct-publication notice."
    status: failed
    reason: "The proposal branch is reachable only with a remote cache, but local-template mode can update the shared template and suppress the publication notice."
    artifacts:
      - path: "src/main.rs"
        issue: "PR-specific notice and publication flow diverge in local-template mode."
    missing:
      - "Enforce proposal-mode semantics before updating shared templates and verify the distinction through the CLI."
behavior_unverified_items:
  - truth: "The CLI preserves the intended exit status, stderr, target state and ordinary-file behavior when agent rules are edited, deleted or overridden while the request is pending."
    test: "Review approved inert concurrent-state evidence through the ordinary CLI boundary."
    expected: "A stale candidate or disallowed deletion or override preserves the target, gives the expected status and diagnostics, and handles other eligible files as specified."
    why_human: "The recorded snapshots and helper-level tests exercise decisions in isolation. The CLI test supplies only the unchanged positive control."
---

# Phase 3 Doctor & CLI Hardening Verification Report

- **Status** `gaps_found`
- **Verified revision** `017f869537c0692d019e9f9cf7af43cfbace7b59`
- **Verified at** 2026-12-10T23:50:04Z
- **Verification mode** Initial. No prior report or accepted override was present.

The phase goal is to make host and repository health diagnostics foolproof with strict parsing, dual permission audits, and standard POSIX exit codes, and make TypeSafe semantic drift checks fail closed.

**24/30 merged must-haves verified.** Five truths failed and one request-time behavior remains unverified. CLI-03 is the only roadmap criterion fully verified. The report groups overlapping plan assertions under their corresponding roadmap criterion or a scoped plan row. The four unmet requirements cannot be deferred against Phase 4's active roadmap criteria.

## Goal Achievement

### Observable Truths

| Source | Truth | Status | Evidence |
| --- | --- | --- | --- |
| Roadmap 1 · CLI-01 | Host doctor verifies OpenSSH public keys against standard ssh-ed25519 wire formats and catches malformed or corrupted keys. | FAILED | Strict wire validation works. The host rejects a valid key when its free-text comment is in a legacy encoding. Changing only the comment encoding left OpenSSH at exit 0 and changed doctor from Pass/0 to Critical/2. [Signer file read](../../../src/audit/mod.rs#L666) |
| Roadmap 2 · CLI-02 | Repository doctor audits both filesystem executable bits and Git index modes for all hook templates. | FAILED | The disk check can skip the index query. The parser also discards the stage field and may report Pass for a single unresolved entry. The effective hooks path check trims significant whitespace. [Hook checks](../../../src/audit/mod.rs#L222) · [Mode parser](../../../src/audit/mod.rs#L286) · [Path check](../../../src/audit/mod.rs#L557) |
| Roadmap 3 · CLI-03 | Repository doctor resolves the project config include canonically from Git's reported config origin and works from subdirectories. | VERIFIED | One bounded rev-parse finds the worktree and admin paths. The local and enabled worktree scopes supply file origins and path bytes. Nested-path controls passed and config bytes were unchanged. The CLI linked-worktree and worktree-only tests passed. [Repo paths](../../../src/audit/mod.rs#L363) · [Include resolution](../../../src/audit/mod.rs#L453) |
| Roadmap 4 · CLI-04 | All CLI invocations return 0 on clean success, 1 on warning or drift, and 2 on critical security or system failure. | FAILED | Recorded exit-table rows pass. A disk warning can suppress a required hook-index failure. Healthy signing setups can be classified as Critical because global lookups ignore includes or require a literal boolean spelling. Local-template PR mode can return success without creating a proposal. [Hook checks](../../../src/audit/mod.rs#L222) · [Signing checks](../../../src/audit/mod.rs#L125) · [Push dispatch](../../../src/main.rs#L1064) |
| Roadmap 5 · SEC-05 | TypeSafe fails closed below the confidence or margin threshold, scans both texts, and excludes local-only or overridden content. | FAILED | The score gate and scans over request bytes are implemented. Eligibility is determined by separate reads from those furnishing the request, and automatic approval records only the proposed bytes. The local replacement path lacks an original-content precondition. [Eligibility and reads](../../../src/main.rs#L1405) · [Approval](../../../src/sync/mod.rs#L160) · [Replacement](../../../src/sync/staging.rs#L183) |
| 03-01.1 | For UTF-8 signer files, the CLI rejects the specified malformed principals, options, times and key wire formats and reports path, line and error kind without key bytes. | VERIFIED | Padded Base64, checked field lengths, matching type and zero trailing bytes feed the Critical report. Parser properties and text/JSON diagnostics tests passed. [Parser](../../../src/audit/ssh.rs#L169) · [Host reporting](../../../src/audit/mod.rs#L666) |
| 03-01.2 | The ordinary UTF-8 signer fixture agrees with OpenSSH and supported non-Ed25519 key wire structures are covered. | VERIFIED | All 53 Ed25519 rows agreed in the offline check. The real Ed25519, RSA and ECDSA key probes have recorded evidence. Unit tests cover the two synthetic security-key formats. [Fixture](../../../tests/fixtures/allowed_signers_rows.txt) · [Key-type tests](../../../src/audit/ssh.rs#L445) |
| 03-01.3 | The host fixture isolates PATH and repository discovery, and a missing or signer-free file remains Critical. | VERIFIED | DoctorHome controls tools and the Git ceiling. Missing, malformed, empty and valid control tests passed. [Host tests](../../../tests/e2e_lifecycle.rs) · [Host reporting](../../../src/audit/mod.rs#L666) |
| 03-02.1 | Doctor text and JSON share the severity mapping, with optional tools informational and diagnostics matching the tested outcome. | VERIFIED | The shared helper prioritizes Critical/Fail over Warning, is order-independent, and returns 0 on empty/Info/Pass reports. JSON handles serialization errors explicitly. Named host and severity tests passed. [Exit helpers and dispatch](../../../src/main.rs#L36) |
| 03-02.2 | Sync status reports drift through exit 1 with its count and clean state through exit 0, retaining exit 2 for scan or state failures. | VERIFIED | The exhaustive status match handles managed drift and counts rendered results. Rebaselined tests assert status text through the helper. Status, README and exit-table checks passed. [Status mapping](../../../src/main.rs#L50) · [Status dispatch](../../../src/main.rs#L808) |
| 03-03.1 | Doctor uses the discovered top level for each audit and diagnoses repository and Git lookup failures. | VERIFIED | Discovery outside a repository fails with the Git diagnostic. Bounded config queries preserve output and distinguish unset from failures. Include, hook-path and state error tests passed. [Discovery](../../../src/audit/mod.rs#L189) · [Git value helper](../../../src/audit/mod.rs#L428) |
| 03-03.2 | Doctor reads local and enabled worktree include origins, accepts the intended root or main-worktree target, and leaves the config unchanged. | VERIFIED | Positive and negative targets are compared as canonical files. Ordinary nested and linked-worktree controls passed. [Include checks](../../../src/audit/mod.rs#L506) |
| 03-04.1 | For regular nonempty hooks with a resolved or empty index, disk and index mismatches report the corresponding remedies. | VERIFIED | The matrix covers untracked, 100755, 100644, unexpected mode and combined mismatch. The Unix CLI fixture checks clean exit 0 and permissions warning exit 1. [Mode verdict](../../../src/audit/mod.rs#L312) |
| 03-04.2 | A non-not-found metadata error is Fail and the output contains one ordered report per hook. | VERIFIED | Permission metadata uses the Unix execute mask. Missing and empty files have their own Warning text. The metadata-error and report-order tests passed. [Disk check and loop](../../../src/audit/mod.rs#L222) |
| 03-05.1 | Benign approval requires valid scores, agreement, both confidence checks and the top-two margin. | VERIFIED | The acceptance and refusal rows exercise 0.85 and 0.20 boundaries, malformed confidence, exact choice keys, finite values, probability sum and score disagreement. [Semantic gate](../../../src/semantic/mod.rs#L63) |
| 03-05.2 | Invalid or unavailable verdicts withhold the ordinary edit and explicit force remains advisory. | VERIFIED | Named CLI rows check an ordinary clean control, low-confidence or inconsistent verdicts, timeout, output diagnostic, candidate preservation, and explicit force. Policy shift without force stops the push. [Verdict handling](../../../src/main.rs#L1597) |
| 03-05.3 | TypeSafe transport is bounded and diagnostic output omits response content and credentials. | VERIFIED | The production invocation uses a fixed endpoint, disabled curl defaults, stdin credentials and payload, environment removal, explicit deadlines, and a separate HTTP status parser. Recorded tests exercise the input and failure mapping. [Transport](../../../src/semantic/mod.rs#L257) |
| 03-06.1 | Both original representations and the exact changed request texts are secret-scanned with the publish-relative path. | VERIFIED | The request receives only the parameterized pair scanned in the same function. Local findings yield exit 1 and upstream findings withhold the request, with an ordinary positive control. The unresolved eligibility check is covered by Roadmap 5. [Request boundary](../../../src/main.rs#L1556) |
| 03-06.2 | Stable overrides, local-only paths, template logic, upstream-only changes, absence of a key and deletion skip transport in the tested cases. | VERIFIED | The request has one fixed agent-rule path and checks its eligibility. The counting fixtures assert zero calls and a matching local-edit control asserts one. [Eligibility](../../../src/main.rs#L1351) · [Fixture](../../../tests/e2e_lifecycle.rs#L6406) |
| 03-06.3 | The stable deletion, unreadable, non-UTF-8, symlink, policy-shift and missing-key cases follow the planned refusal and explicit-force rules. | VERIFIED | Named cases check exit, content, diagnostic and request count as applicable. Publication diagnostics derive from the push result and use one configured/keyless path. PR handling has a distinct failure below. [Read and outcome handling](../../../src/main.rs#L1491) |
| 03-06.4 | PR mode creates only a proposal and suppresses the direct-publication notice. | FAILED | The PR dispatch requires a remote cache, while local-template mode already applies changes and persists state. The remote-only test cannot exercise that branch. [Remote condition](../../../src/main.rs#L1217) · [Notice gate](../../../src/main.rs#L1288) |
| 03-07.1 | The exit-contract table checks the reachable set, outcomes, diagnostics and README example, and process exits use named constants or the doctor result. | VERIFIED | The e2e table and README example passed. The source inspection found no direct numeric process exit. The tested rows establish the table's contract within their fixture coverage. [Exit test](../../../tests/e2e_lifecycle.rs#L471) · [README](../../../README.md#L43) |
| 03-07.2 | Scoped mutation and coverage artifacts exist and the phase regression and lint gates pass. | VERIFIED | Five saved mutation summaries record zero missed mutants and one isolated SSH timeout. LLVM coverage measures the unit binary. The parent regression run and current review record full Linux test and lint results. The sync scope used the substitution documented below. [Plan](03-07-PLAN.md) · [Review](03-REVIEW.md) |
| 03-08.1 | The stable request uses the same candidate transformation as staging, preserves the upstream line-ending style and withholds requests for unparameterizable roots. | VERIFIED | Tests inspect home/XDG placeholders and exact approved bytes, exercise a local bare-remote CRLF case, and count zero requests on invalid roots with and without force. [Transformation](../../../src/sync/mod.rs#L1725) · [CLI fixture](../../../tests/e2e_lifecycle.rs#L6198) |
| 03-08.2 | The staging predicate accepts an approved candidate digest only for matching bytes, while deletion requires force and overridden status remains ineligible. | VERIFIED | Inert digest and status controls passed, and the unchanged CLI case stages the evaluated candidate. This evidence covers the proposed-content predicate. The missing original-content approval precondition is covered by Roadmap 5. [Approval type](../../../src/sync/mod.rs#L160) · [Staging check](../../../src/sync/mod.rs#L1893) |
| 03-08.3 | The CLI preserves the intended exit status, stderr, target state and ordinary-file behavior when agent rules are edited, deleted or overridden while the request is pending. | PRESENT_BEHAVIOR_UNVERIFIED | Inert independent snapshot and status tests exercise the decision predicates. The CLI test named for binding checks the unchanged positive case only. [CLI fixture](../../../tests/e2e_lifecycle.rs#L6198) · [Substitutions](03-08-SUMMARY.md#approved-verification-substitutions) |
| 03-09.1 | Doctor rejects unsupported formats and init propagates failed registration, chmod and Git query steps to exit 2. | VERIFIED | Clap allows only text and json. The Git helpers retain failed status and output, and the test removes each injected fault as a control. [Doctor arguments](../../../src/cli/mod.rs#L48) · [Init helpers](../../../src/main.rs#L2205) |
| 03-09.2 | Init keeps existing include values, skips absent hooks, and only chmods scripts it creates. | VERIFIED | The tests cover normal repository layout, discarded Git output paths, and partial templates. Effective registration in unusual Git layouts is a separate review finding. [Init registration](../../../src/main.rs#L2151) · [Script permissions](../../../src/main.rs#L2234) |
| 03-10.1 | A push with changes to record returns exit 2 on state save failure, and a no-op push skips the state save. | VERIFIED | Named read-only-state tests check the neutral failure line and the no-op success case. [Push save guard](../../../src/main.rs#L1228) |
| 03-10.2 | Init returns exit 2 on a required read or missing-file comparison failure and skips truly absent files. | VERIFIED | The read and scan regressions include controls after the fault is removed. The comparison failure occurs after prior state/config writes, as noted under WR-01. [Init failure path](../../../src/main.rs#L615) |

### Required Artifacts

The GSD artifact query passed 28 assertions across ten plans. The structural results below describe the files and their reachable code paths. The behavioral exceptions are recorded in the truth table.

| Artifact | Status | Evidence |
| --- | --- | --- |
| `Cargo.toml` and `Cargo.lock` | Present and wired | The locked Base64 dependency is used by the SSH parser. |
| `src/audit/ssh.rs` | Present and wired | The host audit uses the checked parser and consumes its diagnostics. |
| `src/audit/mod.rs` | Present and wired with behavioral gaps | The main doctor branch uses its host and repo reports. |
| `src/cli/mod.rs` and `src/main.rs` | Present and wired with behavioral gaps | Clap dispatches doctor, init and sync to the implemented command paths. |
| `src/sanitizer/mod.rs` and `src/semantic/mod.rs` | Present and wired with a caller-side gap | The push path applies scan and transport guards before requesting a verdict. |
| `src/sync/mod.rs` | Present and wired with a behavioral gap | The engine consumes agent-rule authority before staging. |
| `tests/e2e_lifecycle.rs` and `tests/fixtures/allowed_signers_rows.txt` | Present and wired with partial coverage | Cargo registers the integration tests. The parser test reads the fixture directly. |
| `README.md` | Present and exercised | The executable shell example is asserted by `test_readme_status_example`. |

### Key Link Verification

All 15 GSD pattern assertions passed. Source tracing found these additional conditions on the paths.

| From | To | Status | Evidence |
| --- | --- | --- | --- |
| Doctor dispatch | Audit reports and exit severity | Wired | Both text and JSON consume the same `CheckStatus` reports. [Main](../../../src/main.rs#L36) |
| Host audit | SSH signer file and parsing | Wired with behavioral gap | The full-file decode precedes the free-text handling. [Audit](../../../src/audit/mod.rs#L666) |
| Repo audit | Git root, include and index queries | Partially wired | Include queries use Git's actual config origins. Hook-index queries depend on the disk result. [Audit](../../../src/audit/mod.rs#L222) |
| CLI init and push | Bounded Git commands and persisted state | Wired with behavioral gaps | Failed executed steps propagate. CLI semantics still have the preconditions described under CLI-04. [Main](../../../src/main.rs#L1064) |
| Push | Classification, sanitizer and TypeSafe | Partially wired | The exact request strings feed the scan and transport. Their eligibility comes from separate reads. [Main](../../../src/main.rs#L1405) |
| TypeSafe authorization | Local staging and remote push | Partially wired | Staging compares candidate digest. Original policy identity is absent from the local authority. Remote fetch/head checks remain in place. [Sync](../../../src/sync/mod.rs#L160) |
| Fixture and named CLI tests | Source and CLI entry point | Wired | Named tests run through the built CLI or call pure functions. Some assertions cover only stable snapshots. [Integration tests](../../../tests/e2e_lifecycle.rs) |

### Data-Flow Trace

| Output | Production source | Status |
| --- | --- | --- |
| Signer diagnostic and severity | Effective global signer path, selected file, checked parse count and line issues | Real data flows. The file decode can reject valid comments. |
| Repo include audit | Git rev-parse paths and NUL-delimited config origins, with canonical filesystem comparison | Real data flows through the bounded Git commands. |
| Hook audit | Filesystem metadata and Git index rows at the discovered repository root | The disk-result branch can omit index data and the parser drops stage. |
| Sync status and exit | Scanned project state feeds the status renderer and attention count | Real data flows through the exhaustive status mapping. |
| TypeSafe verdict and authorization | Locally read and parameterized strings feed the scan and choice request. The parsed response feeds the score gate and candidate digest. | Real data flows through the verified score path. Eligibility, original policy and eventual local replacement do not share a single enforced snapshot. |

## Behavioral Spot-Checks

| Check | Evidence | Result |
| --- | --- | --- |
| Regression at the verified source revision | The parent used GSD `normalize-test-command 'cargo test' --cwd . --raw` and `run-with-timeout` to run the normalized command. | Exit 0. 542 unit and 146 integration tests passed, with one preexisting ignored corpus generator. |
| Named acceptance controls | The regression included the signer tests, `test_doctor_include_passes_in_linked_worktree`, `test_doctor_worktree_only_include`, `test_exit_contract_table`, `test_typesafe_low_confidence_fails_closed` and `test_typesafe_authorisation_is_bound_to_the_evaluated_bytes`. | The named tests passed. The binding test asserts one unchanged positive request. |
| Host signer compatibility | Offline `ssh-keygen -Y match-principals` and `ude doctor --host --format json` on synthetic public-key fixtures. Only the comment encoding varied for the added control. | 53 fixture rows agreed. OpenSSH accepted both comment encodings. Doctor reported Pass/0 for the UTF-8 comment and Critical/2 for the legacy-encoded comment. |
| Nested repo include | `ude doctor --repo <nested> --format json` against ordinary temporary Git config with each include form. | Relative correct target Pass, wrong target Warning, absolute correct target Pass. Git config bytes stayed identical through each audit. |
| Formatting and dependency usage | `cargo fmt --check` and `cargo machete` in this worktree. The independent review also recorded offline Clippy and the pinned dependency audit at the reviewed revision. | Exit 0 for formatting and dependency usage. Review recorded Clippy and dependency audit passes. [Review](03-REVIEW.md) |
| TDD gate | Parent's GSD gate result. | Nine TDD plans checked, zero violations. |

### Probe Execution

No `scripts/*/tests/probe-*.sh` files were declared or found. The plans specify inline checks.

| Probe | Result | Status |
| --- | --- | --- |
| 03-01 OpenSSH row agreement | Executed the row comparison with a synthetic Ed25519 public key and the existing production binary. `rows-probe-ok 53`. | PASS |
| 03-01 generated-key variants | The phase's recorded probe covers real Ed25519, RSA 3072 and three ECDSA sizes. This verifier reran the public-key row comparison only. | Prior evidence |
| 03-05 recorded TypeSafe answer | Ran the exact plan command on `03-TYPESAFE-LIVE.md` with its built-in negative control. `live-answer-ok`, exit 0. | PASS |

The local binary used for the probes predates the final two commits. Those commits add tests and planning notes, and the intervening Rust diff changes only tests. No credentialed request was made.

## Requirements Coverage

| Requirement | Plans | Status | Evidence |
| --- | --- | --- | --- |
| CLI-01 | 03-01, 03-07 | BLOCKED | Strict key-body validation exists. The host still rejects some valid free-text comments. |
| CLI-02 | 03-04, 03-07 | BLOCKED | Index checks can be skipped and individual unresolved stages can pass. |
| CLI-03 | 03-03, 03-07 | SATISFIED | Canonical Git-origin resolution passed nested, wrong-target, absolute and linked-worktree checks. |
| CLI-04 | 03-02, 03-07, 03-09, 03-10 | BLOCKED | Exit mapping works on tested rows. Hook, signing and local PR behavior break the wider contract. |
| SEC-05 | 03-05, 03-06, 03-07, 03-08 | BLOCKED | The score gate passes. Eligibility and original-policy approval are not bound across the full path. |

All five roadmap IDs are mapped to plan frontmatter. The GSD decision-coverage query found 21 of 21 trackable decisions represented. That gate checks traceability and leaves behavioral verdicts to this report.

### Prohibitions

| Plan | Contract and evidence | Result |
| --- | --- | --- |
| 03-01 | Key bytes stay out of diagnostics. Specified invalid wire shapes do not pass. Independent fixture and secrecy controls exercise each contract. | Verified in the covered cases |
| 03-02 | Warning, Fail, Critical and actionable sync drift cannot return 0 when reported. Unit and CLI checks cover the shared severity mapper. | Verified for reported outcomes |
| 03-03 | Doctor does not write repository state. The paired include probe preserved config bytes, and source queries are read-only. | Verified |
| 03-04 | A failed hook index read must surface as Fail. The failure fixture covers the path after regular-file checks. Other disk findings can suppress the lookup. | Failed as an unconditional contract |
| 03-05 | Unknown response strings, response body and API key stay out of messages, and unverifiable scores cannot authorize publication. Named transport and verdict cases passed. | Verified in the covered cases |
| 03-06 | Requests may contain only scanned, eligible text. The scan covers exact request bytes, but the eligibility checks refer to earlier observations. | Failed |
| 03-07 | Exit-code expectation changes require a recorded decision. Mutation scope must retain guards. The status change traces to D-05. Five recorded scopes used the specified regexes, with one sync test substitution. | Verified in artifacts |
| 03-08 | An approved edit must match the evaluated candidate, and outbound text must be parameterized. Inert digest checks and fixed request fixtures pass. Request-time CLI evidence remains open. | Flagged for request-time verification |
| 03-09 | Unsupported doctor formats and failed required init steps cannot exit 0. Named tests exercise those errors. Effective init registration has a separate topology limitation. | Verified for tested executed failures |
| 03-10 | A required init/push step failure cannot return 0 or claim unsupported publication. The named save/read/scan controls pass. | Verified for tested executed failures |

## Review Disposition and Anti-Patterns

All 13 findings are open in the current review-disposition artifact. This report assesses their effect on Phase 03 and records no acceptance decision. [Disposition](03-REVIEW-DISPOSITION.md)

| Finding | Assessment and evidence |
| --- | --- |
| CR-01 | **Blocker, SEC-05.** The status/logic observations and request bytes are independent. Agent-rule authority stores the proposed digest alone, and local replacement has no original-policy guard. Source evidence establishes both missing links. [Approval call](../../../src/main.rs#L1405) · [Authority](../../../src/sync/mod.rs#L160) · [Local replacement](../../../src/sync/staging.rs#L183) |
| CR-02 | **Open existing behavior.** The base already stages whole hook files when it updates their mode. Phase 03 made Git step errors visible. The plan did not require staged-content preservation. The independent review observed the index behavior with a Git control. Phase 4's backup criterion concerns file contents, and it does not explicitly cover staged index entries. [Init hook loop](../../../src/main.rs#L422) · [Review](03-REVIEW.md) |
| CR-03 | **Blocker, 03-06 and CLI-04.** The underlying local push route predates Phase 03, but the new phase truth promises proposal-only behavior under `--pr`. Local mode can change the template and then suppress the direct-publication notice. [Push dispatch](../../../src/main.rs#L1064) · [Notice](../../../src/main.rs#L1288) |
| CR-04 | **Blocker, CLI-02.** The stage field is discarded and the verdict treats a one-row result as resolved. [Index parser](../../../src/audit/mod.rs#L286) |
| CR-05 | **Blocker, CLI-02 and CLI-04.** A disk diagnostic can bypass the index query and produce Warning despite an independently failing Git read. [Hook loop](../../../src/audit/mod.rs#L222) |
| CR-06 | **Supports the CLI-02 blocker.** Trimming the configured path can report the desired hook directory as effective when Git uses a different path. The trimming behavior existed in the base. [Hooks path](../../../src/audit/mod.rs#L557) |
| CR-07 | **Supports the CLI-04 blocker.** The global signing queries and literal boolean comparison existed in the base. They conflict with the current clean-success outcome for a valid host. The independent review confirmed the included-config lookup behavior. [Global signing checks](../../../src/audit/mod.rs#L125) · [Review](03-REVIEW.md) |
| CR-08 | **Open init topology gap.** Origin-relative include registration predates this phase. Phase 03's CLI-03 contract covers doctor, and 03-09 verifies the actual Git command result in an ordinary repository. The current success path supplies no evidence that the template becomes effective in separate Git directories or every linked-worktree layout. The context scopes CLI-03 to the doctor half of the repository-layout work. [Init helper](../../../src/main.rs#L2151) · [Context](03-CONTEXT.md) |
| CR-09 | **Blocker, CLI-01.** Whole-file UTF-8 decoding precedes comment parsing. The verifier's input-pair control establishes the discrepancy with OpenSSH. [Host file read](../../../src/audit/mod.rs#L666) |
| WR-01 | **Warning.** The missing-file comparison propagates exit 2 after earlier state and Git writes. The plan checks the exit and retry. It does not guarantee init is transactional. [Order of init steps](../../../src/main.rs#L615) |
| WR-02 | **Warning.** The loopback fixture's accept can wait indefinitely and its curl invocation can inherit config. Production has distinct bounded transport. [Test](../../../src/semantic/mod.rs#L647) · [Production](../../../src/semantic/mod.rs#L257) |
| WR-03 | **Warning.** Status and push hints describe force as mandatory on agent-rule edits, although valid TypeSafe authorization can suffice. [Status hint](../../../src/main.rs#L1665) |
| WR-04 | **Info.** The outbound UTF-8 failure branch is redundant for the current string inputs and string transformations. [Conversion call](../../../src/main.rs#L1452) |

No newly introduced unresolved debt markers or stub-only implementations were found in the phase source diff. `git diff --check` passed. Empty initial collections in the changed paths are populated by real Git queries, file reads and scan results.

### Test Quality Audit

| Evidence | Assertion strength | Limit |
| --- | --- | --- |
| SSH unit, property and host CLI tests | Values, byte structure, independent OpenSSH results, exit and redaction | The committed fixture uses UTF-8. The added offline control exposed a signer-file encoding gap. |
| Repo and hook tests | Paths, two permission observations on regular files, Git faults and process exits | Tests exercise individual disk and index faults. The combined case and one unresolved index stage lack a passing acceptance check. |
| Exit-contract table | Result, expected stderr and independent reachable-set assertion | The tested rows exclude the conjunctions and input variants identified above. |
| TypeSafe score, request and publication tests | Correlated input and verdict values, request counts, candidate parity and persisted bytes | The snapshots do not exercise request-time changes through the CLI. |
| Git and I/O fault controls | Fault removal changes exit 2 to the intended success outcome | The missing-files init test does not assert atomic rollback. |

No requirement relies on a disabled test. The existing ignored Gitleaks corpus generator predates Phase 03. Signer fixture expectations come from OpenSSH. The TypeSafe cases use independent canned verdict or digest controls. The coverage and mutation records cannot verify the behavior exercised only by the omitted concurrent fixture.

## Security Audit Reconciliation

The ASVS 1 auditor found source controls for 36 registered threats. After independent review, the audit artifact records 33 closed, three open and one blocking. The blocking threat is T-03-24, and the two below-threshold entries are T-03-09 and T-03-10. Controls for verdict thresholds and exact request-byte scanning exist. The plan register and counting fixtures leave an eligibility-to-request consistency gap and the missing original-policy precondition. These directly affect SEC-05 regardless of the scope of registered tests. [Security audit](03-SECURITY.md) · [Review](03-REVIEW.md)

## Human Verification Required

The verifier has no recorded operator acceptance for the 03-08 behavioral evidence gap. The inert substitutes establish digest and publication-status predicates under separately supplied snapshots. Request-time CLI edit, deletion and override outcomes, including exit, stderr, target preservation and treatment of other files, remain unverified. Native Windows runtime behavior and hardware-backed signing were also unverified. The Linux result and Windows compilation evidence have separate scopes. [Validation](03-VALIDATION.md) · [03-08 substitutions](03-08-SUMMARY.md#approved-verification-substitutions) · [Windows notes](../../WINDOWS.md)

## Gaps Summary

CLI-01, CLI-02, CLI-04 and SEC-05 remain blocked. The required fixes are tracked in the frontmatter. The preexisting worktree-init and staged-index review findings remain open for disposition. No later active phase explicitly covers the blocking requirements. This report records no UAT approval or review override.

_Verifier gsd-verifier_
