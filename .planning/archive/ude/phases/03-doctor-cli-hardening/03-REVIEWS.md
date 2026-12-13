---
phase: 03
review: external
lens: adversarial
round: 1
tier: A
date: 2026-11-21
target_commit: 81888fd
lanes:
  agy: "gemini-4-neon-high, exit 0, 46 citations"
  codex: "gpt-6.2-sol high, exit 0, 20 citations"
  pi: "deepseek-flash, exit 0, 31 citations"
---

# Phase 03 Plan Review — adversarial, round 1

Verification: each finding below marked **verified** was checked by the orchestrator against the snapshot source or plan text; **plan-text** means confirmed from the plan wording only; **unverified** means the reviewer's claim was not reproduced. Raw lane outputs were not committed.

## Critical

- [ ] **R1 — TypeSafe verdict is not bound to the bytes push publishes (TOCTOU).** `src/main.rs:1080` reads AGENTS.md for evaluate_drift; `push_updates` re-reads it at `src/sync/mod.rs:1793`. `allow_agent_rules` is a bare bool. An edit during the up-to-15 s/60 s call is published under the earlier verdict; an override file created in the window makes the "is published" line false. Plans 03-05/03-06 have no row for it. Fix direction: bind the authorisation to a digest of the evaluated bytes and have push refuse (exit 1) when the bytes it stages differ. *Found by all three lanes; verified.*
- [ ] **R2 — Response content still reaches stderr.** 03-05-PLAN.md:118 keeps "other choices map as today", i.e. `Uncertain(other.to_string())` (`src/semantic/mod.rs:177`), which 03-05-PLAN.md:120 prints verbatim — violating the prohibition at 03-05-PLAN.md:37. The body-marker test (03-05-PLAN.md:146) only covers the parse-error path. Also: `{runner_name}` in the margin message is a response key, and 03-05-PLAN.md:151 does not require `probabilities` to hold exactly the three names (an extra key is ignored or, with a NaN, swallowed by f64::max). Fix direction: unknown choice → fixed reason with no response text; reject any key set other than the three; add a valid-JSON BODY_MARKER row for the unknown-choice path. *codex F4, agy F-01; verified.*

## Major

