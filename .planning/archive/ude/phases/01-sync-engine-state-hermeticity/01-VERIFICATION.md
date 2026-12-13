---
phase: 01-sync-engine-state-hermeticity
verified: 2026-12-12T19:23:07Z
verified_revision: 2b4f3be377a4cc0c5d865360315edfa7aece644e
status: passed
score: 25/28 must-haves verified
covered_files: [".config/nextest.toml",".planning/REQUIREMENTS.md",".planning/ROADMAP.md",".planning/phases/01-sync-engine-state-hermeticity/01-01-PLAN.md",".planning/phases/01-sync-engine-state-hermeticity/01-01-SUMMARY.md",".planning/phases/01-sync-engine-state-hermeticity/01-02-PLAN.md",".planning/phases/01-sync-engine-state-hermeticity/01-02-SUMMARY.md",".planning/phases/01-sync-engine-state-hermeticity/01-03-PLAN.md",".planning/phases/01-sync-engine-state-hermeticity/01-03-SUMMARY.md",".planning/phases/01-sync-engine-state-hermeticity/01-04-PLAN.md",".planning/phases/01-sync-engine-state-hermeticity/01-04-SUMMARY.md",".planning/phases/01-sync-engine-state-hermeticity/01-05-PLAN.md",".planning/phases/01-sync-engine-state-hermeticity/01-05-SUMMARY.md",".planning/phases/01-sync-engine-state-hermeticity/01-06-PLAN.md",".planning/phases/01-sync-engine-state-hermeticity/01-06-SUMMARY.md",".planning/phases/01-sync-engine-state-hermeticity/01-07-PLAN.md",".planning/phases/01-sync-engine-state-hermeticity/01-07-SUMMARY.md",".planning/phases/01-sync-engine-state-hermeticity/01-08-PLAN.md",".planning/phases/01-sync-engine-state-hermeticity/01-08-SUMMARY.md",".planning/phases/01-sync-engine-state-hermeticity/01-09-PLAN.md",".planning/phases/01-sync-engine-state-hermeticity/01-09-SUMMARY.md",".planning/phases/01-sync-engine-state-hermeticity/01-10-PLAN.md",".planning/phases/01-sync-engine-state-hermeticity/01-10-SUMMARY.md",".planning/phases/01-sync-engine-state-hermeticity/01-11-PLAN.md",".planning/phases/01-sync-engine-state-hermeticity/01-11-SUMMARY.md",".planning/phases/01-sync-engine-state-hermeticity/01-CONTEXT.md",".planning/phases/01-sync-engine-state-hermeticity/01-REVIEW-DISPOSITION.md",".planning/phases/01-sync-engine-state-hermeticity/01-REVIEW.md",".planning/phases/01-sync-engine-state-hermeticity/01-SECURITY.md",".planning/phases/01-sync-engine-state-hermeticity/01-UAT.md",".planning/phases/01-sync-engine-state-hermeticity/01-VALIDATION.md","Cargo.lock","Cargo.toml","deny.toml","mise.toml","scripts/hooks/pre-push","src/audit/mod.rs","src/cli/mod.rs","src/init.rs","src/main.rs","src/manifest/mod.rs","src/process.rs","src/sanitizer/mod.rs","src/semantic/mod.rs","src/sync/merge.rs","src/sync/mod.rs","src/sync/staging.rs","src/sync/state.rs","src/template/mod.rs","templates/projects/generic/gitignore.repo","tests/e2e_lifecycle.rs"]
covered_digest: "v4:sha256:e4c37993807e93405317349f6573bec39b84f649edaca5d8022dedbd42a1dc04"
behavior_unverified: 3
overrides_applied: 1
overrides:
  - must_have: "01-01 backstop: deadline boundary is inclusive (elapsed >= timeout kills the group; a child that exits before the poll observes the deadline returns its real status; POLL_INTERVAL = 10 ms)"
    reason: "Accepted on the evidence: run_bounded checks child.try_wait() before the `Instant::now() >= deadline` kill and returns the real status on Ok(Some), POLL_INTERVAL is Duration::from_millis(10), and the timeout tests pass. A test pinned to the exact millisecond boundary would itself be flaky."
    accepted_by: "operator (2026-10-21), after being told the exact boundary is untested and the worst case is one 10 ms poll later; first ruled by the orchestrator on 2026-10-20"
    accepted_at: "2026-10-21T22:00:00Z"
