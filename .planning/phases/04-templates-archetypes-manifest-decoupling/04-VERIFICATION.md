---
phase: 04-templates-archetypes-manifest-decoupling
verified: 2026-12-12T14:16:25Z
status: gaps_found
score: 46/47 must-haves verified
covered_files: [".planning/phases/04-templates-archetypes-manifest-decoupling/04-01-PLAN.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-01-SUMMARY.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-02-PLAN.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-02-SUMMARY.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-03-PLAN.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-03-SUMMARY.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-04-PLAN.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-04-SUMMARY.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-05-PLAN.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-05-SUMMARY.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-06-PLAN.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-06-SUMMARY.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-07-PLAN.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-07-SUMMARY.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-08-PLAN.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-08-SUMMARY.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-09-PLAN.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-09-SUMMARY.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-10-PLAN.md", ".planning/phases/04-templates-archetypes-manifest-decoupling/04-10-SUMMARY.md", "Cargo.toml", "docs/SPECIFICATION.md", "src/init.rs", "src/main.rs", "src/manifest/mod.rs", "src/sanitizer/entropy.rs", "src/sanitizer/mod.rs", "src/sync/mod.rs", "src/sync/state.rs", "src/template/mod.rs", "template/.agents/AGENTS.md", "template/mise.toml.jinja", "template/scratch/check-publish-boundary.sh", "template/scratch/ci-mac.sh", "template/scratch/new-worktree.sh", "template/scratch/sync-personal-env.sh", "templates/projects/agents/agents.md.jinja", "templates/projects/agents/mise.toml.jinja", "templates/projects/agents/scratch/check-publish-boundary.sh", "templates/projects/agents/scratch/new-worktree.sh", "templates/projects/agents/scratch/sync-personal-env.sh", "templates/projects/generic/gitignore.repo", "tests/e2e_lifecycle.rs"]
covered_digest: "v4:sha256:17ae442709fb89bd552a9eb2c19e495b1d10315dc2aca24e43cb2615906f70ce"
behavior_unverified: 0
overrides_applied: 0
gaps:
  - truth: "ude sync push never publishes a project-only override ... and an ordinary local edit in the same push still publishes (04-09 truth 2, D-13); re-initialization stays safe (phase goal)"
    status: failed
    reason: "plan_init marks every KeepCommitted / KeepGitignore file as a project-only override without comparing it to the rendered template (src/init.rs:584-593). state.json is per machine and git-ignored, so the first ude init in any fresh clone marks all 11 managed files, and push then refuses every ordinary edit. Markers are never removed (no project_overrides.remove/clear/retain anywhere in src), so the loss of publishing is permanent on that machine. Reproduced independently with target/debug/ude (code-review CR-01, compounded by WR-01)."
    artifacts:
      - path: "src/init.rs"
        issue: "lines 374-381 (kept_committed chosen on tracked+exists only) and 584-593 (mark_project_override on every kept action, no byte comparison); KeepGitignore chosen on existence alone (line ~435)"
      - path: "src/sync/state.rs"
        issue: "project_overrides has an insert (mark_project_override, line 344) and no removal path"
      - path: "src/main.rs"
        issue: "locally_modified_hint and typesafe_push_approval never read project_override, so status says 'ready to push' for a file push skips (WR-02, observed) and the TypeSafe gate can send a project-only AGENTS.md to the external API (WR-03, code reading only)"
      - path: "tests/e2e_lifecycle.rs"
        issue: "no e2e covers clone -> init -> edit -> push; test_first_init_on_fresh_clone_keeps_committed_edits checks init only"
    missing:
      - "Mark a kept file as an override only when the kept bytes differ from what init would have written (KeepCommitted and KeepGitignore)"
      - "An e2e row: project A init+commit, clone B, ude init in B, edit a managed file, push publishes; with A as the control"
      - "A way for a marker to be cleared (e.g. on InSync/BothDeleted in pull, in remove_file, or an explicit resolve flag), documented in docs/SPECIFICATION.md"
      - "Status hint and the TypeSafe approval honour project_override (WR-02, WR-03)"
---

# Phase 4: Templates, Archetypes & Manifest Decoupling Verification Report

**Phase Goal:** Parameterize and decouple all personal configurations into clean manifests with safe re-initialization protections.
**Verified:** 2026-12-12T14:16:25Z
**Status:** gaps_found
**Re-verification:** No (initial verification)

