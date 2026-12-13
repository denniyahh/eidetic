---
phase: 02-sanitizer-boundaries-security-hardening
verified: 2026-12-12T19:31:08Z
verified_revision: 2b4f3be377a4cc0c5d865360315edfa7aece644e
status: passed
score: 113/113 must-haves verified
covered_files:
  - ".config/nextest.toml"
  - ".github/secret_scanning.yml"
  - ".github/workflows/hygiene.yml"
  - ".github/workflows/supply-chain.yml"
  - ".planning/REQUIREMENTS.md"
  - ".planning/ROADMAP.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-01-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-01-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-02-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-02-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-03-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-03-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-04-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-04-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-05-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-05-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-06-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-06-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-07-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-07-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-08-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-08-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-09-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-09-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-10-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-10-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-11-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-11-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-12-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-12-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-13-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-13-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-14-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-14-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-15-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-15-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-16-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-16-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-17-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-17-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-18-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-18-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-19-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-19-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-20-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-20-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-21-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-21-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-22-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-22-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-23-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-23-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-24-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-24-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-25-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-25-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-26-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-26-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-27-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-27-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-28-PLAN.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-28-SUMMARY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-CONTEXT.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-REVIEW-DISPOSITION.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-REVIEW.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-SECURITY.md"
  - ".planning/phases/02-sanitizer-boundaries-security-hardening/02-VALIDATION.md"
  - "Cargo.lock"
  - "Cargo.toml"
  - "deny.toml"
  - "docs/ARCHITECTURE.md"
  - "mise.toml"
  - "scripts/hooks/pre-commit"
  - "scripts/hooks/pre-push"
  - "src/cli/mod.rs"
  - "src/init.rs"
  - "src/main.rs"
  - "src/manifest/mod.rs"
  - "src/process.rs"
  - "src/sanitizer/entropy.rs"
  - "src/sanitizer/gitleaks.rs"
  - "src/sanitizer/mod.rs"
  - "src/sanitizer/rules/LICENSE-gitleaks"
  - "src/sanitizer/rules/gitleaks.toml"
  - "src/semantic/mod.rs"
  - "src/sync/mod.rs"
  - "src/template/mod.rs"
  - "tests/e2e_lifecycle.rs"
covered_digest: "v4:sha256:53bdf53137f6dac32aae1f69f7a669d80acaac6393e30793bebc35c1a7beca96"
behavior_unverified: 0
overrides_applied: 0
re_verification:
  input_revision: "4dfe168193fed84629eeccc34a81f370944594df"
  previous_report_revision: "6e939c1"
  previous_status: passed
  previous_score: 113/113
  gap_round_previous_status: gaps_found
  gap_round_previous_score: 70/75
  gaps_closed:
    - "DEF-11 / 02-13 prohibition (CR-400, committed route): a blob or tree in the cache checkout whose stored bytes do not match its id is refused in direct and PR mode. The prior negative control removed the id comparison in read_verified_object and made the four committed-route push rows return Ok."
    - "DEF-12 / 02-19 prohibition (CR-400, empty-status route): same, both modes; the same negative control makes the ten empty-status rows return Ok(\"No changes to push to remote repository.\")"
    - "Derived truth 'a push that returns Ok has published the validated content': holds again on every route tried; doc comments of read_blob_by_id, first_path_not_held, require_validated_content, require_fetched_head_holds now true"
  gaps_remaining: []
  regressions: []
---

# Phase 2: Sanitizer, Boundaries & Security Hardening Verification Report

## Verification at `2b4f3be`

GSD resumed at the gates with all 28 plans summarized and the roadmap already marked complete. The decision check accounted for all five tracked decisions. The TDD history checkpoint passed all 21 applicable plans. The Nyquist map remains validated, and the defensive review of the ASVS L1 register retained zero blocking threats and the recorded risk dispositions.