- [ ] **R3 — The send predicate ignores push Gate 2 and sends unparameterized text.** typesafe_send_refusal (03-06-PLAN.md:126) allows LocallyModified, but push skips it when the upstream template has logic (`src/sync/mod.rs:1753-1761`), so text is sent for a file that will not be published (contradicts 03-06-PLAN.md:30), and a policy_shift on it aborts the whole push. The local text is sent raw (`src/main.rs:1100`), before push's home/XDG parameterization, so home paths go to the API. Fix direction: refuse when template_has_logic is true; send the parameterized text. *codex F2, agy F-02; verified.*
- [ ] **R4 — Score checks accept inconsistent or out-of-range values.** authorize_benign never compares `confidence` against `probabilities` (RESEARCH:150 gives the relation), so confidence 0.99 with p_benign 0.62 publishes; the plan's own positive control (0.60/0.30/0.10 with confidence 0.90, 03-05-PLAN.md:143, :27) is such an inconsistent response. The 0..1 range check covers only probabilities, so confidence 1.2 passes (03-05-PLAN.md:25 vs :117/:151). "0..1" is ambiguous about 1.0 and no row tests 1.0, so a mutant on the upper bound survives plan 03-07. The margin e2e row (03-05-PLAN.md:27, :147) does not pin a confidence. Fix direction: range-check confidence; require reported confidence to agree with the confidence derived from p_max within a stated tolerance (fail closed otherwise); make fixtures self-consistent; add 1.0 rows. *pi C1/C2, codex F3, agy F-04; plan-text.*
- [ ] **R5 — Deleting AGENTS.md under --force is published while the plan says it is not a candidate.** LocalDeleted reaches `deletions.push` (`src/sync/mod.rs:1783`) when allow_agent_rules is true, but 03-06-PLAN.md:126 prints "not a publish candidate (LocalDeleted)". No row covers a deletion. *pi C3; verified.*
- [ ] **R6 — Silent paths with no stated reason.** With TYPESAFE_API_KEY unset the block at `src/main.rs:1055` prints nothing; under --force the rules publish with no notice (03-06-PLAN.md:129 describes only the non-force case). A non-UTF-8 or unreadable AGENTS.md, or a missing upstream template, falls through the let-chain at `src/main.rs:1076-1084` with no message once the inequality gate is removed. Fix direction: one stated line for every non-evaluated outcome, tested with and without --force. *pi C4, agy F-05; verified.*
- [ ] **R7 — The signer parser does not match what OpenSSH accepts.** 03-01-PLAN.md:197 only checks that option values are quoted; codex probed `ssh-keygen -Y match-principals`: `valid-before="not-a-date"` is rejected by OpenSSH but would Pass (violates 03-01-PLAN.md:38). agy: tokenizing quotes across the whole line rejects valid lines whose trailing comment holds a `"`, and accepts an empty quoted principal `""` (unverified against ssh-keygen). Fix direction: stop tokenizing at the key body; validate valid-after/valid-before time formats and non-empty principals; add each as an ssh-keygen-probed row. *codex F5 (probed), agy F-06 (unverified).*
- [ ] **R8 — Hook disk-metadata errors are lost.** 03-04-PLAN.md:92 keeps the error text but the signature at :122 is `Option<bool>`; the retained checks at `src/audit/mod.rs:282-286` turn a metadata error into "Missing hook" or "empty" (exit 1), not Fail (exit 2, D-02). *agy F-09; verified.*
- [ ] **R9 — CLI-04 says "all subcommands", but exit-0-on-failure paths remain unplanned.** **Operator decision (2026-11-21): add them to this phase** — plan the init git results, the push save-state failure and `--format` validation; do not defer. `ude init` discards three git results (`src/main.rs:499,513,528`); push exits 0 after failing to save state (`src/main.rs:1283-1290`); `--format` is an unvalidated String (`src/cli/mod.rs:53`, `src/main.rs:48`), so `--format yaml` exits 0. Either plan them or record an explicit deferral. The 03-07 mutation regexes also omit typesafe_not_authorised_line and the audit functions that map failures to Fail. *agy F-10; verified.*
- [ ] **R10 — Non-repository unit tests are not hermetic.** 03-03-PLAN.md:160-163 run git in a temp dir expected to be "not a repository", but run_bounded/prepare_command set no GIT_CEILING_DIRECTORIES (only `src/process.rs:452`); with TMPDIR inside any checkout git finds the enclosing repo. The same applies to 03-02's non-repository e2e row after 03-03 switches to rev-parse. Fix direction: make the temp dir stop discovery itself (e.g. a `.git` file pointing at a missing gitdir) or set the ceiling on the spawned command. *agy F-08, pi S1; mechanism verified.*
- [ ] **R11 — Optional-tool Info tests are vacuous on a full workstation.** `which()` reads the live PATH (`src/audit/mod.rs:81-93`); 03-02 never controls PATH, so on a host with all five tools the tests pass before the change. Fix direction: run the doctor subprocess with a PATH lacking an optional tool (and one lacking git for Fail). *agy F-07; verified.*

## Minor

- [ ] **R12** — 03-02-PLAN.md:32 exits 0 for Overridden/MissingUpstream/Unmanaged while D-05 (03-CONTEXT.md:39) says "any managed file not in sync"; state the reading in the plan's decisions with its reason (pi C5).
- [ ] **R13** — The local-only branch of typesafe_send_refusal is unreachable from its only call site (push_boundary of AGENTS.md is ForceOnly); keep it but do not cite it as delivering SEC-05's local-only clause (pi C7).
- [ ] **R14** — Re-baselined sync-status exit assertions (03-02-PLAN.md:178) need a mechanical check: each changed assertion names the status that makes it 1, asserted in the test, not only in SUMMARY (pi C8).
- [ ] **R15** — Worktree-scoped include.path (extensions.worktreeConfig, used by templates/projects/agents/scratch/new-worktree.sh:77) is invisible to `git config --local`; already deferred at 03-03-PLAN.md:228 — keep the deferral but say doctor will warn there (agy F-08b).
- [ ] **R16** — Suspected, unverified: TYPESAFE_API_KEY stays in curl's environment although the key travels on stdin (agy S-01); `check_secrets` passes an empty path so path-scoped gitleaks rules never fire on the upstream template (pi S3).

## Not carried

- macOS `BaseDirs::config_dir()` ignoring XDG (agy S-02): speculation, no macOS target in this phase.
- NaN/infinity rows unreachable through serde (pi S4): the rows exist for mutation coverage; no change.


# Round 2 — adversarial, 1325b9c (2026-11-21)