re_verification:
  previous_status: passed
  previous_score: 25/28
  previous_head: c44fde4a76fd65dec35e9d1c5628636d6e9c89df
  current_head: 2b4f3be377a4cc0c5d865360315edfa7aece644e
  gaps_closed: []
  gaps_remaining: []
  regressions: []
  previous_items_closed:
    - "Deferred W2 (home-path placeholder followed by , ; . ) ] } or =): closed by Phase 2. test_path_boundary_table (src/sanitizer/mod.rs:517), test_push_parameterizes_punctuation_delimited_home_paths (src/sync/mod.rs:7666) and test_cli_push_parameterizes_trailing_separator_home (tests/e2e_lifecycle.rs:5486) pass at 6797e2c"
deferred:
  - truth: "Windows runtime behaviour of the bounded runner (JobObject kill), the remote cache lock (release on process death) and staged state.json replace"
    addressed_in: "Phase 999.1 (backlog)"
    evidence: "ROADMAP.md Phase 999.1 and 01-UAT.md record the operator waiver of 2026-10-20. UAT records a compile-only Windows cross-check at b75c186. Current evidence is Linux."
  - truth: "A file that ude init kept must not be publishable by a plain push (an uncommitted own .gitignore with no gitignore template reads Locally Modified and push publishes it)"
    addressed_in: "Phase 4"
    evidence: "Phase 4 goal (ROADMAP.md): '... safe re-initialization protections.' Operator accepted for phase 01 on 2026-10-19"
  - truth: "Re-init side effects (01-REVIEW-REINIT WR-02, WR-03, IN-01): explicit --type change not applied to mise.toml; update-index stages an uncommitted hook edit; lost exec bit not restored"
    addressed_in: "Phase 4"
    evidence: "deferred-items.md ('candidate for Phase 4, safe re-initialization'); Phase 4 SC2 covers re-init on an existing workspace"
  - truth: "Init judges 'no shared template' against the local templates, not the remote that sync uses (01-REVIEW IN-04, unverified)"
    addressed_in: "Phase 4"
    evidence: "01-REVIEW-DISPOSITION.md IN-04 deferred; Phase 4 SC4 (ROADMAP.md) '.ude.toml is parsed and establishes deterministic precedence'"
behavior_unverified_items:
  - truth: "01-06 backstop: remote sync commands serialize access to the same cache from lock acquisition through command completion."
    test: "Run two UDE CLI commands against the same disposable local remote and branch. Hold the first after it acquires the cache lock."
    expected: "The second does not access the cache until the first releases the lock. The approved prefetch head read may occur before acquisition."
    why_human: "The active tests exercise guard contention, holder death and descriptor inheritance. They do not observe two UDE CLI processes through the command lifecycle."
  - truth: "01-06: killing pull before its first replacement leaves managed targets and the ledger byte-identical."
    test: "In a disposable project, stop pull between staged preparation and its first persist, terminate the process, and compare targets and state.json with the before snapshot."
    expected: "Managed targets and the existing ledger retain their bytes. Staging files may remain after process termination."
    why_human: "The active staging-failure test returns a handled error and exercises cleanup. It does not terminate a process at this boundary."
  - truth: "01-10: if resolve removes a sidecar but cannot persist state, the open conflict remains and pull regenerates the sidecar."
    test: "Induce a ledger persist failure after successful sidecar removal in a disposable project with an open conflict, then run pull after restoring access."
    expected: "Resolve exits 2, the prior conflict record stays open, and the next pull recreates the sidecar."
    why_human: "The active failure test fails sidecar removal before commit. The later persist failure and subsequent recovery were not jointly exercised."
