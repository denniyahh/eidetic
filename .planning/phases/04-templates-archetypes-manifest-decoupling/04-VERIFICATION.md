---
phase: 04-templates-archetypes-manifest-decoupling
verified: 2026-12-12T18:15:00Z
status: passed
score: 75/75 must-haves verified
covered_files: [".planning/phases/04-templates-archetypes-manifest-decoupling/04-01-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-01-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-02-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-02-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-03-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-03-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-04-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-04-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-05-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-05-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-06-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-06-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-07-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-07-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-08-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-08-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-09-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-09-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-10-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-10-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-11-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-11-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-12-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-12-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-13-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-13-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-14-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-14-SUMMARY.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-15-PLAN.md",".planning/phases/04-templates-archetypes-manifest-decoupling/04-15-SUMMARY.md","Cargo.toml","docs/SPECIFICATION.md","src/cli/mod.rs","src/init.rs","src/main.rs","src/manifest/mod.rs","src/sanitizer/entropy.rs","src/sanitizer/mod.rs","src/sync/mod.rs","src/sync/state.rs","src/template/mod.rs","template/.agents/AGENTS.md","template/mise.toml.jinja","template/scratch/check-publish-boundary.sh","template/scratch/ci-mac.sh","template/scratch/new-worktree.sh","template/scratch/sync-personal-env.sh","templates/projects/agents/agents.md.jinja","templates/projects/agents/mise.toml.jinja","templates/projects/agents/scratch/check-publish-boundary.sh","templates/projects/agents/scratch/new-worktree.sh","templates/projects/agents/scratch/sync-personal-env.sh","templates/projects/generic/gitignore.repo","tests/e2e_lifecycle.rs"]
covered_digest: "v4:sha256:0651951efee40880541c12532519e3eb17c75be2851e15de96d81c3edc259006"
behavior_unverified: 0
overrides_applied: 0
re_verification:
  previous_status: gaps_found
  previous_score: 46/47
  gaps_closed:
    - "ude sync push never publishes a project-only override ... and an ordinary local edit in the same push still publishes (04-09 truth 2, D-13); re-initialization stays safe (phase goal) [CR-01, closed by 04-11 with the clearing path from 04-13/04-14 and the status/TypeSafe fixes from 04-15]"
  gaps_remaining: []
  regressions: []
---

# Phase 4: Templates, Archetypes & Manifest Decoupling Verification Report

**Phase Goal:** Parameterize and decouple all personal configurations into clean manifests with safe re-initialization protections.
**Verified:** 2026-12-12T18:15:00Z
**Status:** passed
**Re-verification:** Yes. The previous run (2026-12-12T14:16:25Z) reported gaps_found, 46/47, blocker CR-01. Gap plans 04-11..04-15 were then executed.

## Goal Achievement

The previously failed must-have now holds. I reproduced the CR-01 scenario with the built binary and got the opposite of last time's result. A fresh clone's first `ude init` marks nothing, and an ordinary edit published with exit 0. All 15 plans' must-haves check out against the code. The roadmap success criteria did not regress. The full suite passed once in this run: 789 passed, 1 skipped, exit 0. WR-05 and WR-06 from the re-review are real (I reproduced both), but they are message and edge-case defects in the new override commands. Neither reopens a must-have or the phase goal, so they are follow-up warnings (see Anti-Patterns).

### Previous gap and how it closed

