---
phase: 03-doctor-cli-hardening
verified: 2026-12-12T19:32:40Z
status: passed
score: 46/47 must-haves verified
behavior_unverified: 1
overrides_applied: 0
verified_revision: 2b4f3be377a4cc0c5d865360315edfa7aece644e
covered_files:
  - ".config/nextest.toml"
  - ".planning/REQUIREMENTS.md"
  - ".planning/ROADMAP.md"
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
  - ".planning/phases/03-doctor-cli-hardening/03-11-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-11-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-12-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-12-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-13-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-13-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-14-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-14-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-15-PLAN.md"
  - ".planning/phases/03-doctor-cli-hardening/03-15-SUMMARY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-CONTEXT.md"
  - ".planning/phases/03-doctor-cli-hardening/03-REVIEW-DISPOSITION.md"
  - ".planning/phases/03-doctor-cli-hardening/03-REVIEW.md"
  - ".planning/phases/03-doctor-cli-hardening/03-SECURITY.md"
  - ".planning/phases/03-doctor-cli-hardening/03-UAT.md"
  - ".planning/phases/03-doctor-cli-hardening/03-VALIDATION.md"
  - "Cargo.lock"
  - "Cargo.toml"
  - "README.md"
  - "deny.toml"
  - "mise.toml"
  - "src/audit/mod.rs"
  - "src/audit/ssh.rs"
  - "src/cli/mod.rs"
  - "src/main.rs"
  - "src/manifest/mod.rs"
  - "src/process.rs"
  - "src/sanitizer/mod.rs"
  - "src/semantic/mod.rs"
  - "src/sync/mod.rs"
  - "src/sync/staging.rs"
  - "src/sync/state.rs"
  - "src/template/mod.rs"
  - "tests/e2e_lifecycle.rs"
  - "tests/fixtures/allowed_signers_rows.txt"
covered_digest: "v4:sha256:a1d4f26bbedaaa600f1e2451551f8413abb442c61e64cf837b5bdd5eccdb0875"
decision_coverage:
  honored: 21
  total: 21
  not_honored: []
re_verification:
  previous_status: gaps_found
  previous_score: 24/30
  previous_revision: 017f869537c0692d019e9f9cf7af43cfbace7b59
  gaps_closed:
    - "CLI-01 opaque signer comments and continued strict key validation"
    - "CLI-02 dual hook observations, resolved index stage and effective Git path"
    - "CLI-04 highest severity, effective included signing settings and local proposal refusal"
    - "SEC-05 coherent classification and request snapshots with original/candidate approval binding"
    - "Proposal-only routing and direct-publication diagnostics under --pr"
  gaps_remaining: []
  regressions: []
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
    - "Doctor accepts a structurally valid signer whose free-text comment contains non-UTF-8 bytes."
    - "Malformed signer structure remains Critical with the file and line number and without key material."
    - "Valid included global Git signing settings pass, and disabled, invalid, unset and failed queries do not pass."
    - "Each supported hook report reflects both the disk and Git index observations, including actionable diagnostics and the highest severity."
    - "A tracked regular executable hook passes only with a single resolved executable index entry, and an executable untracked hook can pass."
    - "The hooks setting passes when Git selects the intended project hook directory and warns on a different effective path."
    - "An unconfigured proposal target yields exit 2 before a TypeSafe request, template change or ancestor-state save, including under --force."
    - "An ordinary push without a remote keeps its local-template behavior."
    - "With a configured remote, proposal mode follows its existing proposal branch and keeps the canonical branch and local ancestor state intact."
    - "TypeSafe only receives text built from the same immutable agent-rule snapshots used for classification, template and path gates, transformation and raw and outbound byte scans."
    - "Automated approval is tied to both the raw upstream original and the local candidate, including the exact prepared candidate bytes used to stage a replacement."
    - "A detected stale original, candidate edit, deletion or newly present override leaves the agent template and ancestor unchanged, reports a skip and allows unrelated eligible files to continue under the established invariants."
    - "If every candidate is skipped, local push leaves the existing ledger byte-for-byte intact and returns 1 with the stale-path diagnostic."
    - "A configured remote still publishes only the validated result over the verified fetched base under the existing branch and confirmation gates."
    - "Local UDE pushes sharing one canonical template root serialize with a bounded kernel advisory lock before agent classification and through template replacement and ancestor bookkeeping."
    - "An ambiguous agent override observation yields no TypeSafe request, and the same fallible observation protects the publication decision."
    - "Git index descendants of a hook-named directory cannot be mistaken for an exact hook entry or make a structurally valid index response fail."
behavior_unverified_items:
  - truth: "The CLI preserves the intended exit status, stderr, target state and ordinary-file behavior when agent rules are edited, deleted or overridden while the request is pending."
    test: "Review approved inert evidence for the pending-request CLI edit, deletion and override cases by a writer outside the UDE local push lock, or record an operator decision limiting the supported coordination contract."
    expected: "A detected stale edit, deletion or override leaves the agent template and ancestor unchanged, emits the applicable exit and diagnostic, and preserves ordinary-file behavior. Any narrower accepted coordination scope is recorded explicitly."
    why_human: "The tests exercise independent snapshots, final applicability, ledger outcomes and cooperating writers. The final observation and filesystem rename are separate, and the end-to-end timing cases for external noncooperating writers were not exercised."
