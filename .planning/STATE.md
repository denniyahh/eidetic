---
gsd_state_version: "1.0"
milestone: v0.1
milestone_name: Discovery and Version Control
current_phase: 11
current_phase_name: Optional monitoring and reconciliation
status: planned
stopped_at: Phase 11 context gathered
last_updated: "2027-01-02T17:19:51.790Z"
last_activity: 2027-01-01
last_activity_desc: Phase 10 complete, transitioned to Phase 11
state_head: 2f1b8f51641254ba69c0e7736a223b913755684e
progress:
  total_phases: 9
  completed_phases: 6
  total_plans: 50
  completed_plans: 35
  percent: 67
---

# Project State

## Project Reference

See [PROJECT.md](PROJECT.md), updated 2026-12-30, and the [milestone strategy](MILESTONE-STRATEGY.md).

**Core value** Developers can understand what changed and decide what to reproduce before modifying a target.

**Current focus** Semantic diffs and profile editing.

## Current Position

Phase: 11 (Optional monitoring and reconciliation) — READY TO EXECUTE
Plan: Not started
Status: Ready to execute
Last activity: 2027-01-01 — Phase 10 complete, transitioned to Phase 11
Progress: [███████░░░] 67%

## Decisions

- Use the repository planning root for Eidetic. Preserve inherited UDE history in the [archive](archive/ude/ROADMAP.md).
- End v0.1 at cloning previews. Target changes require a later reviewed plan.
- [Phase 06]: [auto] Use the fixture directory for the non-regular input control. — A directory exercises non-regular input on supported platforms without extra setup.
- [Phase 06]: [auto] Return an empty preview for an identical pair and reject a cycle-introducing proposal before rendering. — This preserves the read-only contract and prevents partial output for an invalid proposal.
- [Phase 06]: [auto] Cap each preview at 10,000 child entries and target path steps combined. — A small input can expand into millions of rows. The provisional cap bounds both sources of expansion before rendering.
- [Phase 06]: [auto] Use the prepared DevFlow phase worktree because origin/main does not contain the Phase 06 baseline.
- [Phase 06]: [auto] Execute waves sequentially because GSD detected a fork-base mismatch for executor worktrees.
- [Phase 06]: DevFlow operator denniyahh chose accept-token-boundary on question 18f167b4f4a8aa95. Callers supply non-secret intent. The CLI enforces token shape and size and redacts rejected input.
- [Phase 06]: [auto] Keep Phase 07 discussion outside the current DevFlow Code stage because this invocation is scoped to Phase 06.
- [Phase 06]: [auto] Reconcile Phase 06 evidence on workspace/denniyahh — Workspace owns planning records and feature/phase-06 retains the tested implementation and original evidence.
- [Phase 06]: [auto] Sync the merged Phase 06 code into the personal workspace — GSD verified the existing report after the workspace held both its covered code and planning records.
- [Phase 07]: [auto] Use a versioned, privacy-safe projection of reproducible content — Stable keys and explicit version compatibility keep order and capture metadata from producing false drift.
- [Phase 07]: [auto] Default to safe metadata and require separate retention and export choices — Retention and sharing have different consent boundaries.
- [Phase 07]: [auto] Verify Phase 07 with synthetic fixtures and property tests — Live collection begins in Phase 08.
- [Phase 07]: [auto] Keep the canonical fixture entry private and run properties in a dedicated CI job — The phase exercises the actual pipeline and its invariants while preserving the existing CLI.
- [Phase 07]: Operator denniyahh approved isolated DevFlow execution using its configured workspace/denniyahh base — The workspace contains the checked planning inputs. Publish code separately from origin/develop through a code-only feature branch.
- [Phase 07]: [auto] Execute sequential waves in the prepared DevFlow worktree — The fork base lacks the checked phase plans and the operator approved this workspace-based run.
- [Phase 07]: [auto] Keep the named Rust tests in a nested tests module — GSD detects actual test changes there for RED commits and the fixture selectors stay stable.
- [Phase 07]: [auto] Show unavailable coverage in both preview sides — Both renderers can report the same comparison when only one side observed a scope.
- [Phase 07]: [auto] Keep artifact decisions separate from retained payloads — The export can select bounded decisions without carrying bytes or content identifiers.
- [Phase 07]: [auto] Include deterministic witnesses in the generated privacy tests — Every prerequisite gets a negative case even with small generated case counts.
- [Phase 07]: [auto] Keep generated property failures out of the repository — Disable regression-file persistence while letting CI select the number of generated cases.
- [Phase 07]: [auto] Preserve observed scope coverage and pin the v1 key order — The two verified review repairs retain explicit unavailable rows and keep the established canonical bytes stable across declaration reorderings.
- [Phase 07]: [auto] Replay the twelve scoped implementation commits onto develop for the draft — The prepared DevFlow checkout contains workspace history. The signed code-only branch matches its runtime, tests, Cargo graph and CI files.
- [Phase 07]: [auto] Hand off to Phase 08 discussion after completing Phase 07 — The DevFlow Code invocation was scoped to Phase 07.
- [Phase 07]: [auto] Reconcile verified source and planning in the workspace before handing back to DevFlow — A matching clean handoff preserves the verification fingerprint and keeps planning commits on workspace/denniyahh.
- [Phase 07]: [auto] Include only before and after unresolved-observation presence in Changes exports so zero keyed counts can be interpreted without exposing identity details.
- [Phase 07]: [auto] Resolve the workspace merge with the shipped versions of the six divergent phase files because those exact bytes passed the full suite and GitHub checks.
- [Phase 08]: [auto] Give file-reading collectors their own time, size and entry limits in place of a child process — Research showed that the brew, mise and rustup listing commands can write files or run code, so D-07 is read as requiring isolation and bounds.
- [Phase 08]: [auto] Withhold systemd unit instance names, except autostart, and report the template — Instance names can contain private paths or account names. Showing more later is easier than removing it.
- [Phase 08]: [auto] Swap work between plans 08-02 and 08-03 so selection lands before the capped runner — This meets the file budget without forward references and makes the phase eight waves.
- [Phase 08]: [auto] Keep ScanEnv in src/scan/mod.rs — Tests need one constructor and the smaller layout avoids extra edits.
- [Phase 08]: [auto] Run plan 08-09 after 08-08 — 08-08 may delete variants that the 08-09 property target compiles by path.
- [Phase 08]: [auto] Execute Phase 08 sequentially in .worktrees/phase-08 on feature/phase-08 from workspace/denniyahh — The GSD default forks from main, which lacks the project code, and would replace the workspace branch at the repository root. This follows Phase 07.
- [Phase 08]: [auto] Keep LiveState without a type parameter until plan 08-04 adds a state that holds an identifier — Rust rejects an unused type parameter, and the scan side never names the type with one.
- [Phase 08]: [auto] Report a scope that no collector declared as failed — Only the five D-06 statuses can then be printed.
- [Phase 08]: [auto] Report a home directory that does not exist as failed with home-unknown — An unmounted home would otherwise read as removed contents, which D-06 forbids.
- [Phase 08]: [auto] Print NAME/SCOPE in the hint on a coverage row — The hint must leave out that row and no other. Item hints keep the collector name.
- [Phase 08]: [auto] Leave out an item whose manifest name is unsafe and count it as a withheld identity — That state has no other fact to keep.
- [Phase 08]: [auto] Store an empty version list as unknown — It names no version, and the contract version 2 encoding is costly to change later.
- [Phase 08]: [auto] Flag capped output as truncated when a read fails — Output that was not read to its end must not look complete.
- [Phase 08]: [auto] Report a collector whose thread cannot start as failed with collector-error — std::thread::spawn would panic and lose the whole report.
- [Phase 08]: [auto] Accept output that a background process held open only when the tool exited with an accepted status and the output is whole — src/process.rs reports a timeout, a held pipe, truncation and the exit status separately, so the unsafe cases can be told apart.
- [Phase 08]: [auto] Make rpm-ostree partial when rpm neither gives a version nor says a name is not installed — rpm also exits 1 when its database is broken.
- [Phase 08]: [auto] Report a Homebrew request as unknown when a receipt is missing or silent and no other receipt states a request — A scan must not claim or rule out a request that the provider did not state.
- [Phase 08]: [auto] Resolve the real home path inside each tool lookup — A stalled home must cost only the collectors that use it, not the whole scan.
- [Phase 08]: [auto] Compare Flatpak rows with the deployed applications by ID, architecture and branch and not only by number — Equal numbers can hide a missing application.
- [Phase 08]: [auto] Report applications on disk without a Flatpak repository as partial with count-mismatch — The scope is not empty, and the tool would create a repository if it ran.
- [Phase 08]: [auto] Keep the rustup scope complete when a linked toolchain has an unknown version — It was seen and is left unrun on purpose.
- [Phase 08]: [auto] Report the Flatpak user scope, rustup and mise as failed when they depend on a home that cannot be examined — Nothing below such a home can be called missing.
- [Phase 08]: [auto] Count each withheld unit instance in the coverage row next to the instance-withheld reason — The row would otherwise say that nothing was withheld.
- [Phase 08]: [auto] Report the projects scope as failed when no root could be read or the home is unknown — An empty partial scope would hide that nothing was read.
- [Phase 08]: [auto] Walk a root inside another root too and label its files by the outer root — The inner root reaches deeper, and each file must appear once.
- [Phase 08]: [auto] Leave refused roots out of the root numbers — Numbering them would let a label repeat part of an absolute path.
- [Phase 08]: [auto] Check --root even when the projects collector is excluded — A wrong path is then always an error.
- [Phase 08]: [auto] Key the fault matrix by collector and scope pair — A fault in one Flatpak scope must leave the other scope unchanged.
- [Phase 08]: [auto] Add an unsafe package name as a ninth private input of the marker test — No other listed input reaches the raw labels that the report control prints.
- [Phase 08]: [auto] Count an unsafe directory name as malformed and too many entries as oversized for the mise and projects collectors — These sources have names and entries but no file format.
- [Phase 08]: [auto] Reverse the records of the raw capture as well as the collector items in the order property — The live capture sorts its items before the encoding does, so shuffled items alone cannot detect a missing sort.
- [Phase 08]: [auto] Let the test screen reject one form of the marker and leave other rejected text to the identifier rules — The loss of either privacy check is then found.
- [Phase 08]: [auto] Check Flatpak rows on generated tables of three to seven fields — Edits of single bytes almost never add a field.
- [Phase 08]: [auto] Require a specification table row for each collector scope, coverage reason and status — The same names in the prose hid a missing row.
- [Phase 08]: [auto] Compare the documented time limit and evidence source of each collector with the registry — These values can then not fall behind the code.
- [Phase 08]: [auto] Document that the scan digest covers items and not coverage — Equal digests alone do not show that two scans read the same sources.
- [Phase 08]: [auto] Fix all eight Phase 08 review findings before verification — CR-01 breaks the coverage promise and the rest are small
- [Phase 08]: [auto] Refuse tools below /home, /var/home and /root as well as HOME and the Homebrew prefix — A deny list by HOME alone fails open when HOME is unset or points elsewhere, and the command tests need fake tools outside system directories
- [Phase 08]: [auto] Report Homebrew and mise links that lead outside their directory as items-unreadable — A complete row must not hide a skipped version; this replaces the documented mise gap
- [Phase 08]: [auto] Capture the Phase 08 summaries into MemPalace at phase close and not from the linked worktree — Drawers keep the source path, and the worktree is removed after the merge. The review fixes were already filed from there and need the same check
- [Phase 08]: [auto] Rename the ude binary to eidetic after the phase 08 PR merges, tracked in issue 15, to avoid conflicts with the open branch
- [Phase 09]: Rename the ude binary to eidetic (issue 15) before planning Phase 9, on a branch from origin/develop — Operator denniyahh agreed on 2026-12-28. No other branch is open, so Phase 9 is written with the new name
- [Phase 09]: [auto] Ship no ude alias with the eidetic rename — Issue 15 suggested none, and old project files stay readable without one.
- [Phase 09]: [auto] Do not read the old ~/.cache/ude cache — It only holds copies that are fetched again.
- [Phase 09]: [auto] Keep the old name in docs/REMEDIATION_PLAN.md — It is a historical record.
- [Phase 09]: [auto] Keep an existing .eidetic/.gitignore as it is — Only a user can have written it, and doctor reports a missing rule.
- [Phase 09]: [auto] Update the workspace text about the ude command after PR 18 merges, not before — The files then never describe a command that has not landed.
- [Phase 09]: [auto] Fix the intermittent loopback tests (issue 12) after the rename and before Phase 9 — Phase 9 relies on the full suite, and the fix touches fixtures that the rename changes.
- [Phase 09]: [auto] Preserve the rename build cache in the loopback worktree — The merged rename worktree can be removed cleanly and the next Rust checks can reuse its artifacts.
- [Phase 09]: [auto] Update links to the archived adversarial review — Existing references in the remediation plan and codebase map should still resolve after the verbatim move.
- [Phase 09]: [auto] Run the workspace suite with private loopback — The workspace still has the original TypeSafe fixtures, which can count unrelated host requests.
- [Phase 09]: [auto] Explicit local save — This preserves the no-setup scan and keeps collected data outside sync publication.
- [Phase 09]: [auto] Immutable capture ID with a profile pin — Equal item digests can carry different evidence, and later profile edits must leave the historical comparison reproducible.
- [Phase 09]: [auto] Explicitly name a saved snapshot — Stable names preserve the operator’s selected point of comparison.
- [Phase 09]: [auto] Publish a consistent committed view — A half-published update could overwrite the last good reference or make history unreadable.
- [Phase 09]: [auto] Advance only complete comparable scopes — A recovered collector can compare against its earlier complete result without treating an interruption as a removal.
- [Phase 09]: [auto] Retry just the affected observation within its budget — Other collectors can finish and the failure stays visible without unbounded scan time.
- [Phase 09]: [auto] Compare retained evidence and captured provenance — A4 and A5 require durable evidence and a stable comparison after later scans and edits.
- [Phase 09]: [auto] Use disposable stores and deterministic fault controls — Repeatable fixtures exercise recovery without retaining operator inventory or relying on timing luck.
- [Phase 09]: [auto] Track issue #20 independently and retain legacy-name reads — The sync override publication path is outside snapshot history, and removing legacy reads changes an existing compatibility contract.
- [Phase 09]: [auto] Correct the Phase 9 nextest module selectors — Projects, tools and packages declare tests under their production modules, so the original independently required filters could match no tests.
- [Phase 09]: [auto] Execute sequentially in the assigned DevFlow checkout and isolate code for publication from origin/develop — origin/HEAD lacks the phase baseline and workspace artifacts cannot ship.
- [Phase 09]: DevFlow operator chose retry signed commits on 18f614ed50c24753 — The signing agent was reachable on retry and cdc6799 includes the signature.
- [Phase 09]: DevFlow operator denniyahh chose close-out-manually on question 18f61d69989e8efd — Reconcile and verify the existing Plan 09-01 commits and worktree before writing its summary or opening Wave 2.
- [Phase 09]: [auto] Run the compiled Plan 09-01 lifecycle tests during manual closeout — The queued nextest build could not start, and the existing test harness ran the four exact Linux cases with the listing-enabled CLI.
- [Phase 09]: [auto] Inherit the active Codex model for sequential GSD dispatch — The saved Claude opus alias is unavailable to the active Codex harness.
- [Phase 09]: [auto] Put the generated pin invariant in the production decoder's in-process tests — The discarded CLI prototype took 518.967 seconds, and the required CI scan:: binary filter already runs the decoder tests.
- [Phase 09]: [auto] Apply the existing checked reference grammar to retained Flatpak slots, including a missing branch from a partial capture — Partial Flatpak captures already permit an absent branch.
- [Phase 09]: [auto] Store baselines in name order in the catalog — Existing empty baseline arrays remain readable and duplicate names can be rejected deterministically.
- [Phase 09]: [auto] Recheck the catalog pathname after opening and bound the retry to three attempts — A valid atomic replacement can change the inode without corrupting either generation.
- [Phase 09]: [auto] Stream the capped project walk and sort the retained results — This allows each entry to count before further traversal and fits the documented unspecified subset at the entry limit.
- [Phase 09]: [auto] Use unproven comparison evidence above 128 effective project roots — This bounds persisted topology while retaining bounded scan observations.
- [Phase 09]: [auto] Derive reference membership from complete-scope catalog metadata — A reader can validate membership without opening all retained bodies.
- [Phase 09]: [auto] Preserve the existing per-directory entry limits across both attempts — Charge repeat visits to the same allowance so a replacement cannot increase work.
- [Phase 09]: [auto] Allow a provider command a repeat only when its original invocation allowance remains — A used Flatpak, runtime or manager command leaves no second invocation.
- [Phase 09]: [auto] Prove executable selection from the checked parent and an unambiguous candidate set — A PATH over 128 entries still collects the first eligible provider, with no comparable proof.
- [Phase 09]: [auto] Track attempts and actual bytes by receipt pathname on ProviderWork — Both the receipt retry and a provider retry draw from one original allowance.
- [Phase 09]: [auto] Bound the read by its witnessed length — Descriptor and pathname rechecks detect growth or replacement without an extra read at the byte boundary.
- [Phase 09]: [auto] Keep scope gaps separate from item changes when populations cannot be aligned — Relative root labels are only meaningful within a proven population.
- [Phase 09]: [auto] Compare known state fields independently of unavailable fields — A record can establish a version change and still report uncertainty about another field.
- [Phase 09]: [auto] Render resolved capture identities in either format — Equivalent selector spellings then give byte-identical output.
- [Phase 09]: [auto] Split the generated history model across the named real CLI target and an in-process persistence property — This retains real CLI coverage while exercising richer named and pinned comparisons within the CI time budget.
- [Phase 09]: [auto] Exercise the actual CI step bodies with a synthetic Cargo executable — Failing controls show that removing the count or exit guard admits an invalid result.
- [Phase 09]: [auto] Require private numeric containing-directory witnesses for HOME-relative project labels — Older proofs stay readable and return an incomparable scope when the required witness is absent.
- [Phase 09]: [auto] Check executable identity within a provider attempt — A same-directory replacement cannot advance history during a scan, and parent-based lineage still permits stable upgrades across scans.
- [Phase 09]: [auto] Keep Phase 10 and release closeout outside the Phase 09 Code stage — The requested invocation is scoped to Phase 09, and DevFlow still owns its worktree for Validate.
- [Phase 09]: [auto] Require a first-save reader interleaving test and independent history CLI CI selection in the existing waves — A read spanning bootstrap can falsely report corruption, and the scan-only CI filter misses history acceptance tests.
- [Phase 09]: [auto] Retry DevFlow Validate on signed local snapshot 8a400c7 — The saved worktree must be clean. The snapshot combines the exact ac874b2 implementation with committed 62dffca workspace planning while preserving the feature branch and its recoverable worktree edits.
- [Phase 09]: [auto] Use screened relative labels for new project history comparisons — Stable labels and directory identities preserve evidence across unrelated edits while withholding removals when roots move. Existing timestamp witnesses remain readable without a store migration.
- [Phase 10]: [auto] D-01 to D-07 use exact evidence, screened reports and selective successor edits — Preserve history and unrelated overrides when evidence is incomplete.
- [Phase 10]: Add eidetic diff and eidetic profiles edit with versioned JSON, preview by default and explicit save to a new declaration file — Operator selected additive commands to preserve existing commands and formats.
- [Phase 10]: Allow an optional versioned mapping file for diff and profiles edit covering exact fields, alternative providers, unmanaged items and dependencies — Operator requires missing evidence to stay unknown. Opaque keys cannot establish identity.
- [Phase 10]: [auto] Use eight sequential waves — Each plan extends shared lifecycle tests and builds on checked comparison or editing behavior.
- [Phase 10]: [auto] Reject unsafe assigned pins with a fixed diagnostic — Both exact revisions need to be safe to display.
- [Phase 10]: [auto] Exercise declaration properties through the built CLI with 24 cases per property — The checked history reader changed the module boundary and repeated binary launches need a bounded CI workload.
- [Phase 10]: [auto] Validate supplied capture IDs against the checked store, keep competing mappings unknown and share selection logic so random IDs remain usable without echoing supplied identifiers.
- [Phase 10]: [auto] Filter by the complete observed identity and retain scope coverage so parallel slots and unresolved gaps stay distinguishable. Reuse identical CLI witnesses to bound test cost.
- [Phase 10]: [auto] Reuse the resolver and keep candidate bytes internal to avoid exposing unselected values. Optimize the CI test profile to address issue 35 without reducing cases.
- [Phase 10]: [auto] Route mapping through the EditRequest constructor and share the checked preview budget because dependency and descendant paths expand together. Use the resolved capture ID for equivalent baseline and ID reports.
- [Phase 10]: [auto] Bind the resolved capture to keep baseline aliases equivalent. Recheck after staging and before installation without implying a lock on external inputs.
- [Phase 10]: [auto] Run seven CI selections in parallel with the wildcard job to preserve case counts and timeout.
- [Phase 11]: Operator denniyahh put issues #33, #45 and #46 in Phase 11 scope — A trial on a real workstation showed that repeated saves fill the history catalog and that eidetic diff hides changes monitoring must report.
- [Phase 11]: Operator denniyahh put issue #47 in Phase 11 scope after a design check — A standing partial scope hides every install and removal in it, which monitoring must report.
- [Phase 11]: Operator denniyahh narrowed issue #47 to clearer reasons, hints and gap reporting — The linked-install case came from one older mise install, now replaced by Homebrew, so provider-specific support and a saved-format change are not justified.
- [Phase 11]: [auto] D-01 to D-21 use systemd user units, full scans per event, per-scope reconciliation and no automatic pruning — The full list is in 11-CONTEXT.md. D-02, D-10 and D-15 wait for operator approval before implementation.
- [Phase 11]: Operator denniyahh approved the six eidetic monitor commands, confirmed history pruning and two new coverage reasons — D-02, D-10 and D-15. Prune never runs automatically and an older binary refuses only captures with a new reason.
- [Phase 11]: Operator denniyahh approved matching a directory across a changed device number when inode and a known creation time are equal — D-22. A changed device number hid a real removal in a test, and monitoring must work across reboots.