## Goal Achievement

The four roadmap success criteria and the four requirement IDs are met in code and pass their tests. The phase still fails one must-have. The D-13 override marking added by plan 04-09 marks every committed managed file on the first `ude init` in a fresh clone, so push from that clone never publishes. I reproduced this myself with the built binary.

### Roadmap Success Criteria

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| SC1 | Personal upstream repository URLs are removed from templates and resolved from `.ude.toml` / manifest variables | VERIFIED | `rg "d10475u5|denniyahh|/var/home|/home/" templates template` finds nothing (exit 1). `agents.md.jinja` renders repository prose only from `vars.upstream_repo / fork_repo / integration_branch` behind `is defined` guards. Corpus tests `test_no_personal_references_in_template_corpus` (9 needles, negative control per needle, >=30 files, both trees) and `test_template_vars_render_same_for_init_and_status` pass. The remaining personal strings outside the template trees are Cargo authors metadata, the clap `author`, `devflow.toml` base branch, and test fixtures. None of them are templates. |
| SC2 | Re-running `ude init` detects modified files and creates timestamped `.bak` files before applying updates | VERIFIED (scope as decided in D-07/D-08/D-11) | `plan_init` emits `BackupThenWrite` when an unrecorded, uncommitted file differs from the render. `create_backup` uses `create_new` and adds a numeric suffix on collision. Recorded files are never rewritten by re-init (D-07: refresh goes through `ude sync pull`, which does a 3-way merge with conflict sidecars). Tests passing: `test_init_backs_up_modified_unrecorded_file`, `test_reinit_recorded_file_gets_no_backup`, `test_create_backup_never_overwrites`, `test_utc_backup_stamp_rows`, `test_init_preflight_failure_writes_nothing`. `ude init --force` gives "unexpected argument '--force'". |
| SC3 | Minijinja rendering fails fast with descriptive diagnostics on undefined variables | VERIFIED | `src/template/mod.rs:307` sets `UndefinedBehavior::Strict`. Scan, pull and init use `render_str_checked` (key links verified). Tests passing: `test_strict_undefined_rows`, `test_managed_templates_render_strict`, `test_status_render_failure_exits_2_naming_variable`. |
| SC4 | `.ude.toml` is parsed and takes deterministic precedence over global machine defaults | VERIFIED | `manifest::load_effective_config` is called in the Init arm (main.rs:214) and the Sync arm (main.rs:477) before any work. `deny_unknown_fields`, layer merge. Tests passing: `test_manifest_precedence_cli_project_global`, `test_manifest_precedence_layers`, `test_manifest_invalid_fails_every_sync_action`, `test_manifest_invalid_init_writes_nothing`, `test_manifest_sync_only_section_takes_effect`, `test_ude_command_isolates_global_config`. |

### Plan Must-Have Truths (deduplicated against the SCs)