---

# Phase 1: Sync Engine & State Hermeticity Verification Report

**Phase goal** — Ensure bidirectional synchronization is hermetic, crash-resilient, and atomic without phantom drift or zombie file resurrections.

**Verdict** — `passed` at `2b4f3be377a4cc0c5d865360315edfa7aece644e`. All six roadmap criteria have current Linux evidence. The three remaining runtime scenarios retain their completed UAT dispositions at `a970b1f`. Windows runtime checks retain the existing waiver and backlog entry.

## Verification at `2b4f3be`

GSD resumed at the gates with 11 of 11 plans summarized and the roadmap already marked complete. The requirements trace covers SYNC-01 through SYNC-06. The decision-coverage gate accounted for all 18 trackable decisions, and the TDD history checkpoint passed all 10 applicable plans. The first-phase regression step has no preceding phase suite.

Eight exact-name Linux checks passed in `target/reverify-01-03-2b4f3be/01-spotchecks.log` with exit 0. They cover upstream deletion, a staging failure before replacement, process-group timeout, CRLF-only CLI status, plural conflicts, a changed upstream ref, v2 state compatibility and rejection of a future version. The source trace confirms that pull stages managed paths and state before committing paths, then persists state after the files. Resolve stages state before sidecar removal and reports a late persist failure. The status and pull entry point still keeps the remote cache guard alive during sync, and push retains the guard returned with its fetched baseline.

The artifact query matched 31 of 32 plan entries literally. Phase 04 intentionally raised the writer to version 3 to protect project-only marks. `test_state_v2_loads_as_v3` confirms old ledgers retain their content when loaded. The v1 fingerprint migration and future-version rejection remain in the same load path. The validation map and defensive security register retain their existing dispositions, with zero blocking threats recorded. The review checked the changed CLI dispatch, staging, cache and ledger paths against that scope.

The three scenarios below the automated score are the recorded passes in [01-UAT.md](01-UAT.md) for cache contention, pre-replacement process termination and a resolve ledger failure. That run at `a970b1f` remains the runtime evidence for those specific scenarios. The current checks corroborate the relevant production wiring and exercise adjacent behavior.

The completed host suite at this revision later corroborated the spot checks with 789 passes and one ignored corpus generator. The JUnit inventory matched all active cases. Formatting, Clippy, cargo-machete and the pinned offline dependency-policy check also exited 0. The records are under `target/reverify-01-03-2b4f3be/`.

## Historical verification at `c44fde4`

The remainder records the 2026-12-11 verification at `c44fde4a76fd65dec35e9d1c5628636d6e9c89df`. Its open human checks were subsequently resolved in UAT.

## Goal achievement

The six roadmap criteria come first. The remaining rows group overlapping clauses from 11 plans and retain earlier re-init and deletion acceptance checks. Named tests below are active in the successful source-matched host run unless marked historical.