| Requirement | Current implementation and evidence |
|---|---|
| SEC-01 | `Sanitizer::scan_bytes` reaches the entropy and token checks. The candidate publication bytes are checked before staging. The seeded entropy, delimiter and inert token checks ran in the current suite. |
| SEC-02 | The vendored matcher validates its rule digest. The publication pipeline checks the staged index against the recorded bytes, reads the changed committed blobs through verified tree listings and checks the staged tree identity. Direct and proposal publication share these checks. The Linux suite ran the scanner, object-tree, refusal and rollback controls. The pinned Gitleaks scan also reported no leaks across 864 commits through this revision. |
| SEC-03 | `parameterize_paths` applies the path-boundary checks before publication. Boundary and substring-preservation tests remain active. |
| SEC-04 | Publish preparation and the init planner use the shared render policy. The return-trip comparison runs before staging. The round-trip and static-template controls ran in the current suite. |

GSD matched 87 of 91 plan artifact entries literally. The current wiring accounts for the four renamed or replaced checks. Phase 04 moved init materialization to the init planner and shared renderer. The later Phase 02 publication work replaced `remote_branch_is_at` with destination confirmation and replaced `listed_tree_ids` and `verify_ancestor_trees` with `verified_tree_listing` and the committed-tree comparison. The requirement and plan scope remains the previously scored 113 checks.

The prior-phase regression gate reused the complete Linux run `2d712a40-7e7d-4c86-91f7-319b3395b20d` at this revision. It exited 0 with 789 passes and one ignored corpus generator. The JUnit cases matched the complete active test inventory. The initial serial run reached its wall-clock limit and is retained as partial evidence. Formatting, Clippy and cargo-machete exited 0. The pinned offline cargo-deny check passed all four policy categories against the recorded advisory database revision, with existing dependency warnings. The updated lockfile uses serde_json 1.0.157. Current exact-revision evidence is under `target/reverify-01-03-2b4f3be/`.

The saved WR-800 supplemental timing limitation and WR-801 hosted digest-gate warning remain advisory. The refresh used existing defensive controls and static source review. No new operator choice arose. Hosted settings, other-platform runtime and earlier mutation and parity runs remain outside the current evidence.

## Historical verification at `4dfe168`

The dated evidence below applies to the earlier checked-out revision.

**Phase Goal:** Screen and redact all confidential tokens, raw credentials, and user-specific paths before any remote git staging or push.
**Verified:** 2026-12-10T19:46:48Z at `4dfe168193fed84629eeccc34a81f370944594df` on Linux
**Status:** passed
**Re-verification:** 113/113 must-haves. GSD identified changes to `02-15-PLAN.md` and `src/sync/mod.rs` since the previous report at `6e939c1`.

## Goal achievement at the verified revision

| Criterion | Verdict | Current evidence |
|-----------|---------|------------------|
| SC1 / SEC-01. Flag high-entropy strings and raw Base64 tokens before staging | VERIFIED | `src/sync/mod.rs:1831` scans the candidate bytes before adding them to the staging list. `src/sanitizer/mod.rs:255` dispatches to R11 and `src/sanitizer/entropy.rs:234` computes Shannon entropy. The current suite includes `test_push_blocks_prefixless_high_entropy_token`, the CLI refusal test, and the seeded entropy and boundary tests. |
| SC2 / SEC-02. Screen outbound committed blobs for Gitleaks categories and roll back on detection | VERIFIED | The scanner loads all 222 pinned Gitleaks v8.30.1 rules under the plain-text port's documented semantics. It scans candidates before staging, staged blobs at `src/sync/mod.rs:2135`, and changed committed blobs read by verified ID at `src/sync/mod.rs:2887` and `:2903`. PR and direct routes call the committed gate and roll back on refusal at `:2259` and `:2413`. The current suite exercises category, committed-blob and rollback tests. Upstream binary parity rests on plan 02-06's earlier corpus run. |
| SC3 / SEC-03. Parameterize at defined word and punctuation boundaries | VERIFIED | `replace_bounded` checks both boundaries against the original text, and `parameterize_paths` normalizes HOME and XDG roots before replacement (`src/sanitizer/mod.rs:173`, `:283`). The current suite exercises the boundary table, partial-substring preservation and trailing-separator cases. |
| SC4 / SEC-04. Round-trip placeholders into the consumer's machine environment on init | VERIFIED | The render-back gate at `src/sync/mod.rs:1845` and init materialization at `src/main.rs:1724` share `template::should_render`. The current suite exercises round-tripping, static-template initialization, refusal of irreversible input, and preservation of template logic when pushing an edit. |