| Previous gap (CR-01) | Closing change | Evidence in this run |
|---|---|---|
| `plan_init` marked every kept file as a project-only override, so every fresh clone lost publishing | 04-11: `kept_differs` (src/init.rs:320) uses the CRLF-insensitive `SyncEngine::fingerprint`. Marks are set only for kept files that differ from the render or have no template (src/init.rs:443, 481, 619) | Probe `/tmp/claude-1000/s/715179404812/scratchpad/verify04b/probe_cr01.sh` (run dir `probe.F0XN`, own template store committed in A): clone B `project_overrides` = `[]`, status "Locally Modified (ready to push)", push exit 0 "synchronized 1 file(s)", B's store ends with the edit. Control A: same edit, push exit 0. Positive control C (team-edited `.gitconfig` committed): C overrides = `[".gitconfig"]`, push exit 1, ordinary edit still synchronized, both route lines printed (shared-template route first). The previous run's result at the old HEAD (push exit 1, 11 marks) is the failing control. |
| Marks were insert-only (WR-01) | 04-13: `clear_project_override` (state.rs:351). `remove_file` drops the mark (state.rs:362-365). Pull clears marks for In Sync / Upstream Modified (sync/mod.rs:2321). Re-init clears marks on matching recorded files (init.rs:629-643). 04-14: `ude sync resolve --project-only / --publish / --take-template` | `test_pull_clears_override_rows`, `test_remove_file_drops_override`, `test_plan_init_clears_matching_override`, `test_reinit_clears_override_once_file_matches`, `test_stale_clone_override_clears_after_pull`, `test_resolve_marks_and_unmarks_project_only`, `test_stale_clone_takes_template_alone`: all PASS |
| Status said "ready to push" for a skipped override (WR-02) | 04-15: `locally_modified_hint` takes the mark (main.rs:1597). The Deleted-locally hint checks the mark first (main.rs:641) | `test_status_never_says_ready_to_push_for_override`, `test_pull_advice_honours_override` PASS. Probe C/WR-06 runs show "project-only override, not published" |
| TypeSafe gate could send a project-only AGENTS.md (WR-03) | 04-15: `typesafe_push_approval` loads state and returns before any request when AGENTS.md is marked or state is unreadable (main.rs:1300-1318) | `test_typesafe_skips_project_only_agent_rules` (loopback fixture, unmarked controls) PASS |
| No clone e2e | 04-11: `test_clone_init_edit_push_publishes` (tests/e2e_lifecycle.rs:8870) snapshots `CARGO_MANIFEST_DIR/templates` before and after | PASS |

### Roadmap Success Criteria (regression check)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| SC1 | Personal upstream URLs removed from templates, resolved from `.ude.toml`/manifest vars | VERIFIED | `test_no_personal_references_in_template_corpus` and `test_legacy_template_mirror_matches_shipped` PASS. The 04-12 AGENTS.local.md line adds no personal reference. |
| SC2 | Re-running `ude init` detects modified files and creates timestamped `.bak` files | VERIFIED (scope per D-07/D-08/D-11) | `test_init_backs_up_modified_unrecorded_file`, `test_create_backup_never_overwrites`, `test_init_preflight_failure_writes_nothing`, `test_init_has_no_force_flag` PASS. `--take-template` reuses `init::create_backup` (key link verified). |
| SC3 | Strict undefined rendering with descriptive diagnostics | VERIFIED | `test_strict_undefined_rows`, `test_managed_templates_render_strict`, `test_status_render_failure_exits_2_naming_variable` PASS |
| SC4 | `.ude.toml` parsed with deterministic precedence over global defaults | VERIFIED | `test_manifest_precedence_cli_project_global` PASS. `load_effective_config` key links unchanged. |

### Plan Must-Have Truths

| Plan | Truths | Status | Evidence |
|------|--------|--------|----------|
| 04-01..04-08, 04-10 | 39 (previously VERIFIED) | VERIFIED (regression check) | Artifacts and key links re-run (see below). Named tests PASS in this run's full suite. |
| 04-09 | 4 | VERIFIED (truth 2 was FAILED) | Truth 2 now holds in a fresh clone (probe above, `test_clone_init_edit_push_publishes`, `test_fresh_clone_marks_only_differing_committed_files`). Truths 1, 3, 4: `test_push_skips_init_kept_override`, `test_pull_merges_into_kept_override`, `test_project_overrides_roundtrip` PASS. |
| 04-11 (TMPL-02) | 4 | VERIFIED | `kept_differs` + `test_kept_differs_rows`. The clone e2e and its positive control PASS. The e2e uses `project_with_local_templates` and asserts `snapshot_tree(CARGO_MANIFEST_DIR/templates)` is unchanged. |
| 04-12 (TMPL-01) | 6 | VERIFIED | The AGENTS.local.md line is in `agents.md.jinja:19` and `template/.agents/AGENTS.md:7`. The vars guards are kept (the template-logic gate still skips AGENTS.md: the WR-06 probe shows push skipping a logic template). `test_publish_boundary_base_ref_rows` runs both scripts in a scratch repo: PASS. Mirrors are byte-identical (`cmp`). ci-mac.sh: my spot check of lines 8-16 gives `refs/remotes/origin/main` -> `origin/main` exit 0, `main` -> exit 1 with the two-shape message. A structural test also covers it. |
| 04-13 (TMPL-02) | 6 | VERIFIED | Clearing is wired at pull, re-init and `remove_file`. `CURRENT_STATE_VERSION = 3`. `git diff 7b3a7d84..HEAD -- src/sync/state.rs` adds no struct field. `clear_project_override` call sites are init.rs:641, sync/mod.rs:1687 (`--publish`), 1744 (`--take-template`) and 2321 (pull). None is in the status or push paths. The tests listed above PASS. |
| 04-14 (TMPL-02) | 6 | VERIFIED | The three flags exist and are mutually exclusive (cli/mod.rs). `set_project_override`/`take_template` are wired from the Resolve arm (main.rs:516-533). `test_resolve_project_only_edge_rows`, `test_resolve_set_project_override_rows`, `test_resolve_take_template_rows`, `test_take_template_rows`, `test_stale_clone_takes_template_alone` PASS. `override_route_lines` prints the `--take-template` route first. |
| 04-15 (TMPL-02) | 6 | VERIFIED | Status and pull hints honour the mark, and the TypeSafe early return is in place (tests above). Status still exits 1 for a differing override (documented, open operator question). SPECIFICATION.md documents `ude sync resolve <file> [--project-only \| --publish \| --take-template]` (line 169), the marking rule (95-100), the clearing points (124-127) and the Gate 4 text (143-144). `test_typesafe_http_status_gate` is untouched: the diff only appends a new test after it. |