| # | Observable truth | Status | Evidence |
|---|---|---|---|
| 1 | SC1. Upstream deletion becomes a tombstone and a subsequent push does not resurrect the file. | Verified | Pull stages deletions and records tombstones. `test_pull_upstream_deletion`, `test_tombstone_prevents_republish`, `test_fresh_clone_does_not_resurrect_template_deleted_upstream`. |
| 2 | SC2. Multi-file sync stages before replacement; a staging failure preserves the tree and ledger. | Verified within D-01/D-05 | Pull prepares outputs and ledger before replacing any target; push shares the transaction. `test_pull_staging_failure_no_partial_writes`, `test_push_staging_failure_no_partial_writes`, `test_state_save_atomic`. |
| 3 | SC3. Git and gh subprocesses have bounded deadlines and terminate hung processes. | Verified on Linux | Local and network tiers use 30 s and 60 s. `test_timeout_kills_group`, `test_push_timeout_hanging_hook`, `test_env_scrub`. |
| 4 | SC4. CRLF-normalized SHA-256 fingerprints avoid false drift. | Verified on Linux with LF and CRLF inputs | `test_fingerprint`, `test_fingerprint_crlf_lf_equivalence_prop`, `test_scan_crlf_only_difference_in_sync`, `test_sync_status_crlf_only_change_in_sync`. |
| 5 | SC5. Divergence writes structured diff3 sidecars and preserves users' local bytes. | Verified | `test_pull_multiple_conflicts_sidecars` checks both local files, both sidecars, state records and a clean update. `test_sync_pull_conflict_exits_1_and_writes_sidecar` exercises the CLI. |
| 6 | SC6. Push verifies branch continuity and refuses divergent candidates safely. | Verified | `test_direct_push_aborts_when_upstream_moved`, `test_push_continuity_violation_is_hard_failure`, `test_force_does_not_bypass_upstream_moved`, `test_sync_push_remote_failure_does_not_advance_ancestor_state`. |
| 7 | 01-01. The deadline boundary is inclusive with a 10 ms poll. | Passed by existing override | `spawn_prepared` checks child exit before the timeout arm. The operator's 2026-10-21 override covers the exact scheduling edge. |
| 8 | 01-06 backstop: remote sync commands serialize access to the same cache from lock acquisition through command completion. | Present, behavior unverified | Cache access is guarded in `ensure_remote_repo`; main retains `RemoteCache` through status, pull and push. The three `test_remote_lock_*` cases prove guard behavior. The separate prefetch remote read is operator-approved in Phase 02 plan 02-17. |
| 9 | 01-06: killing pull before its first replacement leaves managed targets and the ledger byte-identical. | Present, behavior unverified | `src/sync/mod.rs:2020–2116` stages ahead of replacement. The existing staging-error control exercises an ordinary error return. |
| 10 | 01-04. Unreadable, corrupt or unsupported state fails closed; missing state defaults. | Verified | `test_load_corrupt_state_errors`, `test_load_unreadable_state_errors`, `test_load_future_version_errors` (also checks zero), `test_project_state_load_nonexistent_returns_default`, `test_sync_corrupt_state_fails_loudly`. |
| 11 | 01-04/06. State replacement uses staging, modes are preserved under path policy, and unsafe targets are refused. | Verified | `test_state_save_atomic`, `test_state_save_mode`, `test_state_save_refuses_symlinked_ude_dir`, `test_staged_write_modes`, `test_staging_abort_removes_created_dirs`, `test_commit_revalidates_symlink_before_rename`. |
| 12 | 01-01. Independent readers handle both streams, silent children and bounded pipe cleanup. | Verified on Linux | `test_drains_large_output` checks both streams and silent success. `test_spawn_failure_names_label`, `test_background_process_without_pipes_survives`, `test_pipe_holder_outside_group_timeout_path`, `test_pipe_holder_outside_group_post_exit_path`. |
| 13 | 01-02/03. Fixtures and runtime use scrubbed Git environments and surface command failures. | Verified | `test_git_fixture_scrubs_local_env`, `test_sync_ignores_inherited_git_dir`, and source inspection of the e2e Git builder. No `set_var` or `remove_var` in production or tests. |
| 14 | 01-05. Ancestor writers normalize text, v1 migrates conservatively, and materialization retains existing EOL. | Verified | `test_ancestor_writers_record_fingerprint_and_lf_content`, the `test_migrate_v1_*` cases, `test_pull_preserves_eol_style`, `test_pull_merged_crlf_keeps_crlf`, `test_push_preserves_upstream_eol_style`. |
| 15 | 01-07. Local, upstream, both-side and absent deletions follow the state table; eligible local deletions publish. | Verified | `test_sync_status_deletions`, `test_pull_keeps_local_deletion`, `test_both_deleted`, `test_push_to_remote_deletion`, `test_unmanaged_and_tombstone_clear`. |
| 16 | Amended D-12. Remote history distinguishes deleted from missing upstream, including merge resolutions. | Verified for the named history cases | `test_pull_deletes_only_templates_the_remote_history_deleted`, `test_pull_confirms_a_deletion_made_while_resolving_a_merge`, `test_edited_file_with_template_the_remote_never_had_is_missing_upstream`. History lookup errors propagate in source; the current CLI suite did not inject this specific remote failure. |
| 17 | 01-08. Diffy diff3 provides exact conflict labels, adjacent edit handling and text, deletion and binary sidecars. | Verified | Pinned diffy 0.5.2. `test_adjacent_edits_conflict`, `test_relabel_conflict_markers`, `test_render_conflict_sidecar_text`, `test_render_conflict_sidecar_deleted_upstream`, `test_render_conflict_sidecar_binary`. |
| 18 | 01-09. Pull regenerates pending conflicts, clears converged state and sidecars, and checks modes and symlinks. | Verified | `test_pull_conflict_regenerates_sidecar`, `test_conflict_auto_clears_on_convergence`, `test_conflict_both_absent_converges`, `test_sidecar_mode_follows_local`, `test_pull_refuses_symlinked_conflict_sidecar`. The generic gitignore has `*.conflict`. |
| 19 | 01-10. Resolve runs offline, uses the recorded upstream version, and refuses invalid targets or a sidecar removal error. | Verified | `test_sync_resolve_end_to_end`, `test_resolve_deletion_conflicts`, `test_resolve_sidecar_failure_keeps_conflict`, `test_resolve_rejects_invalid_targets`. |
| 20 | 01-10: if resolve removes a sidecar but cannot persist state, the open conflict remains and pull regenerates the sidecar. | Present, behavior unverified | `resolve_conflict` stages state, removes the sidecar and then commits state. Removal failure and regeneration pass in separate fixtures. |
| 21 | 01-10. Conflict and merged-but-unpulled content is skipped even if the sidecar is removed or force requested; eligible paths still publish. | Verified | `test_resolve`, `test_push_skips_conflicts_and_merged`, `test_sync_push_skips_unresolved_conflict_exit_1`. |
| 22 | 01-11. Direct push never force-pushes and proposal mode publishes to a dedicated branch. | Verified for local remotes | The direct and PR refspecs are non-forced. `test_force_does_not_bypass_upstream_moved`, `test_cli_direct_push_reports_upstream_moved_during_fetch`, `test_pr_push_publishes_deletion`. Phase 02 plan 02-17 records the operator-approved fetch check. Live GitHub PR creation was outside the run. |
| 23 | Re-init preserves prior records, tombstones and open conflicts. | Verified | `test_reinit_keeps_ancestor_of_unedited_gitignore`, `test_reinit_keeps_record_of_file_whose_template_is_missing`, `test_open_conflict_survives_reinit`, `test_tombstones_survive_reinit`. |
| 24 | Kept files without a shared template stay local within the recorded exception. | Verified within the Phase 4 disposition | `test_init_keeps_committed_gitignore_when_template_is_absent`, `test_init_leaves_uncommitted_file_without_template_unmanaged`. The uncommitted own-gitignore exception remains deferred. |
| 25 | Missing or foreign template roots cannot masquerade as upstream. | Verified | `test_sync_refuses_a_remote_that_is_not_a_template_repo`, `test_sync_ignores_a_project_templates_dir_that_is_not_ude`, three `test_first_ude_templates_*` cases. |
| 26 | Init fails closed on required reads and records its project type and integration options. | Verified | `test_init_refuses_corrupt_prior_state`, `test_init_fails_when_state_cannot_be_saved`, `test_init_fails_when_parent_repo_index_is_unreadable`, `test_init_records_the_detected_type_for_generic`, `test_init_rejects_an_unknown_type`, `test_init_can_skip_mempalace_and_graphify`. |
| 27 | Amended D-14. Push protects templates with logic and reports the shared path it evaluates. | Verified | `test_push_never_deletes_a_template_with_logic`, `test_push_names_the_shared_template_in_remote_mode`. |
| 28 | Status, pull, push and resolve agree on a managed file that the remote never held. | Verified with the integrated resolve leg historical | `test_edited_file_with_template_the_remote_never_had_is_missing_upstream` covers status, pull and push. `test_resolve_rejects_invalid_targets` exercises no-open-conflict and ledger preservation separately. Integrated resolve was covered by P1 at `1e058a9`. |

