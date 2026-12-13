---
phase: "03"
slug: "doctor-cli-hardening"
status: verified
threats_open: 0
asvs_level: 1
block_on: high
register_authored_at_plan_time: true
created: "2026-12-10"
audited_commit: fc68a3a21fcc10c9be4d9af4af8dac66d036bbd7
---

# Phase 03 Security

The final audit verifies 47 distinct mitigations at ASVS level 1. No high-severity threat remains open within the documented controls. The local push lock covers cooperating UDE invocations that share a canonical template root. Noncooperating external writers remain outside that coverage.

## Trust Boundaries

| Boundary | Data Crossing |
|---|---|
| Host and repository to doctor | Git configuration, index data, hook metadata and signer files. |
| Workspace and templates to TypeSafe | Scanned rule text and a bounded verdict response. |
| Approval to staging | Candidate bytes and the decision authorizing their publication. |
| CLI to Git and state storage | Init registration, push results and ancestor state. |

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation evidence | Status |
|---|---|---|---|---|---|---|
| T-03-01 | S | src/audit/ssh.rs parse_signer_line | high | mitigate | Key wire types and lengths checked in `src/audit/ssh.rs`; OpenSSH fixture and generated-key controls. [03-01-SUMMARY.md](03-01-SUMMARY.md) | closed |
| T-03-02 | I | src/audit/mod.rs allowed_signers message | medium | mitigate | Host diagnostics show path, line and error kind without key bytes. [03-01-SUMMARY.md](03-01-SUMMARY.md) | closed |
| T-03-03 | D | src/audit/ssh.rs read_string | medium | mitigate | Checked slicing before allocation or access; parser and wire-input properties. [03-01-SUMMARY.md](03-01-SUMMARY.md) | closed |
| T-03-04 | R | src/main.rs doctor_exit_code and the status exit | medium | mitigate | Shared doctor severity and sync drift predicates; CLI exit table. [03-02-SUMMARY.md](03-02-SUMMARY.md) | closed |
| T-03-05 | D | src/main.rs doctor JSON branch | low | mitigate | Doctor JSON serialization errors exit 2. [03-02-SUMMARY.md](03-02-SUMMARY.md) | closed |
| T-03-06 | T | src/audit/mod.rs include_status | medium | mitigate | Git-reported config origins and worktree include controls. [03-03-SUMMARY.md](03-03-SUMMARY.md) | closed |
| T-03-07 | R | src/audit/mod.rs git calls | medium | mitigate | Bounded Git lookup errors reach the failing audit status. [03-03-SUMMARY.md](03-03-SUMMARY.md) | closed |
| T-03-08 | T | doctor writing repository state | low | mitigate | Git queries are read-only; fixtures compare config bytes. [03-03-SUMMARY.md](03-03-SUMMARY.md) | closed |
| T-03-09 | T | src/audit/mod.rs hook_mode_status | medium | mitigate | Mode and stage checks combine disk and exact index findings at their highest severity. Valid descendant rows do not change the exact hook result. [03-15-SUMMARY.md](03-15-SUMMARY.md) | closed |
| T-03-10 | R | src/audit/mod.rs hook_index_modes | medium | mitigate | Index failures still produce a failing report when another observation has a disk warning. [03-15-SUMMARY.md](03-15-SUMMARY.md) | closed |
| T-03-11 | E | src/semantic/mod.rs authorize_benign and verdict_from_response | high | mitigate | Both confidence and margin required for automatic benign approval. [03-05-SUMMARY.md](03-05-SUMMARY.md) | closed |
| T-03-12 | I | src/semantic/mod.rs error messages | medium | mitigate | Body-free error mapping and loopback diagnostics checks. [03-05-SUMMARY.md](03-05-SUMMARY.md) | closed |
| T-03-13 | D | src/semantic/mod.rs transport | medium | mitigate | Curl deadline and bounded process runner; timeout refusal test. [03-05-SUMMARY.md](03-05-SUMMARY.md) | closed |
| T-03-14 | I | src/main.rs push TypeSafe block, upstream text | high | mitigate | Both upstream representations scanned before sending; zero-request and clean controls. [03-06-SUMMARY.md](03-06-SUMMARY.md) | closed |
| T-03-15 | I | src/main.rs typesafe_send_refusal | high | mitigate | Fixed candidate path with eligibility and symlink checks; counting fixture. [03-06-SUMMARY.md](03-06-SUMMARY.md) | closed |
| T-03-16 | E | src/main.rs PolicyShift arm | medium | mitigate | Policy shift refuses unless forced; forced advisory control. [03-06-SUMMARY.md](03-06-SUMMARY.md) | closed |
| T-03-17 | R | every subcommand's exit path in src/main.rs | medium | mitigate | Reachable-code completeness check and named exit-code guard. [03-07-SUMMARY.md](03-07-SUMMARY.md) | closed |
| T-03-18 | T | the guards added in plans 03-01 to 03-06, 03-08, 03-09 and 03-10 | medium | mitigate | Five mutation scopes, zero missed; SSH timeout reproduced in isolation. [03-07-SUMMARY.md](03-07-SUMMARY.md) | closed |
| T-03-19 | I | src/semantic/mod.rs verdict_from_response and check_scores | medium | mitigate | Unexpected choices and keys use fixed diagnostics. [03-05-SUMMARY.md](03-05-SUMMARY.md) | closed |
| T-03-20 | T | src/semantic/mod.rs check_scores and check_agreement | high | mitigate | Checks exact keys, finite bounded scores, confidence and agreement. [03-05-SUMMARY.md](03-05-SUMMARY.md) | closed |
| T-03-21 | I | src/semantic/mod.rs curl environment | low | mitigate | Credential environment removal checked through an inert subprocess stub. [03-05-SUMMARY.md](03-05-SUMMARY.md) | closed |
| T-03-22 | I | src/main.rs typesafe_send_refusal, template logic | medium | mitigate | Logic-template eligibility check in both candidate lookup and staging. [03-06-SUMMARY.md](03-06-SUMMARY.md) | closed |
| T-03-23 | R | src/main.rs push TypeSafe block, unevaluated outcomes | medium | mitigate | Coverage for missing key, unclassifiable candidate, read failure and skipped deletion. [03-06-SUMMARY.md](03-06-SUMMARY.md) | closed |
| T-03-24 | T | src/sync/mod.rs push_updates, agent rules staging | high | mitigate | Automatic approval binds both raw versions and prepared publication bytes. Guarded replacement rechecks them and remote publication validates the verified fetched base. Local UDE writes under the same template root share a lock. [03-15-SUMMARY.md](03-15-SUMMARY.md) | closed |
| T-03-25 | I | src/main.rs TypeSafe request text | medium | mitigate | Shared path and line-ending conversion, with a synthetic placeholder check. [03-08-SUMMARY.md](03-08-SUMMARY.md) | closed |
| T-03-26 | E | src/sync/mod.rs AgentRules::allows_deletion | medium | mitigate | Only explicit force permits deletion; static publication-status controls. [03-08-SUMMARY.md](03-08-SUMMARY.md) | closed |
| T-03-27 | R | src/main.rs init git steps and set_executable | medium | mitigate | Bounded Git operations and permission errors propagate to exit 2. [03-09-SUMMARY.md](03-09-SUMMARY.md) | closed |
| T-03-28 | R | src/main.rs push save-state | medium | mitigate | No-op skips state save; state persistence failure emits exit 2 and neutral diagnostic. [03-10-SUMMARY.md](03-10-SUMMARY.md) | closed |
| T-03-29 | T | src/cli/mod.rs doctor --format | low | mitigate | Clap limits doctor format to text and JSON. [03-09-SUMMARY.md](03-09-SUMMARY.md) | closed |
| T-03-30 | T | src/semantic/mod.rs check_scores sum check | high | mitigate | Normalization tolerance enforced before approval with refusal coverage. [03-05-SUMMARY.md](03-05-SUMMARY.md) | closed |
| T-03-31 | D | src/semantic/mod.rs confidence model (derived_confidence, CONFIDENCE_AGREEMENT, PROBABILITY_SUM_TOLERANCE, the three-key rule) | medium | mitigate | Recorded live answer satisfies offline threshold and formula checks. [03-05-SUMMARY.md](03-05-SUMMARY.md) | closed |
| T-03-32 | R | src/main.rs TypeSafe lines about publication | medium | mitigate | Publication diagnostic follows result with distinct PR and direct controls. [03-06-SUMMARY.md](03-06-SUMMARY.md) | closed |
| T-03-33 | R | src/main.rs init record loop and missing-files scan | medium | mitigate | Init read and comparison errors reach exit 2 with fault-removed controls. [03-10-SUMMARY.md](03-10-SUMMARY.md) | closed |
| T-03-34 | I | src/main.rs TypeSafe request when a home or XDG root cannot be parameterized | medium | mitigate | Invalid roots result in zero requests with and without force. [03-08-SUMMARY.md](03-08-SUMMARY.md) | closed |
| T-03-35 | D | src/main.rs init script materialization | low | mitigate | Only a materialized script undergoes chmod and failures propagate. [03-09-SUMMARY.md](03-09-SUMMARY.md) | closed |
| T-03-SC | T | Cargo.toml base64ct install | high | mitigate | Locked dependency provenance and pinned audit pass. `serde_json` upgrade clears issue #6. [03-01-SUMMARY.md](03-01-SUMMARY.md) | closed |