**Score:** 75/75 truths verified (0 present but behavior-unverified). Each behavior-dependent truth (marking, clearing, the take-template backup, the TypeSafe early return, the state-write rules) has a named test that passed in this run's single full-suite run.

**Prohibitions:** I checked all 14 `must_haves.prohibitions` (04-11..04-15, all test-tier) against wired enforcement. None is unverified. Equal-bytes marking: `test_kept_differs_rows` and the clone e2e. No writes to the source `templates/`: snapshot assert. State v3, no new field: diff plus `CURRENT_STATE_VERSION`. No clearing in status or push: call-site audit. No config, manifest or state key: diff. Conflicts left open: `test_resolve_project_only_edge_rows`. `--publish` never offered first: `override_route_lines` and the probe output. Backup before overwrite: `init::create_backup` key link and the take-template rows. No real TypeSafe API: loopback fixture only. `test_typesafe_http_status_gate` kept: diff. No change to `status_needs_attention` in 04-15.

### Required Artifacts

`gsd-tools verify.artifacts` passed 55/57 across 15 plans. The two misses are the 04-04 `glob = "0.3.4"` / `glob::Pattern` strings. Those are superseded by the recorded operator decision to use `globset 0.4.22`, unchanged from the previous run. Every 04-11..04-15 artifact exists and contains its symbol: `fn kept_differs`, `fn test_clone_init_edit_push_publishes`, `.agents/AGENTS.local.md`, `BASE_REF="${BASE_REF#refs/remotes/}"`, `fn test_publish_boundary_base_ref_rows`, `fn clear_project_override`, `cleared_overrides`, `fn test_stale_clone_override_clears_after_pull`, `take_template`, `fn take_template`, `fn override_route_lines`, `fn test_stale_clone_takes_template_alone`, the 04-15 hint string, `fn test_typesafe_skips_project_only_agent_rules`, and the SPEC synopsis.

### Key Link Verification

`gsd-tools verify.key-links` verified 30/30 links across the 15 plans, including `kept_differs(`, `clear_project_override(` (pull and init), the `cleared_overrides` printing in main.rs (lines 382, 761), `take_template(`, `OverrideMark::Unmarked`, `init::create_backup(`, `s.project_override`, and the TypeSafe state-unreadable message. Spot reads confirm each one sits on the live path.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Full suite (run once) | `cargo nextest run --no-fail-fast` | 789 passed, 1 skipped, exit 0 (237.9 s). The issue #18 flake did not occur. | PASS |
| CR-01 clone -> init -> edit -> push | `probe_cr01.sh` (own template store) | B: 0 marks, push exit 0, store updated. A control exit 0. C positive control: only `.gitconfig` marked, push exit 1, ordinary edit published | PASS |
| ci-mac.sh base-ref normalization | lines 8-16 run under bash with 3 values | `refs/remotes/origin/main`, `origin/main` -> `origin/main`, exit 0. `main` -> exit 1 with message | PASS |
| WR-05 reproduction | `probe2.sh` (store without `gitignore.repo`) | `.gitignore` marked, no record. Status offers `--take-template`, which exits 2 "is not tracked". `--publish` exits 0. A later `--project-only` exits 2 | Reproduced (warning) |
| WR-06 reproduction | `probe2.sh` (clone with a team-edited `scratch/new-worktree.sh`) | Status offers `--publish`. `--publish` says "the next ude sync push publishes your local version". Push then skips it as a local-only path (0 files). Status after unmarking reads "local-only path, never pushed" | Reproduced (warning) |