human_verification:
  - test: "Review approved inert evidence for the pending-request CLI edit, deletion and override cases by a writer outside the UDE local push lock, or record an operator decision limiting the supported coordination contract."
    expected: "A detected stale edit, deletion or override leaves the agent template and ancestor unchanged, emits the applicable exit and diagnostic, and preserves ordinary-file behavior. Any narrower accepted coordination scope is recorded explicitly."
    why_human: "The tests exercise independent snapshots, final applicability, ledger outcomes and cooperating writers. The final observation and filesystem rename are separate, and the end-to-end timing cases for external noncooperating writers were not exercised."
---

# Phase 3 Doctor & CLI Hardening Verification Report

## Verification at `2b4f3be`

GSD resumed at the gates with all 15 plans summarized and the roadmap already marked complete. All 42 artifact entries matched. The TDD checkpoint passed all 14 applicable plans, and the decision check accounted for all 21 tracked decisions. The ASVS L1 security register retains zero blocking threats. The defensive review covered the current CLI dispatch, template context and publication preparation changes. The existing review disposition ledger remains the record of historical findings.

| Requirement | Current implementation and evidence |
|---|---|
| CLI-01 | Host doctor still passes signer bytes to the strict parser. The valid opaque-comment and malformed-structure CLI controls ran, including the comparison against local OpenSSH. |
| CLI-02 | Doctor still combines the filesystem and Git-index observations. The compound disk/index, exact stage-zero and effective hooks-path tests ran. |
| CLI-03 | Doctor still resolves the include using Git-reported origins and paths. The nested and linked-worktree controls ran. |
| CLI-04 | The exit contract and refusal-before-side-effects controls ran through the CLI. The prior chmod failure fixture name no longer registers after the init refactor. The current init path propagates file-mode errors, and the active suite covers Git step failures and restored hook executability. |
| SEC-05 | The configured confidence and margin checks, HTTP status gate and eligibility controls remain in the request path. Request preparation checks the captured texts before transport, and approval binds the original, local and prepared versions. The loopback and stub controls, snapshot checks and cooperating-lock lifecycle test ran. |

The prior-phase regression gate reused the complete Linux run `2d712a40-7e7d-4c86-91f7-319b3395b20d`. It exited 0 with 789 passes and one ignored test. Formatting, Clippy, cargo-machete and the pinned offline dependency-policy check exited 0. Logs, JUnit coverage and exit records are under `target/reverify-01-03-2b4f3be/`. The current results cover Linux. Prior Windows compilation, live TypeSafe evidence and mutation results retain their original revision scope.

The phase remains **passed within the accepted coordination scope**, with 46 of 47 must-haves supported. The Nyquist map retains its two partial rows for the same external-writer scenario. The completed [03-UAT.md](03-UAT.md) records the operator's acceptance of coordination among cooperating UDE pushes sharing a canonical template root. Concurrent writers outside that lock remain unverified and tracked in [issue #12](https://github.com/denniyahhco/universal-dev-env/issues/12).

## Historical verification at `fc68a3a`

The following evidence and review dispositions record the earlier Phase 03 report.

- **Status** Accepted scope. The technical evidence still covers 46 of 47 checks.
- **Verified revision** `fc68a3a21fcc10c9be4d9af4af8dac66d036bbd7`
- **Verified at** 2026-12-11T12:05:45Z
- **Verification mode** Re-verification after Plans 03-11 through 03-15

The phase goal is to make host and repository health diagnostics foolproof with strict parsing, dual permission audits, and standard POSIX exit codes, and make TypeSafe semantic drift checks fail closed.

The five previously failed truths now have source and test evidence. **46/47 merged must-haves verified**, with one external-writer behavior still unverified. The prior report at `017f869` scored 24/30. This report adds the 17 truths from Plans 03-11 through 03-15 and retains the original pending-request CLI checkpoint.

## Goal Achievement

### Observable Truths