Score is **25/28** grouped truths, including one existing override and three behavior-unverified truths.

### Accepted scope and evidence limits

- D-01/D-05 cover per-file atomic replacement and failure before commit. The rename loop can leave earlier replacements in place after a later failure, reports the applied count, and returns before updating the ledger. D-01 also accepts the absence of power-loss recovery and a project-level resolve lock. See `01-CONTEXT.md` and `01-SECURITY.md` AR-01-02.
- The operator's 2026-10-20 waiver defers Windows runtime checks for Job Object termination, lock release after death, and existing ledger replacement to Phase 999.1. `01-UAT.md` records all three and the earlier compile-only check.
- The Phase 4 re-init deferrals remain in frontmatter. W2 remains covered by `test_path_boundary_table`, `test_push_parameterizes_punctuation_delimited_home_paths`, and `test_cli_push_parameterizes_trailing_separator_home`.
- Revert controls A–E, probes P1/P1b/P7r/P8 and the special full sync-suite invocation with a decoy Git environment are historical. The current suite exercises the committed inherited-`GIT_DIR` CLI fixture. The existing scan-failure CLI test uses local templates.
- The advisory review stopped at the reviewer service's automated filter and produced no fresh report. The earlier Phase 02 fixture advisory is historical and supplies no Phase 01 evidence.