Lanes: agy gemini-4-neon-high exit 0, 53 citations; pi deepseek-flash exit 0, 23 citations; **codex DROPPED** (usage limit, retry after 2026-11-23) — this round ran on two lanes.

## Critical

- [ ] **R17 — Probabilities are never required to sum to 1.** 03-05-PLAN.md:160 checks each value in 0..=1 but not the sum, so {benign 0.9333, project_exception 0.73, policy_shift 0.73} with confidence 0.90 passes every check (margin 0.2033, derived 0.89995, agreement 0.00005) and publishes; the derived-confidence formula and RESEARCH F3 hold only on a normalised distribution. Fix direction: fail closed unless |sum − 1| ≤ a named tolerance; add this row. *agy F1; plan-text verified (no sum check in 03-05).*
- [ ] **R18 — LocalDeleted ignores push Gate 2, so the deletion messages can be false.** `push_updates` applies template_has_logic to LocallyModified **and** LocalDeleted (`src/sync/mod.rs:1753-1761`), but 03-06-PLAN.md:131-132 passes template_has_logic only for LocallyModified and prints "under --force the deletion is published" (03-06-PLAN.md:27) — push then skips it and exits 1. Without --force the "published only with --force" advice contradicts `src/main.rs:854-857`. Fix direction: compute template_has_logic for LocalDeleted too; its own message; e2e rows with a logic template, with and without --force. *pi C1, agy F3; verified.*

## Major

- [ ] **R19 — Init's include.path step now hard-fails a valid multi-include repo.** `git config --local include.path ../.gitconfig` exits 5 when include.path already has several values (reproduced, git 2.56.1); 03-09 routes it through run_git_step → exit 2 after templates are written. Fix direction: skip when ../.gitconfig is already among the values (`--get-all`), else `--add`; row with two existing includes. *agy F2; reproduced.*
- [ ] **R20 — 03-09's init fixture never reaches the git steps.** Init registers git config only when `<project>/.git` exists (`src/main.rs:490`); GitFixture is not a repository and project_with_local_templates returns a child dir, so the lock rows (03-09-PLAN.md:118) cannot fail and the controls prove nothing. Fix direction: `git init` at the project path in the fixture and assert the step ran. *pi C2; verified.*
- [ ] **R21 — 03-06's classification runs unconditionally and first.** 03-06-PLAN.md:132 runs scan_project "whatever TYPESAFE_API_KEY says" and prints a TypeSafe skip line on any scan error, contradicting 03-06-PLAN.md:221 ("prints nothing new" without TypeSafe); it adds a second full scan per push; it makes the existing symlink refusal unreachable (scan_project refuses symlinks first, `src/sync/mod.rs:896,904`); and 03-06-PLAN.md:222's "missing template only by race" is false (`src/sync/mod.rs:786-787` gives LocallyModified with no ancestor and no template). Fix direction: classify only when the key is set; keep the symlink message reachable or retire it explicitly; add the missing-template row. *pi C3, agy F5; plan-text + code verified.*
- [ ] **R22 — The signer parser still disagrees with OpenSSH 10.6p2.** agy probed: `namespaces="a"b"c"` passes the plan's rule but OpenSSH exits 252; `namespaces="a\"b"` and empty comma items (`cert-authority,,namespaces=…`, `,cert-authority`) are accepted by OpenSSH but rejected by the plan; principal fields `,` and `a"b"c` can never match. The probe treats exit 210 (no principal matched) the same as 252 (parse error), so a mismatched-principal row can mask a syntax disagreement. Fix direction: implement OpenSSH's option grammar (backslash-escaped quotes, empty items skipped, quote only at value boundaries) and require exit 252 for reject rows; add these rows to the fixture. *agy F4 (probed by reviewer, not re-run here).*

## Minor