The plans claim all four Phase 2 requirements. `REQUIREMENTS.md` marks each complete. GSD's decision-coverage check reported 5/5 trackable context decisions.

### Publication gate regression and scope

- `git diff --numstat 6e939c1 HEAD -- src tests Cargo.toml Cargo.lock` found only 101 lines added to `src/sync/mod.rs` under `#[cfg(test)]` by `5538a14`. The sanitizer, template renderer, CLI, process runner, committed and empty-status gates, existing tests, lockfile, and DEF/NOT contract match the prior verified revision.
- The committed path checks the fetched parent, scans the commit header, walks both verified tree listings with one budget, checks changed blobs and the expected content, and binds the result to the staged tree. The empty-status path checks the fetched head against the validated record. Both modes push a validated commit ID and check the destination ref at the caller's URL.
- The score preserves the prior report's four roadmap criteria, 28 plan groups, 79 test-tier prohibitions, and two derived truths. Current source and the full host suite corroborate the historical results. The dated prior record below retains the earlier mutation, negative-control and probe evidence. This refresh ran no new mutation or historical control.

### Host checks at `4dfe168`

| Check | Observed result |
|-------|-----------------|
| `cargo nextest run --workspace --locked --offline --no-fail-fast --status-level fail --final-status-level fail` | Exit 0. 602 passed, 1 ignored. Linux run with loopback access, ID `5140e40a-a79f-4114-9816-fad08b1ff27a`. |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo fmt --all -- --check`, `cargo machete` | Exit 0 for each. |
| Pinned Gitleaks history scan | 638 commits scanned with no leaks reported. |
| Pinned `cargo deny` using the cached advisory DB | Exit 1 on locked `serde_json` 1.0.151. `Cargo.lock` matches local `origin/develop`. The failure remains a separate dependency gate tracked in [issue #6](https://github.com/denniyahhco/universal-dev-env/issues/6). |
| GSD TDD, security and validation gates | The TDD gate reported zero violations across 21 applicable plans. The ASVS L1 register reports zero blocking threats. The Nyquist map documents existing automated checks for the plan requirements. |
| Phase 1 dependency | Official `verification.status` returned `passed`. |

The orchestrator ran the host checks on the verified checkout. The ignored Rust test generates the Gitleaks parity corpus. Active rule-load, scanner, category and publication tests cover SEC-02. Hosted CI and Windows execution remain unverified.

### Advisory review findings and operator dispositions

| Finding | Current ruling |
|---------|----------------|
| WR-800 | Open warning. The four supplemental T-02-64 tests passed in the host suite. Their acknowledgement can be produced after a timeout or failed write, and the shallow tests lack a final state assertion. The replace rows check that the final ref is active. The suite result leaves the in-flight timing claim independently unverified. T-02-64 falls under NOT-10, outside the scored DEF rows. The operator's 2026-11-20 mitigation disposition stands. |
| WR-801 | Open warning. The rules digest assertion is in `test_vendored_rules_load_all`. The checked-in workflows run branch hygiene, Gitleaks and dependency checks, with no invocation of that Rust test. The host suite exercised the pin and the separate Gitleaks scan passed. A hosted digest gate is outside the Phase 02 must-haves. |
| T-02-60, -61, -65 and -67 | Accepted by the operator on 2026-11-20 per `02-15-PLAN.md` and security entries AR-02-17 through AR-02-20. The dated security register and audit trail record T-02-64 as mitigated. Older security and validation prose still describes these dispositions as pending. |
| IN-704 | Fixed per the current review disposition and the DEF-09 wording in `95e88de`. |

No current must-have gap or human-verification checkpoint was identified. Independent verification of the supplemental timing claim, hosted settings, and platforms beyond the exercised Linux environment remains open.

## Historical verification record, 2026-11-05

The following record preserves the earlier gap closure, its direct checks and its contemporaneous dispositions. The current results and operator dispositions are recorded above.

### Refresh, 2026-11-05T04:13:41Z

Nothing code-side changed since 597921d, so every code result below carries over unchanged; only the
documents moved. `git diff --stat 597921d..HEAD` lists five files, all documents (02-20-PLAN.md,
02-REVIEW-DISPOSITION.md, 02-SECURITY.md, 02-VALIDATION.md, docs/ARCHITECTURE.md);
`git diff --quiet 597921d..HEAD -- src tests Cargo.toml Cargo.lock` exits 0. The full suite and the negative
controls A to D were not re-run: they ran on the same sources.

| Check | Result |
|-------|--------|
| New DEF-09 deadline clause (95e88de, IN-704) against src/sync/mod.rs | True. One `ListingBudget` per gate call (2740) is passed to both `verified_tree_listing` calls (2741, 2801-2806), and its `deadline` goes to `listing_diff` (2869), which checks it once per record in both loops (3586, 3618): that is "both listings and the list of changes". `push_tree_entries` calls `check_time()` (3277) before `read_verified_object` (3279), so a read already started is not interrupted: "checked before each tree is read". The change loop's `read_blob_by_id` (2887 → 3156 → `read_verified_object`) takes no budget, and no production `is_past`/`check_time` sits in 2873-2990: "not the blob reads that check each change". The word diff changes only this clause |
| DEF rows, ARCHITECTURE vs 02-20-PLAN | Byte-identical (diff exit 0), 15 each. Control: the DEF rows against 597921d's differ (exit 1), so the comparison can see a change |
| NOT rows vs 597921d | Unchanged in both files (diff exit 0 each), 15 each |
| DEF-row test names | 278 occurrences, 275 distinct, each defined exactly once in src/ or tests/ (`fn <name>(`). Control: the invented name `test_invented_name_that_does_not_exist_zz` counts 0 and is the only name not counted once |
| 02-VALIDATION.md T-02-52 line (349deaa) | Its four test names are each defined once (control: a misspelt name counts 0); `GIT_GRAFT_FILE` is set on both push paths (2296, 2450) |
| Debt markers in docs/ARCHITECTURE.md, src/sync/mod.rs, src/process.rs | 0 (control: a scratch copy of ARCHITECTURE with a planted FIXME counts 1) |
| 02-SECURITY.md (ead78f6) | `status: verified`, `threats_open: 0`. 115 threat rows: 110 closed, 5 open (T-02-60, -61, -64, -65, -67), all low and pending the operator. Counted from the status column, which agrees with the approval line |

Not established by this refresh: the DEF-09 clause is checked for being true, not complete. It does not mention
the empty-status route, whose recorded-blob reads (`first_path_not_held` → `read_blob_by_id`, 3002) are outside
the deadline too. DEF-09 is about the committed route, so the clause does not overclaim. The failure-mode column
still reads "whose listings and changes take longer"; that is loose but makes no claim about coverage. Info only.

### Prior verdict

Both gaps of the previous report (CR-400 on the committed and the empty-status route) are closed, and the
fixes are load-bearing: with the id comparison disabled in a scratch copy, 26 tests fail and the CR-400 push
rows return Ok again, exactly the defect the previous report reproduced. The WR-500 swap channel, the
base-side DEF-09 channel and the WR-600 walk bound are each pinned by tests that fail when their check is
removed (controls below). No code finding in this round re-opens a DEF row.

**What argues against this verdict.**
- CR-400 and its relatives are driven by test steps (an object file rewritten in the fixture), not by an
  installed hook through `ude sync push`. Packed-object forgery was not run; the check hashes whatever
  `cat-file` returns, so it is storage-agnostic by construction, not by a run.
- The 02-22 plan's two artifacts (`listed_tree_ids`, `verify_ancestor_trees`) and one key link no longer
  exist: plan 02-24 replaced them with `verified_tree_listing`, which hashes every tree from the root.
  Ruled superseded, not a gap: the truths they served pass and fail under the control (see Required Artifacts).
- Five threat dispositions remain with the operator (T-02-60, -61, -64, -65, -67). By 02-15-PLAN's own
  table they do not block the phase; they are listed as open operator decisions, not verification items.

### Prior goal achievement

#### Previous gaps

| Gap | Status | Evidence |
|-----|--------|----------|
| DEF-11, committed route (CR-400) | VERIFIED (closed) | read_verified_object (src/sync/mod.rs 3167-3210): `--no-replace-objects cat-file -t`, `cat-file <kind>`, then `hash-object -t <kind> --literally --no-filters --stdin` over the exact bytes, id compared whole, refusal on mismatch. Every blob, tree and commit read by both gate routes goes through it; no production `ls-tree` or `diff-tree` remains (count 0 before `mod tests {`). Rows `test_{direct,pr}_push_refuses_unchanged_{blob,subtree}_not_matching_its_id`, `_rewritten_only_while_listed`, `_added_file_hidden_by_base_tree_...` pass with their controls. Control A fails them with `got Ok("Directly pushed ...")` / `Ok("Pushed changes to branch ...")` |
| DEF-12, empty-status route (CR-400) | VERIFIED (closed) | require_fetched_head_holds (3021-3143) reads the head commit verified, lists from hashed tree bytes, reads recorded blobs verified. Ten `_no_changes_refuses_*_not_matching_its_id` / `_hidden_only_while_listed` / `_subtree_hiding_a_deleted_path` rows pass; control A fails them with `got Ok("No changes to push to remote repository.")` |

#### Roadmap success criteria

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| SC1 | High-entropy strings and raw Base64 tokens flagged before staging | VERIFIED | `git diff --quiet b8c54e9 HEAD -- src/sanitizer src/template` exit 0 (control: same over src/sync exit 1); full suite green |
| SC2 | Outbound commit inspection catches gitleaks categories across committed blobs, rolls back | VERIFIED | Committed gate scans every changed blob read by verified id (2887-2909); DEF-10 rows incl. `test_post_commit_gate_blocks_gitleaks_only_category`, `..._rolls_back` pass; no route tried published a token or an unvalidated blob |
| SC3 | Path parameterization on word and punctuation boundaries only | VERIFIED | Regression only: code unchanged since b8c54e9; tests pass |
| SC4 | Templated tokens substitute back on initialization | VERIFIED | Regression only: code unchanged since b8c54e9; tests pass |

#### Plan must-haves, 02-22 to 02-28

| Plan | Status | Evidence |
|------|--------|----------|
| 02-22 (id check) | VERIFIED | Truths hold via 02-24's stronger form; artifacts `run_bounded_with_input`, `read_verified_object` present; `--literally --no-filters`, no `-w`; test_read_verified_object_checks_bytes_against_the_id asserts the check wrote nothing; SHA-256 and abbreviated-id tests pass; Cargo.toml/Cargo.lock unchanged since 4f9f043 |
| 02-23 (DEF-11/12 rows) | VERIFIED | DEF rows of ARCHITECTURE and 02-20-PLAN byte-identical (diff exit 0, re-checked after 95e88de); NOT rows unchanged since ab5dc34 and since 597921d (diff exit 0; control: DEF rows since ab5dc34 differ, exit 1); stored mutation output missed=0, caught=35 |
| 02-24 (hashed listing, WR-500/501/502) | VERIFIED | `verified_tree_listing`, `parse_tree_object`, `first_path_under` present and wired (verify.artifacts 4/4, key-links 2/2); swap rows pass, fail under control A; `test_fetched_head_holds_refuses_root_tree_not_matching_its_id` fails under control A (`a root tree not matching its id must be refused`); root push rows assert `git status failed` with a not-held control |
| 02-25 (base-side DEF-09) | VERIFIED | Change list from `listing_diff` over two verified listings (2868-2869); `test_committed_gate_refuses_base_tree_not_matching_its_id` and the two push rows pass, fail under control A; `test_listing_diff_matches_diff_tree` passes |
| 02-26 (rows, controls) | VERIFIED | Rows as above; stored mutation output missed=0, caught=62 |
| 02-27 (walk bound, WR-600) | VERIFIED | ListingBudget (3379-3417) shared by both listings (2740, 2741, 2801-2806) and the empty-status listing (3061-3062); take() before entries are pushed (3302); check_time() before each tree read (3277); listing_diff checks the deadline in both loops. Control B fails all 8 limit tests; control C fails the 3 walk-deadline tests; repeated-path check runs before listing_diff (2843 before 2868) |
| 02-28 (split tests, DEF-09/10) | VERIFIED | `test_listing_diff` gone, 12 `test_listing_diff_*` and 4 `test_verified_tree_listing_*` exist and pass; stored mutation output missed=0, caught=43; no .cargo/mutants.toml |
| 02-01 to 02-21 | VERIFIED (21) | Regression: full suite green; 02-13 and 02-19 groups, FAILED last time, now pass (gaps above) |

#### Prohibitions

| Plans | Count | Status | Evidence |
|-------|-------|--------|----------|
| 02-01 to 02-21 | 48 | VERIFIED | The two FAILED last time (02-13 Ok without validated content, 02-19 Ok on empty status) now hold; others regression, unchanged code paths |
| 02-22 | 5 | VERIFIED | Ok-meaning rules (control A); legitimate pushes (no-change publish rows, gc'd-remote packed row, SHA-256) pass; no write while checking (no `-w`, asserted); refusals name record/staged paths (first_path_under); no NOT row widened |
| 02-23, 02-26, 02-28 | 10 | VERIFIED | Stored control tables and mutation outputs (not re-run, see limits); 02-CONTEXT.md and plans 02-01..02-15 unchanged since b8c54e9; NOT rows unchanged; DEF rows identical in plan and doc |
| 02-24 | 6 | VERIFIED | Swap rows; honest listings byte-identical to ls-tree (SHA-1, SHA-256); no tree text in refusals; NOT-10 not widened; RED gate on 02-22 has a recorded operator override (STATE.md 2026-11-04) |
| 02-25 | 4 | VERIFIED | Base-side rows; listing_diff byte-identical to diff-tree; refusals name GATE_REL, not hidden.repo |
| 02-27 | 6 | VERIFIED | NOT rows unchanged; fixed texts (LISTING_TOO_LARGE, LISTING_PAST_DEADLINE) with no tree text; seams `cfg(test)` only (listing_budget 616-627, read_blob_by_id 3152-3155); limits far above this repository's measured listing |

All test-tier; none judgment-tier, so no prohibition routes to a human sign-off.

#### Derived truths

| Truth | Status | Evidence |
|-------|--------|----------|
| A push that returns Ok has published the validated content | VERIFIED | Was FAILED via CR-400; closed (control A re-opens it) |
| A hook cannot add an unbound name to the published tree | VERIFIED | CR-301 rows; base-side hidden.repo rows; slash-named entry probe below |

**Score:** 113/113 (SC 4; plan groups 28; prohibitions 79; derived 2). 0 present but behaviour-unverified.

#### Review findings for 02-27 and 02-28 and earlier open items

Classified by the closed list's rule in docs/ARCHITECTURE.md section 3.

| Finding | Ruling | Evidence |
|---------|--------|----------|
| WR-700 | Fixed (57ed03a) | Wall-clock asserts removed; refusal text still decides; test passed in both full runs here |
| IN-700 | Fixed (5f64809) | `diff_refusal` pure mapping, pinned by `test_diff_refusal_names_each_defect`; refactor preserves texts (diff read) |
| IN-701 | Fixed (d69322b), comment only | push_tree_entries and ListingBudget docs now say the deadline stops new reads; not a DEF failure (push still refuses) |
| IN-702 | Not taken; Info | Refusal names the fetched head when the commit's listing used the shared budget; fails closed |
| IN-703 | Fixed (e0e2d4c), comment plus a pinning test | Probed here with plain git: a root entry literally named `a/x` lists byte-identical to an honest `a/x`, pushes, clones (exit 0) and checks out the same file; fsck warns `fullPathname`. Control: honest tree clones the same. No new path text is published; Info |
| IN-704 | Fixed (95e88de), wording only; Info | DEF-09 now says the deadline covers both listings and the list of changes, not the change loop's blob reads, and is checked before each tree is read; true against the code (see Refresh). 02-REVIEW-DISPOSITION.md (550613b, written before 95e88de) still records IN-704 as `open` |
| WR-400 | Warning, open, not a goal gap | ensure_remote_repo_for_push unchanged since the previous report, which reproduced it; it fails closed (a push from a second directory whose `../x` names another repository), names the wrong cause, persists until the cache is removed. Not a DEF-15 failure: publishing there would build on another repository's head |
| IN-400..IN-403, IN-300, IN-301 | Info / open, unchanged code | stage_publication, ensure, src/main.rs and tests/ unchanged since ab5dc34; rulings of the previous report stand (IN-401 is a DEF-02 wording overclaim; no bypass, and control D shows the id check alone now refuses replace-ref reads) |

#### Prior negative controls at `aed98b0`

The prior verifier used a scratch `git archive` copy with its own target directory, ran the full nextest suite for each mutation, and reverted each mutation.

Unmodified copy: 598 passed, 0 failed.

| Mutation | Failed | Result |
|----------|--------|--------|
| A: id comparison never refuses (`if false && printed != oid`) | 26 | Every DEF-11/DEF-12 id row, both modes, the base-tree, swap, root and read_verified_object tests; push rows fail on `got Ok(...)`, i.e. CR-400 re-opens |
| B: budget never taken (`budget.take` removed) | 8 | All record- and byte-limit tests; the just-under production row still passes, as it should |
| C: walk deadline never checked (`check_time` removed) | 3 | The commit-listing, carried-deadline and empty-status deadline tests; listing_diff's own deadline tests unaffected, as expected |
| D: `--no-replace-objects` dropped from both cat-file reads (successor of 02-21 rows 10, 11) | 12 | All fail closed: refusals become `does not match its object id`; no Ok where a refusal was expected, so the id check alone also stops replace refs |

#### Prior re-run of the 02-21 control rows

Rows 10 and 11 name the `diff-tree`/`ls-tree` reads plan 02-24/02-25 removed; superseded, replaced by control D.
Rows 29, 34, 35, 36, 37, 38, 39, 40, 43: every test name in each row failed. Extra failures are only tests
added by plans 02-22..02-28 whose control halves assert the removed refusal (e.g. under row 43 the
`_no_changes_refuses_blob_not_matching_its_id` control gets `Ok("No changes ...")`), read at their panic sites.

| Row | Row's names | Failed | Extras |
|-----|-------------|--------|--------|
| 29 | 24 | 24 | 0 |
| 34, 35 | 6 each | 6 each | 0 |
| 36, 37 | 9 each | 9 each | 0 |
| 38 | 12 | 24 | 12 newer empty-status id/deletion rows |
| 39 | 3 | 3 | 0 |
| 40 | 3 | 7 | 4 newer deletion-hidden rows |
| 43 | 9 | 18 | 9 newer empty-status id rows and the root-tree row |

#### Required artifacts

| Plan | `verify.artifacts` | `verify.key-links` |
|------|--------------------|--------------------|
| 02-22 | 2/4, exit 1: `listed_tree_ids`, `verify_ancestor_trees` missing | 1/2, exit 1: `verify_ancestor_trees(` |
| 02-23 | 3/3, exit 0 | 2/2, exit 0 |
| 02-24 | 4/4, exit 0 | 2/2, exit 0 |
| 02-25 | 1/1, exit 0 | 2/2, exit 0 |
| 02-26 | 3/3, exit 0 | 2/2, exit 0 |
| 02-27 | 4/4, exit 0 | 3/3, exit 0 |
| 02-28 | 3/3, exit 0 | 2/2, exit 0 |

02-22's misses are superseded, not missing work: plan 02-24 (operator answer `Plan 02-24: both`, 2026-11-04)
removed both functions and checks every tree from the root inside `verified_tree_listing`; the 02-22 tree
rows pass and fail under control A. The todo already records that 02-22's verify commands describe
superseded code.

#### Key link verification

| From | To | Status | Details |
|------|----|--------|---------|
| gate reads | read_verified_object | WIRED | All blob/tree/commit reads of both routes; none bypass it |
| read_verified_object | run_bounded_with_input | WIRED | via run_local_with_input (3200) |
| verified_tree_listing | parse_tree_object | WIRED | 3288 |
| validate_committed_tree | listing_diff | WIRED | 2868, with the budget's deadline |
| listings | one ListingBudget per gate call | WIRED | 2740 shared by 2741 and 2801; 3061 |
| repeated-path check | before blob reads | WIRED | tree_listing_blobs 2843 before listing_diff 2868 |
| **stored blob bytes** | **the blob id** | **WIRED** | Was NOT WIRED (CR-400) |

#### Data-flow trace

Not applicable: no rendered dynamic data.

#### Behavioral spot-checks

| Check | Result |
|-------|--------|
| Full suite in the repository, `cargo nextest run --workspace --no-fail-fast --run-ignored all` | 598 passed; 1 failed: `test_dump_parity_corpus`, the ignored parity dumper that needs UDE_PARITY_DIR (forced on by `--run-ignored`, not a defect). Without it in the copy: 598 passed |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo machete`, `cargo deny check advisories bans sources` | all exit 0 |
| DEF test names | 275 distinct (278 occurrences), each defined exactly once (control: an invented name counts 0) |
| Debt markers in src/sync/mod.rs, src/process.rs, docs/ARCHITECTURE.md | 0 (control: a planted FIXME counts 1) |
| Repository state after runs | .git/config and .git/index hashes unchanged; `git status` unchanged |

#### Probe execution

No `scripts/*/tests/probe-*.sh` is declared by plans 02-22 to 02-28. Not applicable.

#### Requirements coverage

| Requirement | Status | Evidence |
|-------------|--------|----------|
| SEC-01 | SATISFIED | SC1 |
| SEC-02 | SATISFIED | SC2 |
| SEC-03 | SATISFIED | SC3 |
| SEC-04 | SATISFIED | SC4, and the Ok-meaning prohibitions filed under SEC-04 now hold |

All four claimed by plans; none orphaned. REQUIREMENTS.md is inconsistent with itself (SEC-04 checked and
"Complete", SEC-01..03 unchecked and "Gaps Found"); not edited here.

#### Anti-patterns found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| docs/ARCHITECTURE.md | DEF-02 | "Every gate read ... past replace refs" | Info | IN-401; staged gate's reads do not; binding gate does |
| src/sync/mod.rs | 1262-1266 | Refusal blames a hook | Warning | WR-400 wrong cause |

#### Human verification required

None. No judgment-tier item, no visual or external-service behaviour in scope.

#### Operator decisions pending on 2026-11-05

- T-02-60, T-02-61, T-02-64, T-02-65, T-02-67: still "pending the operator, not accepted" in 02-15-PLAN
  `## Operator answers`. That table says an unanswered row stays OPEN and does not hold up the phase.
- 02-SECURITY.md was regenerated by `/gsd-secure-phase` (ead78f6): verified, threats_open 0, the same five
  low threats OPEN pending the operator and not in the Accepted Risks Log. Its own approval line says it is a
  grep-depth audit that cannot see bypasses; behaviour under attack rests on this report's controls.
- 02-REVIEW-DISPOSITION.md lists IN-704 as `open` although 95e88de fixed it. The record is stale, not the code.

#### Gaps summary

None. The single cause of the previous two gaps (gate decisions taken from stored bytes not checked against
their ids) is closed on both routes, and the follow-on channels (swap between reads, base-side tree, walk
size and time) are closed with tests that fail when the checks are removed.

#### Evidence limits

- Forgeries were made by test steps, not by an installed hook through `ude sync push`. Packed objects were not
  forged; the claim that the check covers them rests on hashing `cat-file`'s output, not on a run.
- Local bare remotes, git 2.56.0, Linux only (NOT-12).
- Each control shows the named tests depend on that check; it does not show the list of channels is complete.
  CR-400 was exactly a channel earlier tests could not see.
- The 02-23, 02-26 and 02-28 control tables and mutation runs were read from stored files, not re-run. The
  production code they covered changed afterwards only by comments and by the behaviour-preserving
  `diff_refusal` extraction (5f64809), which no mutation run covers; a unit test pins its texts.
- Memory under a single very large tree object, the `verified` map and the change loop are outside the
  walk bound by 02-27's "Not claimed" section. Since 95e88de the closed list says the change loop's blob reads
  are outside the deadline; it still says nothing about memory outside the record and byte limits. Not run.
- The refresh re-checked documents and code by reading and diffing them; it ran no test. The suite and control
  results are the 597921d run's, valid because src/, tests/, Cargo.toml and Cargo.lock are byte-identical.
- Clippy's result was a cached replay at unchanged sources, not a fresh analysis.
- The slash-named entry probe ran with plain git, not through UDE.

---

_Verified: 2026-11-05T04:13:41Z (refresh; full run 2026-11-05T03:51:18Z)_
_Verifier: Claude (gsd-verifier)_