### Required artifacts and wiring

All 32 plan artifact entries passed `verify.artifacts`. All 26 links were traced in source. The GSD link query matched six directly and rejected qualified source labels in the remaining entries. The current implementation trace covers equivalent paths where later phases changed a call site.

| Artifacts | Substantive implementation and use |
|---|---|
| `src/process.rs`, `src/main.rs`, `src/template/mod.rs`, `src/audit/mod.rs` | Production git/gh calls reach the bounded runner. Main maps drift to 1 and hard failures to 2; resolve dispatches without opening a cache. |
| `src/sync/mod.rs`, `src/sync/state.rs` | Scan consumes actual ledger, local and template bytes. Remote deletion looks at Git history. Pull commits file changes before the ledger, and successful direct publication precedes push ledger updates. |
| `src/sync/staging.rs` | Pull uses `commit` and push uses `commit_for_push`. Both materialize beside the target, validate at staging and replacement, and keep ledger persistence separate. The later guarded-write path preserves the ordinary staging path. |
| `src/sync/merge.rs`, `Cargo.toml`, `Cargo.lock` | The fingerprint classifier invokes pinned diffy and pull calls the sidecar renderer. Cargo resolves the process wrapper and merge library used by these paths. |
| `src/sync/mod.rs` publication links | The staged gate parses `git diff --cached --name-status --no-renames`; the committed gate now computes the equivalent change set from verified tree listings. The Phase 02 substitution preserves the deletion allowlist and validation of non-deleted content. |
| `src/cli/mod.rs`, `templates/projects/generic/gitignore.repo`, `tests/e2e_lifecycle.rs`, `.config/nextest.toml` | Resolve and push inputs reach dispatch, the generic init template ignores sidecars, fixture tests invoke production entry points, and nextest has a JUnit configuration. |

The local Graphify lookup exposed several method-call misses. Direct source corroborated the call sites for `stage_to_dir`, `record_tombstone`, `resolve_conflict` and `push_to_remote`. CLI data flow was traced from on-disk and Git inputs to user output and exit status.

### Behavioral checks and gates