### Probe Execution

The phase declares no `scripts/*/tests/probe-*.sh`. Not applicable.

### Requirements Coverage

| Requirement | Source Plans | Description | Status | Evidence |
|-------------|--------------|-------------|--------|----------|
| TMPL-01 | 04-02, 04-05, 04-06, 04-12 | Personal repo references decoupled into `.ude.toml`/manifest vars | SATISFIED | SC1 |
| TMPL-02 | 04-07..04-11, 04-13, 04-14, 04-15 | Re-init detects customized files and backs them up before updates | SATISFIED | SC2. The CR-01 regression of re-init safety is closed. |
| TMPL-03 | 04-03 | Strict undefined checking with descriptive context | SATISFIED | SC3 |
| TMPL-04 | 04-01, 04-02, 04-04, 04-10 | `.ude.toml` loading with explicit precedence | SATISFIED | SC4 |

Every plan claims at least one ID, and all four IDs appear in plan frontmatter. REQUIREMENTS.md maps only TMPL-01..04 to Phase 4. No orphans.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| src/init.rs / src/sync/mod.rs / src/main.rs | init.rs:480-487, sync/mod.rs ~1673-1722, main.rs:2047-2066 | WR-05: a mark on a file with no `files` record (kept `.gitignore` or committed file whose store lacks a template) can be cleared by `--publish` but not set again. Status offers `--take-template`, which refuses. | Warning | Only arises when the store lacks a managed template. With the shipped store, all 11 managed files get records (checked in probe A's state.json). 04-14 truth 2 specifies the refusal for record-less files, so the plan contract holds. D-27's "mark and unmark" has a hole in this edge case. Follow-up. |
| src/main.rs | 1597-1600, 1957-1961, 2047-2066 | WR-06: the `--publish` route and confirmation promise publication for local-only paths and logic templates | Warning | Fails safe: push still refuses these files, and status after unmarking reports the right hint, so D-28 ("status never says ready to push") holds. Misleading resolve output. Follow-up. |
| src/main.rs, docs/SPECIFICATION.md | main.rs:51 | IN-08: a genuine override keeps `status` and `push` at exit 1 | Info | Documented as 04-15 truth 5. Open operator question (see below). |
| src/sync/mod.rs | 1663-1767 | IN-06: resolve flags ignore `sync.exclude`; IN-07: take-template error after backup omits the backup path | Info | Explicit command with backup. No data loss. |
| templates/.../scratch/*.sh | | IN-09: `refs/heads/<b>` passes the shape check | Info | Fails closed. Recorded as a known limitation in 04-12. |

Debt-marker scan of the phase-modified source, template and doc files: no TBD, FIXME or XXX outside `mktemp ...XXXXXX` patterns. The gap-round diff adds no TODO, HACK, `todo!` or `unimplemented!`.

### Human Verification Required

None. Every truth has automated or probe evidence.

### Open operator decision (not a gap)

04-15 truth 5 keeps today's behaviour: `ude sync status` exits 1 while a deliberate project-only override differs from the template. The re-review (IN-08) adds that `ude sync push` also exits 1 on every run while such an override exists, so neither command can serve as a CI gate in that project. The operator should decide both exit codes together.

### Gaps Summary

There are no gaps. CR-01 is closed at the root: marks need differing bytes, marks clear themselves when the file matches again, there is a manual route out, and status and TypeSafe honour the mark. The closure has e2e coverage, and I reproduced it independently with a failing control from the previous run. WR-05 and WR-06 are open warnings for a follow-up plan. Nothing deferred, since Phase 4 is the last phase.

Verification hygiene: every probe gave its projects their own template store, by copying `templates/` into each project. The sha256 over all files under `templates/` and `template/` was identical before and after this run (`76de778b...`). `git status --short --ignored -- templates/ template/` is empty. The worktree status matches the session-start snapshot. MemPalace capture was skipped because this run's only permitted write is this file.

---

_Verified: 2026-12-12T18:15:00Z_
_Verifier: Claude (gsd-verifier)_