| Plan | Truths | Status | Evidence |
|------|--------|--------|----------|
| 04-01 (TMPL-04) | 7 (precedence merged into SC4) | VERIFIED | Manifest unit rows (`test_manifest_validation_rows`, `test_manifest_optional_sections`, `test_manifest_diagnostic_omits_source_line`, `test_manifest_load_layer_reports_file_and_line`, `test_default_manifest_roundtrip`) and the e2e rows above pass. `allow_overrides` is documented as reserved in SPECIFICATION.md. |
| 04-02 (TMPL-01/04) | 7 | VERIFIED | `TemplateContext::build` is used by init (main.rs:273) and by sync/TypeSafe (main.rs:1179). `test_template_vars_render_same_for_init_and_status`, `test_push_never_publishes_vars_values` and `test_init_manifest_type_notice` pass. |
| 04-03 (TMPL-03) | 2 (2 merged into SC3) | VERIFIED | Raw-text fallback removed: status exits 2 naming the file (e2e above). The render table covers every managed template x 4 archetypes x empty/populated vars. |
| 04-04 (TMPL-04) | 4 | VERIFIED | `with_exclude` is applied for every sync action (main.rs:492). `pr \|\| cfg.sync.auto_pr` is checked before the remote guard. Tests passing: `test_auto_pr_plain_push_takes_pr_path`, `test_auto_pr_plain_push_requires_remote`, `test_scan_applies_exclude`, `test_status_omits_excluded_files`, `test_manifest_rejects_invalid_exclude`, `test_exclude_error_reasons`. The artifact check failed on the literal `glob = "0.3.4"` / `glob::Pattern`. That is the recorded operator decision to use `globset 0.4.22` (Cargo.toml:20, `manifest::exclude_patterns` returns `globset::GlobSet`), so the intent is met. |
| 04-05 (TMPL-01) | 4 (corpus truth merged into SC1) | VERIFIED | `test_shipped_mise_check_task_per_archetype` passes. The scripts read `GSD_PUBLISH_BASE_REF:-origin/main` and require `GSD_PERSONAL_WORKSPACE`. The vars-guarded AGENTS prose is present. |
| 04-06 (TMPL-01) | 2 (corpus truth merged into SC1) | VERIFIED | `test_legacy_template_mirror_matches_shipped` passes. `template/scratch/ci-mac.sh` reads `GSD_PUBLISH_BASE_REF`. |
| 04-07 (TMPL-02) | 5 (backup truth merged into SC2) | VERIFIED | Two-phase plan/apply (`init::plan_init`, then `init::apply_init_plan`, staged through `StagedTransaction`). `*.ude-*.bak` is in gitignore.repo. `test_init_has_no_force_flag` and `test_init_preflight_failure_writes_nothing` pass. |
| 04-08 (TMPL-02) | 3 | VERIFIED | `test_reinit_does_not_stage_hook_edit`, `test_reinit_type_change_exits_1`, `test_type_change_lists_only_changed_renders` and `test_reinit_restores_hook_exec_bit` pass. |
| 04-09 (TMPL-02) | 4 | 3 VERIFIED, 1 FAILED | VERIFIED: truth 1 (every kept file is marked, but see the gap: it marks more than files kept *over* the template), truth 3 (`test_pull_merges_into_kept_override`) and truth 4 (state v3: v2 migrates, a newer version is refused at state.rs:163). **FAILED: truth 2.** "An ordinary local edit in the same push still publishes" holds only in the checkout that ran the first init. In any fresh clone, every ordinary edit is refused (see Behavioral Spot-Checks). |
| 04-10 (TMPL-02/04) | 3 | VERIFIED | `try_open_sync_templates` is used by init. `test_init_uses_central_repo_template_root` passes. |

**Score:** 46/47 truths verified (0 present but behavior-unverified). Every behavior-dependent truth (backup-before-write, pre-flight with no writes, rollback, staging, the state migration guard) has a named test that passed in this verifier's single full-suite run.

### Required Artifacts

`gsd-tools verify.artifacts` passed 36/38. The two misses are both in 04-04, the planned `glob` crate strings, superseded by the globset operator decision. The real artifacts exist and are substantive: `globset` in Cargo.toml, and `exclude_patterns` / `compile_exclude` in src/manifest/mod.rs. Every other declared artifact exists and contains its required symbol.

### Key Link Verification

`gsd-tools verify.key-links` verified all 19 of 19 across the 10 plans: load_effective_config, TemplateContext::build, push_updates, render_str_checked, with_exclude, auto_pr, plan_init/apply_init_plan, StagedTransaction, register_init_git_config, mark_project_override, skipped_overrides, try_open_sync_templates. Spot-reads of main.rs and init.rs confirm the calls sit on the live paths.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Full suite (run once) | `cargo nextest run --no-fail-fast` | 766 passed, 1 skipped, exit 0 (297.8 s). The known TypeSafe flake did not occur in this run. | PASS |
| No force flag | `target/debug/ude init --force` | `error: unexpected argument '--force' found` | PASS |
| CR-01: push from a fresh clone | Scratch probe (`/tmp/claude-1000/s/715179404812/scratchpad/verify04/probe_cr01.sh`, run dir `.../probe.DhVP`). A: init and commit on a feature branch. B: `git clone A`, then `ude init --type rust`. | B `project_overrides` holds all 11 managed files, and every file read In Sync right after init. After appending a line to `scripts/check-in-container.sh` in B, `sync status` says "Locally Modified (ready to push)", then `sync push` exits 1 with "kept by init as a project-only override, never published" and publishes 0 files. Control: the same edit in A publishes 1 file, exit 0. | FAIL |