| Check | Evidence | Result |
|---|---|---|
| Linux host suite | `head`, `nextest-host.log` and `nextest-host.status` in `target/phase01-reverification/c44fde4/` | Nextest run `71b94718-c7ce-4a22-8c3f-d09f3b809085`, exit 0, **714 passed** and one ignored corpus writer. Two sandbox tests failed at loopback bind and both passed in the host run. |
| Exact named spot checks | Staging failure, conflict convergence, CRLF-only CLI status and inherited Git directory | Each binary invocation ran one passing test. A nonexistent name matched zero. |
| Formatting, Clippy, dependency use and hook parsing | Saved fmt, clippy and machete status files; `bash -n scripts/hooks/pre-push` | Exit 0 for all four. |
| Dependency policy | Pinned cargo-deny 0.20.2 with offline cached advisories | Exit 0. Advisories, bans, licenses and sources passed; duplicate syn and yanked serde-family warnings remain. The prior serde_json advisory failure is historical. |
| Validation and TDD | Saved test list, Phase 01 validation map and recorded GSD TDD result | 30/30 rows map to active tests. All 10 applicable TDD plans passed. |
| Decision and security gates | GSD decision coverage and Phase 01 security register | 18/18 trackable decisions accounted for. The historical security register remains 43 closed and zero open. |
| Shell probes | Phase plans and repository scripts | No runnable `probe-*.sh` was declared or found. |

The tests inspected assert bytes, reference values, ledger contents and exit codes and include controls. No unresolved debt marker was found in the Phase 01 implementation under review. A symlinked managed file still fails closed, as recorded in the earlier disposition.

### Requirements coverage

| Requirement | Source plans | Status | Evidence |
|---|---|---|---|
| SYNC-01 | 01-07 | Satisfied | Rows 1, 15–16, 24, 27–28. |
| SYNC-02 | 01-04, 01-06 | Satisfied within D-01/D-05 | Rows 2, 10–11. Plan-only process termination and cache-lifecycle checks are pending. |
| SYNC-03 | 01-01, 01-02, 01-03 | Satisfied on Linux | Rows 3, 7, 12–13. Windows deferred. |
| SYNC-04 | 01-05 | Satisfied | Rows 4 and 14. |
| SYNC-05 | 01-08, 01-09, 01-10 | Satisfied | Rows 5, 17–19, 21. The late resolve persist failure is pending separately. |
| SYNC-06 | 01-10, 01-11 | Satisfied | Rows 6 and 21–22. |

No Phase 01 requirement was orphaned. The five test-tier prohibitions have active enforcement evidence. `test_staged_write_modes` and `test_state_save_mode` cover mode policy, `test_pull_deletion_conflicts_write_sidecars` covers local byte preservation, `test_sidecar_mode_follows_local` covers sidecar mode, `test_push_skips_conflicts_and_merged` and `test_sync_push_skips_unresolved_conflict_exit_1` cover push filtering, and `test_force_does_not_bypass_upstream_moved` and the production refspecs cover no force push. No judgment-tier prohibition is declared.

### Human checks later resolved in UAT

1. **Whole-command remote cache contention**. Run two UDE CLI commands against the same disposable local remote and branch. Hold the first after it acquires the cache lock. The second does not access the cache until the first releases the lock. The approved prefetch head read may occur before acquisition. The active tests exercise guard contention, holder death and descriptor inheritance. They do not observe two UDE CLI processes through the command lifecycle.
2. **Pre-replacement pull termination**. In a disposable project, stop pull between staged preparation and its first persist, terminate the process, and compare targets and state.json with the before snapshot. Managed targets and the existing ledger retain their bytes. Staging files may remain after process termination. The active staging-failure test returns a handled error and exercises cleanup. It does not terminate a process at this boundary.
3. **Late resolve ledger failure**. Induce a ledger persist failure after successful sidecar removal in a disposable project with an open conflict, then run pull after restoring access. Resolve exits 2, the prior conflict record stays open, and the next pull recreates the sidecar. The active failure test fails sidecar removal before commit. The later persist failure and subsequent recovery were not jointly exercised.