### Quick Tasks Completed

| # | Description | Date | Commit | Directory |
|---|-------------|------|--------|-----------|
| 261213-ifp | Repair Phase 05 taxonomy evidence and coverage (#3) | 2026-12-13 | 2ee1169 | [261213-ifp-phase-05-external-review-gaps-issue-3](./quick/261213-ifp-phase-05-external-review-gaps-issue-3/) |

## Session Continuity

Last session: 2027-01-02T15:13:04.203Z
Stopped at: Phase 11 context gathered
Resume file: .planning/phases/11-optional-monitoring-and-reconciliation/11-CONTEXT.md

PR #21 prepared the TypeSafe fixtures before Phase 09. [Phase 09 verification](phases/09-snapshots-and-history/09-VERIFICATION.md) records all eight plans at the verified implementation head.

The [Phase 07 closeout](phases/07-canonical-representation-and-privacy/07-CLOSEOUT.md) records the merged implementation and verification. The [Phase 06 closeout](phases/06-profiles-and-targets/06-CLOSEOUT.md) retains the earlier DevFlow history.

## Performance Metrics

| Plan | Duration | Tasks | Files |
|------|----------|-------|-------|
| Phase 05 P01 | 32min | 2 tasks | 6 files |
| Phase 05 P02 | 20min | 2 tasks | 5 files |
| Phase 05 P03 | 19min | 2 tasks | 6 files |
| Phase 06 P01 | 36min | 2 tasks | 6 files |
| Phase 06 P02 | 14min | 2 tasks | 6 files |
| Phase 06 P03 | 12min | 2 tasks | 5 files |
| Phase 08 P01 | 15min | 2 tasks | 9 files |
| Phase 08 P02 | 17min | 2 tasks | 9 files |
| Phase 08 P04 | 23min | 2 tasks | 3 files |
| Phase 08 P03 | 28min | 2 tasks | 7 files |
| Phase 08 P05 | 81min | 2 tasks | 12 files |
| Phase 08 P06 | 48min | 2 tasks | 7 files |
| Phase 08 P07 | 54min | 2 tasks | 8 files |
| Phase 08 P08 | 23min | 2 tasks | 7 files |
| Phase 08 P09 | 20min | 2 tasks | 1 files |
| Phase 08 P10 | 25min | 3 tasks | 8 files |