### Probe Execution

No phase-declared `scripts/*/tests/probe-*.sh`. Not applicable.

### Requirements Coverage

| Requirement | Source Plans | Description | Status | Evidence |
|-------------|--------------|-------------|--------|----------|
| TMPL-01 | 04-02, 04-05, 04-06 | Personal repo references decoupled into `.ude.toml`/manifest variables | SATISFIED | SC1 evidence |
| TMPL-02 | 04-07, 04-08, 04-09, 04-10 | Re-init detects customized files and backs them up before updates | SATISFIED for the backup behaviour. The phase's D-13 extension of re-init fails (gap). | SC2 evidence. CR-01 gap. |
| TMPL-03 | 04-03 | Strict undefined checking with descriptive context | SATISFIED | SC3 evidence |
| TMPL-04 | 04-01, 04-02, 04-04, 04-10 | `.ude.toml` loading with explicit precedence | SATISFIED | SC4 evidence |

All four IDs are claimed by at least one plan, and REQUIREMENTS.md maps no other ID to Phase 4. No orphans. REQUIREMENTS.md already marks all four Complete. TMPL-02 should not be read as closed while the gap stands.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| src/init.rs | 584-593 | Override marker set with no content comparison (CR-01) | Blocker | Publishing is disabled for every managed file in every fresh clone |
| src/sync/state.rs | 343-350 | Insert-only marker set, no removal path (WR-01) | Warning (compounds the blocker) | Wrong markers are permanent |
| src/main.rs | 1487-1507 | Status hint ignores `project_override` (WR-02) | Warning | Status and push disagree. Observed in the probe. |
| src/main.rs | 1193-1253 | TypeSafe approval ignores `project_override` (WR-03) | Warning | Code reading only, not exercised (needs the external API) |
| templates/projects/agents/scratch/new-worktree.sh, check-publish-boundary.sh | 45, 19-21 | `refs/remotes/...` base-ref split (WR-04) | Warning | Code reading only |
| src/main.rs | 1817-1835 | `find_templates_dir` falls back to the compile-time `CARGO_MANIFEST_DIR/templates` | Info (not phase-specific) | A debug binary run from a project with no `templates/` pushes into the source checkout's templates. This happened during this verification (see Gaps Summary). |

The debt-marker scan matched only `mktemp ... XXXXXX` patterns, which are not debt markers. No TBD or FIXME. No TODO, HACK or stub returns in the phase-modified files.

### Human Verification Required

None. The gap is reproducible without a human.

### Gaps Summary

There is one gap, with one root cause. Plan 04-09 implements D-13 by marking every file init keeps, and init keeps every committed managed file in a clone that has no `.ude/state.json`. Because state.json is per machine and never committed, each teammate's, CI's or new machine's first `ude init` turns all managed files into project-only overrides. That holds even when they are byte-identical to the template, as all 11 were in the probe. Push then refuses every edit. No code path removes a marker (WR-01), so the condition is permanent. Status also says "ready to push" for these files (WR-02). The phase's own e2e suite misses this because `test_push_skips_init_kept_override` runs in the original checkout, and `test_first_init_on_fresh_clone_keeps_committed_edits` stops before push. The fix is scoped in the frontmatter `gaps.missing`. The smallest version: mark only when the kept bytes differ from the render, add the clone→init→edit→push e2e with a control, and add a clearing path.

No later roadmap phase exists (Phase 4 is the last), so nothing can be deferred.

Verification incident, for the operator: in my first three probe runs the `git commit` in project A failed, because init installs hooks that block commits to main, require Conventional Commit messages, and enable signing. Clone B was therefore empty. `ude sync push` in B then resolved `find_templates_dir()` to the compile-time `CARGO_MANIFEST_DIR/templates`, and appended `# probe edit` three times to this worktree's `templates/projects/generic/container/check-in-container.sh`. I confirmed the diff was only those three lines and restored the file with `git checkout -- <that path>`. `git status` now matches the session-start snapshot, and HEAD is unchanged at 2793fe3. The full-suite run finished before the first probe, so its result is unaffected. The fallback is pre-existing behaviour, but it is worth an issue: a binary run outside a template-bearing project can write into the source tree.

---

_Verified: 2026-12-12T14:16:25Z_
_Verifier: Claude (gsd-verifier)_