| T-03-36 | T/I | src/audit/ssh.rs | high | mitigate | Validate the structural prefix strictly, ignore only actual comment bytes and emit fixed error kinds. [03-11-SUMMARY.md](03-11-SUMMARY.md) | closed |
| T-03-37 | R/I | src/audit/mod.rs | medium | mitigate | Use bounded, typed, NUL-framed Git reads and retain failures without exposing config contents. [03-11-SUMMARY.md](03-11-SUMMARY.md) | closed |
| T-03-38 | T/R | src/audit/mod.rs hook observations | high | mitigate | Query both sources and keep index stage and maximum severity. [03-12-SUMMARY.md](03-12-SUMMARY.md) | closed |
| T-03-39 | T | src/audit/mod.rs hooks_path_status | high | mitigate | Read the NUL-framed typed path and compare based on Git's effective worktree location. [03-12-SUMMARY.md](03-12-SUMMARY.md) | closed |
| T-03-40 | T/R | src/main.rs Push dispatch | high | mitigate | Require the resolved proposal remote before cache setup, evaluation or template mutation. [03-13-SUMMARY.md](03-13-SUMMARY.md) | closed |
| T-03-41 | T/I | src/main.rs and src/sync/mod.rs snapshots | high | mitigate | Classify and scan the exact captured versions and bind their byte identities through staging. [03-14-SUMMARY.md](03-14-SUMMARY.md) | closed |
| T-03-42 | T/R | src/sync/staging.rs guarded write and ancestor state | high | mitigate | Recheck observed original, candidate and eligibility before replacement and record only applied changes. [03-14-SUMMARY.md](03-14-SUMMARY.md) | closed |
| T-03-43 | T | src/sync/mod.rs remote gate | high | mitigate | Compare the checked original with the verified fetched base while retaining candidate and remote head checks. [03-14-SUMMARY.md](03-14-SUMMARY.md) | closed |
| T-03-44 | T/R | src/main.rs and src/sync/mod.rs local push | high | mitigate | Hold the safely anchored canonical lock across the snapshot, application and ledger workflow for all local UDE push modes. [03-15-SUMMARY.md](03-15-SUMMARY.md) | closed |
| T-03-45 | I | src/sync/mod.rs agent override probe | high | mitigate | Require the same fallible metadata observation before evaluation and at the final applicability check. [03-15-SUMMARY.md](03-15-SUMMARY.md) | closed |
| T-03-46 | R | src/audit/mod.rs hook records | medium | mitigate | Keep strict record framing and restrict mode and stage decisions to exact tracked hook paths. [03-15-SUMMARY.md](03-15-SUMMARY.md) | closed |

Five low-severity supply-chain acceptance rows in Plans 03-11 through 03-15 remain open below the threshold. The original mitigated T-03-SC entry is closed.

## Accepted Risks Log

No risks were accepted.

## Security Audit Trail

| Audit Date | Registered | Closed | Open | Blocking |
|---|---:|---:|---:|---:|
| 2026-12-10 | 36 | 33 | 3 | 1 |
| 2026-12-11 | 47 | 47 | 5 below threshold | 0 |

## Sign-Off

- [x] All threats have a recorded disposition.
- [x] No blocking threats remain at the configured high-severity threshold.

The review also flagged global Git includes as a trust input for the signer lookup. The lookup is bounded and lookup failures are Critical. Concurrent CLI behavior for the TypeSafe paths and native Windows runtime behavior remain unverified.

[Code review](03-REVIEW.md) · [Review disposition](03-REVIEW-DISPOSITION.md) · [Validation](03-VALIDATION.md)

## Security Audit 2026-12-11

| Metric | Count |
|---|---|
| Distinct mitigations | 47 |
| Closed | 47 |
| Open below threshold | 5 |
| Blocking | 0 |
