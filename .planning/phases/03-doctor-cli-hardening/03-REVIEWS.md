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

## Process notes

- 2026-11-21: this round's replan (`/gsd-plan-phase 3 --reviews`) ran outside DevFlow by operator choice, because DevFlow's Plan stage has no `--reviews` route (denniyahh/devflow#250). Later stages are meant to run through DevFlow.

## Plan-Revision Conflicts

<!-- gsd:plan-revision-conflicts:start -->
<!-- gsd:plan-revision-conflicts:end -->