- [ ] **R23** — 03-06 removes the last production caller of check_secrets/SanitizationResult; in this binary-only crate clippy -D warnings then fails on dead code in `src/sanitizer/mod.rs`, which is not in files_modified; and the doc at `src/sanitizer/mod.rs:206-209` goes stale. Decide removal vs #[cfg(test)] and list the file (agy F6, pi C4).
- [ ] **R24** — More exit-0-on-failure paths under the operator's "add them" decision: init's scan_project failure (`src/main.rs:653-659`) and ancestor read error (`src/main.rs:597`); an unreadable or invalid `.ude.toml` silently ignored (`src/main.rs:738-740`); and a no-op remote push on read-only `.ude/` would print "Published to the remote, but the sync state could not be saved" (exit 2) when nothing was published (`src/sync/mod.rs:1996`). Plan them or record each deferral (agy F7).
- [ ] **R25** — Mutation gaps: thresholds compared with SCORE_TOLERANCE survive `>=`→`>` mutants on every planned row; the push_updates digest enforcement site is outside 03-07's regex. Add exact-edge rows and the call site to the regex (agy F8).
- [ ] **R26** — The probe for the agreement check treats any non-zero exit as reject; the plan tells the executor to "follow OpenSSH" on disagreement, so a future row with another principal records a phantom reject (pi S2). Fold into R22's exit-code rule.
- [ ] **R27** — No SEC-05 row runs push against a remote cache checkout (different root_template_dir, EOL style for the 03-08 digest); add one remote row in 03-08 (pi S3, unverified).
- [ ] **R28** — ROADMAP progress table still says `0/7` for Phase 3 while the plan list has 9 (`.planning/ROADMAP.md:224`); `state.planned-phase` did not update it (agy F7; verified). Correct through GSD tooling if a verb covers it.

## Needs live evidence (not a plan defect yet)

- **R29** — The agreement check assumes TypeSafe's confidence equals (3·p_max − 1)/2 within 0.01 (docs citation only; 03-05-PLAN.md:231 records no live call). If live answers do not satisfy it, every real benign verdict fails closed and agent rules can never publish with a key set, while all synthetic tests pass. The repo's own fixture (`src/semantic/mod.rs:255-266`, 0.92/0.08 with 0.89) sits right at the tolerance. One recorded live call would settle it (pi S1).


# Round 3 — adversarial, c794116 (2026-11-21, final Tier A round)

Lanes: agy exit 0, 46 citations; pi exit 0, 26 citations; **codex DROPPED** (usage limit until 2026-11-23). **No critical finding from either lane.** pi re-probed the R22 grammar on OpenSSH_10.6p2 and confirmed R3, R5, R16, R18, R21, R22, R23 and R28 closed.

## Major