| Source | Truth | Status | Evidence |
| --- | --- | --- | --- |
| Roadmap 1 · CLI-01 | Host doctor verifies OpenSSH public keys against standard ssh-ed25519 wire formats and catches malformed or corrupted keys. | VERIFIED | Host passes raw bytes to a strict structural parser. The paired OpenSSH control accepts both free-text byte representations and the malformed structure still reports Critical without disclosure. [Host read](../../../src/audit/mod.rs#L752) · [Parser](../../../src/audit/ssh.rs#L181) · [CLI control](../../../tests/e2e_lifecycle.rs#L1086) |
| Roadmap 2 · CLI-02 | Repository doctor audits both filesystem executable bits and Git index modes for all hook templates. | VERIFIED | One report includes both observations at the highest severity. Exact Git entries preserve mode and stage. The effective path report uses Git's own hook path and compares against the intended directory. [Hook loop](../../../src/audit/mod.rs#L208) · [Index parser](../../../src/audit/mod.rs#L290) · [Path check](../../../src/audit/mod.rs#L609) |
| Roadmap 3 · CLI-03 | Repository doctor resolves the project config include canonically from Git's reported config origin and works from subdirectories. | VERIFIED | One bounded rev-parse discovers the worktree and admin paths. The local and enabled worktree scopes supply include origins and preserve path bytes. Nested, linked-worktree and worktree-only tests passed at this revision. [Repo paths](../../../src/audit/mod.rs#L415) · [Include check](../../../src/audit/mod.rs#L558) |
| Roadmap 4 · CLI-04 | All CLI invocations return 0 on clean success, 1 on warning or drift, and 2 on critical security or system failure. | VERIFIED | The normal CLI exit table passed. Included Git signing values and typed booleans now determine the host verdict. Compound hook failures retain exit 2. Proposal mode with no resolved remote exits 2 before opening templates or evaluating rules. [Exit mapping](../../../src/main.rs#L36) · [Signing queries](../../../src/audit/mod.rs#L709) · [Push precondition](../../../src/main.rs#L1068) |
| Roadmap 5 · SEC-05 | TypeSafe fails closed below the confidence or margin threshold, scans both texts, and excludes local-only or overridden content. | VERIFIED | Threshold and request-scan controls still pass. Classification, transformation and request scans use one captured pair. Approval binds both raw versions and the prepared candidate, and publication checks the identities before replacement or against the fetched Git base. The external-writer checkpoint below preserves the timing limit. [Request preparation](../../../src/main.rs#L1543) · [Approval](../../../src/sync/mod.rs#L359) · [Replacement check](../../../src/sync/staging.rs#L265) · [Fetched original](../../../src/sync/mod.rs#L3612) |
| 03-01.1 | For UTF-8 signer files, the CLI rejects the specified malformed principals, options, times and key wire formats and reports path, line and error kind without key bytes. | VERIFIED | The UTF-8 structural fields still require strict Base64 and wire parsing. Tests cover wrong type, incorrect length, invalid options, trailing wire bytes, and key-free error messages. [Signer parser](../../../src/audit/ssh.rs#L181) · [Doctor mapping](../../../src/audit/mod.rs#L752) |
| 03-01.2 | The ordinary UTF-8 signer fixture agrees with OpenSSH and supported non-Ed25519 key wire structures are covered. | VERIFIED | The existing 53 fixture rows still pass the unit test. The prior OpenSSH row comparison and generated-key checks are historical evidence. The refreshed CLI test compared opaque and ASCII comments against OpenSSH. [Fixture](../../../tests/fixtures/allowed_signers_rows.txt) · [OpenSSH control](../../../tests/e2e_lifecycle.rs#L1086) |
| 03-01.3 | The host fixture isolates PATH and repository discovery, and a missing or signer-free file remains Critical. | VERIFIED | DoctorHome isolates PATH and the Git ceiling. The current suite includes missing, malformed, empty and valid signer controls. [Host fixtures](../../../tests/e2e_lifecycle.rs#L1086) · [Host check](../../../src/audit/mod.rs#L752) |
| 03-02.1 | Doctor text and JSON share the severity mapping, with optional tools informational and diagnostics matching the tested outcome. | VERIFIED | The shared helper retains Critical/Fail priority and the text and JSON tests pass. Optional tools remain informational and serialization errors propagate. [Main](../../../src/main.rs#L36) |
| 03-02.2 | Sync status reports drift through exit 1 with its count and clean state through exit 0, retaining exit 2 for scan or state failures. | VERIFIED | The sync status match is exhaustive. The current suite passes the status, README and exit-table checks. [Status mapping](../../../src/main.rs#L50) · [README example](../../../tests/e2e_lifecycle.rs#L817) |
| 03-03.1 | Doctor uses the discovered top level for each audit and diagnoses repository and Git lookup failures. | VERIFIED | Discovery outside Git reports Fail, and bounded config reads distinguish unset from errors. Current include, hook-path and state-error tests passed. [Repo doctor](../../../src/audit/mod.rs#L173) · [Git configuration helper](../../../src/audit/mod.rs#L480) |
| 03-03.2 | Doctor reads local and enabled worktree include origins, accepts the intended root or main-worktree target, and leaves the config unchanged. | VERIFIED | Canonical origins, linked-worktree targets and the config-byte checks remain present and exercised by the current suite. [Include origin and worktree checks](../../../src/audit/mod.rs#L558) |
| 03-04.1 | For regular nonempty hooks with a resolved or empty index, disk and index mismatches report the corresponding remedies. | VERIFIED | Regular exact-stage and untracked controls keep disk and index remedies. The compound check emits one result with both applicable observations. [Hook verdict](../../../src/audit/mod.rs#L356) · [Compound check](../../../tests/e2e_lifecycle.rs#L1831) |
| 03-04.2 | A non-not-found metadata error is Fail and the output contains one ordered report per hook. | VERIFIED | Metadata failures, missing/nonregular/empty disk observations and fixed ordering have passing cases. [Hook reports](../../../src/audit/mod.rs#L208) · [Disk metadata](../../../src/audit/mod.rs#L232) |
| 03-05.1 | Benign approval requires valid scores, agreement, both confidence checks and the top-two margin. | VERIFIED | The unchanged semantic gate and boundary checks passed, including reported and derived confidence and the top-two margin. [Gate](../../../src/semantic/mod.rs#L63) |
| 03-05.2 | Invalid or unavailable verdicts withhold the ordinary edit and explicit force remains advisory. | VERIFIED | Canned-result controls cover timeout, low confidence, agreement and explicit force. Non-forced policy shift still stops the push. [Verdict routing](../../../src/main.rs#L1662) |
| 03-05.3 | TypeSafe transport is bounded and diagnostic output omits response content and credentials. | VERIFIED | Production keeps explicit transport deadlines, default curl config disabled, and key and body on stdin. The positive and body-free failure controls passed in the regression. [Transport](../../../src/semantic/mod.rs#L257) |
| 03-06.1 | Both original representations and the exact changed request texts are secret-scanned with the publish-relative path. | VERIFIED | Both raw and prepared representations enter the publish-relative scans before the captured texts reach the request function. The exact-name request-preparation test verifies four refusal controls and one clean recorder call. [Captured scan and request](../../../src/main.rs#L1543) |
| 03-06.2 | Stable overrides, local-only paths, template logic, upstream-only changes, absence of a key and deletion skip transport in the tested cases. | VERIFIED | The fixed agent-rule path and captured status gate the request. The existing counting controls and the new uncertain override test report zero calls for refusals. [Eligibility](../../../src/main.rs#L1411) · [Override metadata control](../../../tests/e2e_lifecycle.rs#L7426) |
| 03-06.3 | The stable deletion, unreadable, non-UTF-8, symlink, policy-shift and missing-key cases follow the planned refusal and explicit-force rules. | VERIFIED | Current deletion, unreadable, non-UTF-8, symlink, policy-shift and missing-key fixtures passed. The transport and explicit-force decisions remain distinct. [Approval routing](../../../src/main.rs#L1438) |
| 03-06.4 | PR mode creates only a proposal and suppresses the direct-publication notice. | VERIFIED | Local proposals fail before side effects. Configured-remote fixtures create a proposal using an offline Git remote and stubbed request interfaces, and check canonical branch, ancestor bytes and output. [Proposal guard](../../../src/main.rs#L1068) · [Configured proposal control](../../../tests/e2e_lifecycle.rs#L7705) |
| 03-07.1 | The exit-contract table checks the reachable set, outcomes, diagnostics and README example, and process exits use named constants or the doctor result. | VERIFIED | The reachable-set self-check, expected diagnostics, README example and source exit guard all passed. [Exit table](../../../tests/e2e_lifecycle.rs#L471) · [README example](../../../tests/e2e_lifecycle.rs#L817) |
| 03-07.2 | Scoped mutation and coverage artifacts exist and the phase regression and lint gates pass. | VERIFIED | Historical 03-07 scopes and current scope-limited mutation and coverage artifacts were examined. Final saved Linux lint, dependency and regression gate exits are 0. Current write-capable mutation limits are described below. [Original gate plan](03-07-PLAN.md) · [Current gate record](03-15-SUMMARY.md) |
| 03-08.1 | The stable request uses the same candidate transformation as staging, preserves the upstream line-ending style and withholds requests for unparameterizable roots. | VERIFIED | Current parameterization, original/candidate payload, CRLF and invalid-root fixtures passed. Captured original bytes supply line-ending style to both request and staging preparation. [Text transformation](../../../src/sync/mod.rs#L2145) · [CLI request and stage parity](../../../tests/e2e_lifecycle.rs#L7055) |
| 03-08.2 | The staging predicate accepts an approved candidate digest only for matching bytes, while deletion requires force and overridden status remains ineligible. | VERIFIED | Inert digest and status tests pass. The earlier proposed-content predicate now checks all three identities, and the guarded stage preserves explicit-force-only deletion. [Authority](../../../src/sync/mod.rs#L359) · [Candidate check](../../../src/sync/mod.rs#L2179) · [Guarded stage](../../../src/sync/staging.rs#L117) |
| 03-08.3 | The CLI preserves the intended exit status, stderr, target state and ordinary-file behavior when agent rules are edited, deleted or overridden while the request is pending. | PRESENT_BEHAVIOR_UNVERIFIED | Offline decision, final-apply and ledger tests assert independently supplied stale or current state. The normal CLI tests assert unchanged-candidate success and cooperating lock contention. CLI edit, deletion and override during a pending request by a noncooperating writer remain unverified. [Final check scope](../../../src/sync/staging.rs#L265) · [Substitution record](03-08-SUMMARY.md#approved-verification-substitutions) |
| 03-09.1 | Doctor rejects unsupported formats and init propagates failed registration, chmod and Git query steps to exit 2. | VERIFIED | Unsupported formats still exit 2. Named format, required Git fault, and chmod error cases passed. [Accepted formats](../../../src/cli/mod.rs#L48) · [Bounded init steps](../../../src/main.rs#L2270) |
| 03-09.2 | Init keeps existing include values, skips absent hooks, and only chmods scripts it creates. | VERIFIED | Normal repositories preserve existing include values, skip absent hooks and only chmod newly materialized scripts. The separate init topology issue retains its original review disposition. [Script permission guard](../../../src/main.rs#L2299) · [Review](03-REVIEW.md) |
| 03-10.1 | A push with changes to record returns exit 2 on state save failure, and a no-op push skips the state save. | VERIFIED | The state-save failure and read-only no-op tests still pass. An empty applied set avoids a ledger commit. [Remote save error](../../../src/main.rs#L1283) · [Local ledger staging](../../../src/sync/mod.rs#L294) |
| 03-10.2 | Init returns exit 2 on a required read or missing-file comparison failure and skips truly absent files. | VERIFIED | Read and comparison failure controls passed. Init ordering remains the separately tracked WR-01 concern. [Init state and comparison](../../../src/main.rs#L618) |
| 03-11.1 | Doctor accepts a structurally valid signer whose free-text comment contains non-UTF-8 bytes. | VERIFIED | [Paired CLI and OpenSSH test](../../../tests/e2e_lifecycle.rs#L1086) passed at the current revision. Changing only the free-text byte leaves both doctor forms and OpenSSH at exit 0. |
| 03-11.2 | Malformed signer structure remains Critical with the file and line number and without key material. | VERIFIED | Structural fields are decoded individually. The malformed control yields Critical, reports the file/line, and omits the body. [Byte parser](../../../src/audit/ssh.rs#L181) · [Audit message](../../../src/audit/mod.rs#L752) |
| 03-11.3 | Valid included global Git signing settings pass, and disabled, invalid, unset and failed queries do not pass. | VERIFIED | Git expands includes and canonicalizes booleans. Raw NUL-framed values and query status stay distinct. The Git/doctor fixture checks enabled, disabled, invalid, missing and broken configurations. [Global config query](../../../src/audit/mod.rs#L709) · [Host Git control](../../../tests/e2e_lifecycle.rs#L1211) |
| 03-12.1 | Each supported hook report reflects both the disk and Git index observations, including actionable diagnostics and the highest severity. | VERIFIED | Both inputs are evaluated before creating a single report per hook. The compound test checks exit 2 and both diagnostics. [Hook dispatch](../../../src/audit/mod.rs#L208) · [CLI compound control](../../../tests/e2e_lifecycle.rs#L1831) |
| 03-12.2 | A tracked regular executable hook passes only with a single resolved executable index entry, and an executable untracked hook can pass. | VERIFIED | The exact-entry stage and mode checks distinguish absent, resolved and unresolved records. The Git stage-zero and unresolved rows passed. [Mode verdict](../../../src/audit/mod.rs#L356) · [Stage-zero control](../../../tests/e2e_lifecycle.rs#L1983) |
| 03-12.3 | The hooks setting passes when Git selects the intended project hook directory and warns on a different effective path. | VERIFIED | The bounded Git path query preserves significant path bytes, and canonical comparison covers equivalent locations. The different-path and valid controls passed. [Git path query](../../../src/audit/mod.rs#L609) · [Effective path controls](../../../tests/e2e_lifecycle.rs#L2051) |
| 03-13.1 | An unconfigured proposal target yields exit 2 before a TypeSafe request, template change or ancestor-state save, including under --force. | VERIFIED | Dispatch rejects missing and blank remote targets before the template lookup. The named no-side-effects test checks template bytes, ledger bytes and request count. [Early refusal](../../../src/main.rs#L1068) · [CLI side effects control](../../../tests/e2e_lifecycle.rs#L2631) |
| 03-13.2 | An ordinary push without a remote keeps its local-template behavior. | VERIFIED | The local branch calls the normal push closure under the canonical-root guard. The direct local control and keyless no-op control pass. [Local dispatch](../../../src/main.rs#L1365) · [Direct local control](../../../tests/e2e_lifecycle.rs#L2631) |
| 03-13.3 | With a configured remote, proposal mode follows its existing proposal branch and keeps the canonical branch and local ancestor state intact. | VERIFIED | The local bare-remote proposal fixture runs both configuration forms. Ref and ledger assertions pass, and the proposal branch uses the guarded remote path. [Remote dispatch](../../../src/sync/mod.rs#L2562) · [Proposal controls](../../../tests/e2e_lifecycle.rs#L7705) |
| 03-14.1 | TypeSafe only receives text built from the same immutable agent-rule snapshots used for classification, template and path gates, transformation and raw and outbound byte scans. | VERIFIED | The scan returns one captured original and candidate plus status and mapped path. The recorder test exercises the four raw/prepared refusal points and the clean pair. [Capture](../../../src/sync/mod.rs#L1329) · [Request](../../../src/main.rs#L1543) |
| 03-14.2 | Automated approval is tied to both the raw upstream original and the local candidate, including the exact prepared candidate bytes used to stage a replacement. | VERIFIED | Three digests are checked on the intake path and prepared bytes are checked at the guarded stage. The matching and independently varied snapshot controls passed. [Approval identities](../../../src/sync/mod.rs#L359) · [Intake](../../../src/sync/mod.rs#L2179) · [Stage](../../../src/sync/staging.rs#L117) |
| 03-14.3 | A detected stale original, candidate edit, deletion or newly present override leaves the agent template and ancestor unchanged, reports a skip and allows unrelated eligible files to continue under the established invariants. | VERIFIED | Independent final-applicability snapshots and guarded application tests pass. The skipped write is excluded from the returned staged set and materialized ledger, while ordinary changes continue. This verifies observed drift at the decision boundaries. [Applicability](../../../src/sync/staging.rs#L265) · [Apply and ledger](../../../src/sync/mod.rs#L243) · [Inert controls](../../../src/sync/mod.rs#L4980) |
| 03-14.4 | If every candidate is skipped, local push leaves the existing ledger byte-for-byte intact and returns 1 with the stale-path diagnostic. | VERIFIED | The stale-only ledger guard passed in a separate exact-name run. The skipped-result mapper test confirms exit 1, the notice and absence of a local success headline. [Ledger variants](../../../src/sync/mod.rs#L294) · [Outcome mapper](../../../src/main.rs#L1390) |
| 03-14.5 | A configured remote still publishes only the validated result over the verified fetched base under the existing branch and confirmation gates. | VERIFIED | The guarded original flows into the shared fetched-base verification. Static mismatch, ordinary CRLF, and remote failure controls passed. The existing confirmation and proposal logic remains in use. [Remote publication](../../../src/sync/mod.rs#L2562) · [Fetched original check](../../../src/sync/mod.rs#L3612) · [Fetched identity test](../../../src/sync/mod.rs#L5187) |
| 03-15.1 | Local UDE pushes sharing one canonical template root serialize with a bounded kernel advisory lock before agent classification and through template replacement and ancestor bookkeeping. | VERIFIED | The guard wraps the entire local closure. Independent lock holders verify refusal before classification for keyed and forced keyless no-op runs, and successful acquisition after release. The exact-name lifetime test passed. [Canonical lock scope](../../../src/sync/mod.rs#L615) · [CLI dispatch](../../../src/main.rs#L1365) · [Contention control](../../../tests/e2e_lifecycle.rs#L2498) |
| 03-15.2 | An ambiguous agent override observation yields no TypeSafe request, and the same fallible observation protects the publication decision. | VERIFIED | The scan and replacement guard share the fallible metadata observation. The named CLI test compares zero calls under fault and a matching request after fault removal. [Capture check](../../../src/sync/mod.rs#L1372) · [Replacement check](../../../src/sync/mod.rs#L341) · [CLI fault control](../../../tests/e2e_lifecycle.rs#L7426) |
| 03-15.3 | Git index descendants of a hook-named directory cannot be mistaken for an exact hook entry or make a structurally valid index response fail. | VERIFIED | Record structure is validated before exact-path selection. The real Git descendant control yields an ordinary disk warning and a single report, and malformed framing still fails parser tests. [Exact index records](../../../src/audit/mod.rs#L290) · [Descendant control](../../../tests/e2e_lifecycle.rs#L1929) |

### Re-verification Delta

| Prior failure | Current result |
| --- | --- |
| Signer comments with non-UTF-8 bytes caused a false Critical result | The host reads bytes. The current synthetic CLI and OpenSSH controls agree on both comment representations, and the malformed structure control still fails. |
| A disk result bypassed the Git index, unresolved index entries could pass, and the hooks path was trimmed | Both observations feed the verdict. Stage and exact path survive record parsing. The real-Git controls cover a single unresolved entry, hook descendants and a different effective path. |
| Global signing and missing proposal target produced incorrect exit results | Effective global config uses includes and typed boolean parsing. Missing or empty proposal remotes exit 2 before opening templates or making a request. |
| The TypeSafe request and later approval referred to different file versions | Classification and payload share captured bytes. Approval covers raw original, raw local and transformed candidate, and the local guard and fetched-base check verify the applicable original. |
| Proposal mode could directly update a local template and suppress notice | Local proposal requests fail at dispatch. The configured proposal CLI control asserts the proposal ref and preserves the canonical ref and ancestor. |

### Required Artifacts and Key Links

All 42 GSD artifact assertions across the 15 plans passed. The original 15 key-link pattern assertions passed. The ten links added by Plans 03-11 through 03-15 omit explicit patterns. The generic query returned “Target not referenced in source” on those file-path lookups. The Rust module calls below establish the links at the current revision.

| Plans | Source link | Evidence |
| --- | --- | --- |
| 03-11 | Host file audit → SSH parser and bounded global Git lookup | `audit_signers_file` passes raw bytes to `ssh::audit_allowed_signers`. `global_git_config` reaches the shared bounded runner. [Source](../../../src/audit/mod.rs#L709) · [Parser call](../../../src/audit/mod.rs#L752) |
| 03-12 | Repo doctor → bounded Git for index and effective hook path | The audit loop calls the stage query independently from disk metadata. Git supplies path data to the path check. [Repo audit](../../../src/audit/mod.rs#L208) · [Index query](../../../src/audit/mod.rs#L273) · [Path query](../../../src/audit/mod.rs#L609) |
| 03-13 | CLI dispatch → local or remote sync engine | The proposal precondition precedes template opening, then dispatches to `push_updates` with the resolved mode. [Dispatch](../../../src/main.rs#L1068) |
| 03-14 | CLI → capture → scanned transport → staged replacement | The sync engine captures both versions, the CLI preflights the exact strings, and the staged write carries the guard to the replacement boundary. [Capture](../../../src/sync/mod.rs#L1318) · [Transport call](../../../src/main.rs#L1620) · [Guarded replacement](../../../src/sync/staging.rs#L215) |
| 03-15 | CLI → canonical lock, shared override check, exact Git hook lookup | The local closure owns the guard across classification, application and ledger work. The fallible override call reaches both admission and final applicability. The index parser preserves byte framing and exact path. [Lock call](../../../src/main.rs#L1365) · [Override check](../../../src/sync/mod.rs#L4837) · [Index parser](../../../src/audit/mod.rs#L290) |
| 03-01–03-10 | Prior runtime artifacts and test fixtures | The source still dispatches reports and sync results through the CLI. The current suite registers and passes the continuing parser, config, exit, transport and state controls. |

### Data-Flow Trace

| Output | Production source and destination |
| --- | --- |
| Host signer and signing reports | Git-supplied signing settings and signer path feed bounded config diagnostics and the byte parser's per-line status, then the shared exit severity. |
| Repo include and hook reports | Git origins and paths feed the canonical include and hook checks. Independent disk metadata and stage-aware Git records feed the final hook severity. |
| Sync status and push outcomes | Classified states and the applied/skipped result sets feed the status count, CLI diagnostics and selected ledger update. |
| TypeSafe verdict and publication authority | A captured eligible pair feeds transformation and scans, then the fixed request path. Approval carries the three identity digests. Local replacement uses a final applicability check under the cooperating lock, and remote publication validates the fetched original. |

## Behavioral Spot-Checks

| Current check | Result |
| --- | --- |
| `test_doctor_accepts_opaque_signer_comments` | Exit 0. Text, JSON and local OpenSSH controls accepted both comment variants. The malformed structure control still failed as expected. |
| `test_doctor_hook_reports_both_disk_and_index` | Exit 0. The exact-name CLI test exercised simultaneous disk and index findings. |
| `test_sync_push_pr_requires_remote` | Exit 0. Missing, blank and forced missing-target cases returned CLI exit 2 and kept template and ledger bytes. |
| `test_typesafe_request_preparation_uses_classified_snapshot` | Exit 0. One in-process recorder control and four scan refusals passed. |
| `test_push_updates_all_skipped_keeps_existing_ledger` | Exit 0. The guarded skip-only outcome retained ledger bytes. |
| `test_local_template_push_lock_spans_lifecycle` | Exit 0. The guard covered the production closure's checked lifecycle and was released on return. |
| Parent regression at `fc68a3a` | Exit 0. 557 unit and 157 integration tests passed, with one preexisting ignored corpus generator. Recorded in `target/phase03-gap-15/orchestrator-regression.tsv` and `orchestrator-regression.log`. |
| Saved final Linux and Windows gates | Formatting, Clippy, Linux tests, pinned dependency audit, cargo-machete and Windows test compilation exited 0. The dependency audit reported no advisory errors, three yank warnings and one duplicate-dependency warning. |
| GSD TDD gate | Passed all 14 TDD plans with zero violations. |

Each separately selected Rust check used `cargo nextest run --offline --locked --no-tests=fail -E 'test(=NAME)'` with the corresponding binary or integration target. The run selected exactly one test each time. The final independent regression supplied the remaining named rows, including the exact Git hook stage/path controls and the offline proposal branches.

### Probe Execution

No phase-declared `scripts/*/tests/probe-*.sh` files were found. The current named signer test reran the local OpenSSH agreement for the ASCII and opaque comment pair. The original 53-row comparison and generated public-key variants remain historical probe evidence. The recorded TypeSafe answer was checked again with the exact inline 03-05 command and its negative control. It returned `live-answer-ok`. The verifier made no credentialed request.

### Test Quality and Coverage

| Evidence | Current scope and limit |
| --- | --- |
| Git and OpenSSH controls | Tests use isolated Git config/index readouts or a local OpenSSH comparison. Independent positive controls and fault removal establish the expected outcomes. |
| Scans, approval, final replacement and ledger | Tests assert which raw/prepared input was scanned, what was evaluated, which versions can stage, which guarded writes were applied, and which records persist. Separate snapshots establish detected mismatches. |
| Local lock and override observation | Tests cover independently held lock refusal, release, lifetime, faulted metadata and fault removal. The lock evidence applies to cooperating local UDE pushes sharing one canonical template root. |
| Nyquist validation | 35 of 37 tasks passed. The two partial 03-08 rows represent the one request-time external-writer evidence gap. [Validation](03-VALIDATION.md) |
| Mutation and coverage | The 03-15 final offline scope tested 55 mutants and recorded 52 caught, three unviable and zero missed. It followed an initial lock run with five missed branches, which the final deterministic controls exercised. Scoped line and branch coverage is in `target/phase03-gap-15/coverage.txt`. The 03-14 write-capable application and ledger paths have deterministic controls and lack mutation evidence. |

The only ignored test is the preexisting Gitleaks corpus generator. No new disabled requirement test or circular oracle was found. The phase diff has no new unresolved debt markers or stub-only implementations.

## Requirements Coverage

| Requirement | Plans | Status | Evidence |
| --- | --- | --- | --- |
| CLI-01 | 03-01, 03-07, 03-11 | SATISFIED | Host byte parsing accepts opaque comments and preserves strict structural checks and safe diagnostics. |
| CLI-02 | 03-04, 03-07, 03-12, 03-15 | SATISFIED | Dual observations, resolved exact stage checks, effective hooks path and tracked descendants have passing controls. |
| CLI-03 | 03-03, 03-07, 03-12 | SATISFIED | Nested, wrong-target, absolute and linked-worktree canonical include controls pass. |
| CLI-04 | 03-02, 03-07, 03-09 through 03-15 | SATISFIED | Normal exit table and new signing, hook and proposal outcomes pass. |
| SEC-05 | 03-05 through 03-08, 03-14, 03-15 | VERIFIED FOR THE DOCUMENTED COORDINATION MODEL | Request eligibility, threshold/scan controls, approval binding and cooperating publication guard pass. The original noncooperating external-writer CLI checkpoint remains open. |

All five IDs map to plans. The decision-coverage query found 21 of 21 trackable context decisions.

### Prohibitions

The plan's test-tier prohibitions for key secrecy, strict parsing, reported failure/nonzero exits, read-only doctor, bounded and redacted TypeSafe output, eligible scanned request text, exact staged bytes and parameterization have current evidence. The prior 03-08 end-to-end timing assertion remains flagged. Scoped verification of present controls supplies no operator acceptance for the unverified timing case. The exit expectations and mutation scope retains the prior recorded decision and scope evidence, with current added guards measured as described above.

## Review and Security Reconciliation

The repair review and current source agree that CR-01, CR-03 through CR-07, CR-09 and follow-up CR-10 are fixed in the verified scope. WR-04 is resolved by the typed text transformation. CR-02 and CR-08 remain open as separate init defects, and WR-01 through WR-03 and WR-05 remain open warnings. WR-05 concerns remote progress wording before publication is confirmed. The proposal/ref/ancestor checks still passed. [Review](03-REVIEW.md) · [Disposition](03-REVIEW-DISPOSITION.md)

The current ASVS 1 audit records zero blocking threats at the configured high-severity threshold. It records five low-severity supply-chain acceptance rows open below that threshold. Current registered-control verification and the external-writer runtime checkpoint cover distinct evidence. [Security audit](03-SECURITY.md)

### Advisory

No unevidenced new-scope blocker was found in this re-verification. Native Windows and macOS runtime behavior and hardware-backed signing remain outside the executed Linux controls. Windows test compilation completed successfully.

## Operator Acceptance

### 1. Pending-request CLI behavior with a noncooperating external writer

**Test** Review approved inert evidence for the pending-request CLI edit, deletion and override cases by a writer outside the UDE local push lock, or record an operator decision limiting the supported coordination contract.

**Expected** A detected stale edit, deletion or override leaves the agent template and ancestor unchanged, emits the applicable exit and diagnostic, and preserves ordinary-file behavior. Any narrower accepted coordination scope is recorded explicitly.

**Why human** The tests exercise independent snapshots, final applicability, ledger outcomes and cooperating writers. The final observation and filesystem rename are separate, and the end-to-end timing cases for external noncooperating writers were not exercised.

The operator accepted the documented coordination scope at 2026-12-11T13:04:13Z. The accepted guarantee covers cooperating UDE pushes sharing a canonical template root. Concurrent writes outside that lock remain unverified and are tracked in [future enhancement #12](https://github.com/denniyahhco/universal-dev-env/issues/12). The UAT result records this scope decision. [Acceptance record](03-UAT.md)

_Verifier gsd-verifier_