- [x] **R30 — After-push "published" lines are false under `--pr`.** 03-06-PLAN.md:167 prints after `push_to_remote` returns Ok, but with `--pr` Ok means a proposal branch was pushed and nothing was published (`src/main.rs:1263` `if !pr`, :1293). 03-10 already excludes --pr for its own line. Add the --pr case and a row. *pi C1; verified.* **Fixed:** 03-06-PLAN.md:29 (contract), :160 (unit rows with pr), :162 (e2e test_typesafe_after_push_line_is_absent_under_pr with a non-pr control), :166 (pr in typesafe_after_push_line).
- [x] **R31 — Home paths reach the API when the root cannot be parameterized.** `is_parameterizable_root` is false for HOME=/ (`src/sanitizer/mod.rs:135-140`), so 03-08's "no home or XDG path reaches the API" (03-08-PLAN.md:24, :35) is false in a container; row (e) uses a normal home. Fix: state the claim's scope or refuse to send when the root is not parameterizable; add a HOME=/ row. *pi C4; verified.* **Fixed:** 03-08-PLAN.md:25 and :30 (truths), :152 (HOME=/ rows (g), (h) and test_unparameterizable_root_rows), :158 (fail-closed refusal before publish_bytes); threat T-03-34.
- [x] **R32 — 03-06's unreadable-file contract contradicts the code.** scan_project reads both files first (`src/sync/mod.rs:896,904`) and fails on EACCES, so unreadable AGENTS.md or template ends in "could not classify" and exit 2, not the planned not-authorised line with exit 1/0 (03-06-PLAN.md:29); the template_has_logic Err arm also exits 2. :133 and :135 disagree on arm order and wording. Fix: make 03-06:29 match (exit 2 for read failures) and add rows. *agy F3; plan-text + code verified.* **Fixed:** 03-06-PLAN.md:29 (contract: read failures exit 2), :133 (one order and wording; old :135 removed), :134 (template_has_logic Err arm and classification exit 2), :161 rows (k), (l).
- [x] **R33 — set_executable becomes fatal for a template the tree does not ship.** `materialize_template` returns Ok without writing when the source is missing (`src/main.rs:1718-1720`), and all three callers then call set_executable; 03-09 makes NotFound an Err → init exits 2 on partial template trees. Fix: materialize_template returns whether it wrote; chmod only then. *agy F2; plan-text + code verified.* **Fixed:** 03-09-PLAN.md:119 (row (f)), :122 (set_executable_if_written rows, the real chmod failure), :129 (materialize_template returns whether it wrote); threat T-03-35.
- [x] **R34 — 03-10 row (a) cannot reach the read it tests.** After a successful init the file is recorded and skipped (`src/main.rs:548-550`); a 0o000 untracked file fails at write first. Use an untracked 0o200 file (as `tests/e2e_lifecycle.rs:5028`). *agy F1; reviewer-verified.* **Fixed:** 03-10-PLAN.md:114 (row (a): never-initialised project, 0o200 mise.toml).
- [x] **R35 — Score checks lack signed-direction controls.** No row has sum < 1 or confidence < derived, and no Ok row inside the sum tolerance, so dropping `.abs()` or zeroing the tolerance survives. Add the three rows. *agy F6; plan-text.* **Fixed:** 03-05-PLAN.md:161 (reported-below-derived rows), :163 (below-1 sum and in-tolerance sum rows).
- [x] **R36 — OpenSSH's option quoting treats any `\"` as an escaped quote; a backslash does not escape a backslash.** `namespaces="foo\\"` is rejected (252) by OpenSSH but would Pass; `namespaces="foo\\"bar"` is accepted but would be Critical. Match OpenSSH's preceding-byte rule; add both rows to the fixture. *agy F5; probed by reviewer.* **Fixed:** 03-01-PLAN.md:196 (three new fixture rows, 53 rows), :207 and :210 (preceding-byte rule; principals read a backslash as literal), :223-224 and :231 (gate at 53 rows); re-probed on OpenSSH_10.6p2.
- [x] **R37 — The R29 live answer can confirm nothing.** A trivial edit returns p_max ≈ 1.0, where every candidate confidence formula gives 1.0. Require the recorded answer to have p_max in 0.80–0.98 (an edit chosen to be borderline). Also: 03-05 keeps `autonomous: true` with an operator precondition, and Task 2 has no automated check that the file exists. *agy F4, pi C2; plan-text.* **Fixed:** 03-05-PLAN.md:12 (autonomous: false), :17 and :22 (borderline edit, p_max 0.80-0.98), :113 (precondition moved to Task 1), :181 (automated live-answer check with a negative control).
- [x] **R38 — D-21 in 03-CONTEXT.md still names the 0.90/0.30 positive control, which the R4/R17 checks now make impossible.** A verifier reading CONTEXT fails a correct implementation. Needs the operator to amend D-21 or accept the plan's recorded change. *pi C3; arithmetic verified.* **Fixed:** 03-05-PLAN.md:251 (cites the amended D-21), :36 and :103.
- [x] **R39 — CLI-01's "comment metadata" clause is silently dropped.** REQUIREMENTS.md:29 says the parser validates comment metadata; 03-01 ignores comments (OpenSSH treats them as free text). Needs the operator to reword CLI-01 or define what is validated. *pi C6; verified.* **Resolved (operator, 2026-11-21):** CLI-01 reworded in REQUIREMENTS.md: the comment is free text, accepted as is.

## Minor

- [x] **R40** — The runner-up tie row (03-05-PLAN.md:159) cannot observe its assertion: 0.6/0.2/0.2 passes check_margin (pi C5). **Fixed:** 03-05-PLAN.md:160 (tie 0.4, 0.3, 0.3 fails the margin and names project_exception).
- [x] **R41** — hook_index_modes has no unit test, so 03-07's audit:: mutation run leaves `Ok(Vec::new())` alive (agy F7). **Fixed:** 03-04-PLAN.md:117 (audit::tests::test_hook_index_modes_rows), :131 (verify).
- [x] **R42** — A symlinked AGENTS.md now prints two skip lines; 03-06-PLAN.md:165-166 repeat one paragraph (pi S, speculation). **Fixed:** 03-06-PLAN.md:134 (a symlink refusal ends the TypeSafe block), :161 row (j); the duplicate paragraph is removed.

## Process notes

- 2026-11-21: this round's replan (`/gsd-plan-phase 3 --reviews`) ran outside DevFlow by operator choice, because DevFlow's Plan stage has no `--reviews` route (denniyahh/devflow#250). Later stages are meant to run through DevFlow.

## Plan-Revision Conflicts

<!-- gsd:plan-revision-conflicts:start -->
<!-- gsd:plan-revision-conflicts:end -->
