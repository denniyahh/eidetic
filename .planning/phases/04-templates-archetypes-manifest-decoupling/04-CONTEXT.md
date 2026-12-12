# Phase 4: Templates, Archetypes & Manifest Decoupling - Context

**Gathered:** 2026-12-11
**Status:** Ready for planning
**Mode:** `/gsd-discuss-phase 04 --auto`. Claude picked every decision below using the recommended option. The operator can overturn any of them before planning.

<domain>
## Phase Boundary

Phase 4 delivers TMPL-01..04 and remediation plan Track 4 (`docs/REMEDIATION_PLAN.md` §4.1–4.4):

1. Shared templates carry no personal references. Repository identity and similar values come from `.ude.toml` variables.
2. A re-run of `ude init` never silently destroys local content. Each overwrite of unowned content creates a timestamped backup first.
3. Every template render runs with strict undefined-variable checking and reports a useful diagnostic. No render path falls back to raw template text.
4. `.ude.toml` is loaded and validated with a fixed precedence over global config and built-in defaults. Its sync policy fields take effect.

The phase also closes four items that Phase 1 verification deferred to Phase 4: init-kept files must not be publishable by push, the re-init side effects (WR-02, WR-03, IN-01), and IN-04 (init vs remote template root). See `01-VERIFICATION.md` deferred frontmatter.

The phase adds no new archetypes, no new commands, and no new sync behaviour beyond the wiring listed here.

</domain>

<decisions>
## Implementation Decisions

### Personal references and template variables (TMPL-01, remediation 4.1)
- **D-01:** "Personal reference" means any of: `denniyahh`, `d10475u5`, an absolute home path (`/home/<user>`, `/var/home/<user>`, `file:///home/...`), or a reference to a file the template store does not ship (`ci-mac.sh`, `check-workflow-budgets.sh`, `FORK_NOTES.md`, `UPSTREAM-GSD-ISSUES.md`). The roadmap's literal `github.com/d10475u5/...` does not occur in any template (rg check, 2026-12-11). That address appears only in the crate author fields of `Cargo.toml` and `src/cli/mod.rs`. Those are crate metadata, not templates, and are out of scope. The real hits are in `templates/projects/agents/{agents.md.jinja,mise.toml.jinja,scratch/*.sh}` and the same files under `template/`.
- **D-02:** The acceptance check is an rg over **both** `templates/` and the legacy copier tree `template/` that finds zero matches for `denniyahh|d10475u5|/home/|/var/home/|ci-mac|check-workflow-budgets`. Back it with a test so it cannot regress. `template/` is not deleted in this phase (deferred).
- **D-03:** User-supplied template values live in a new `[vars]` table in `.ude.toml`. Templates reach them as `vars.<name>` only, a namespace no built-in key can collide with. Values are strings. — **Reversibility:** costly — the `[vars]` table name and the `vars.` namespace become a contract in users' manifests and templates.
- **D-04:** Repository-specific prose in `agents.md.jinja` is rendered from variables and only when they are set. This covers the fork/upstream identity, the integration branch and the `gh pr create --repo` target, e.g. `{% if vars.upstream_repo is defined %}`. Prose that refers to the Mac runner, workflow budgets, or files the store does not ship is removed from the shared template. Each archetype's AGENTS.md CI guidance points at `mise run check`.
- **D-05:** `mise.toml.jinja` gets a `check` task for each archetype (remediation 4.1.2). Rust runs `cargo test` and `cargo clippy`. Node runs `npm test` and `npm run lint`. Generic runs POSIX shell checks only. `scratch/new-worktree.sh` stops copying the scripts the store does not ship. `scratch/sync-personal-env.sh` loses its hard-coded default path: it takes the path from `GSD_PERSONAL_WORKSPACE` and fails with a clear message when that is unset. Negative control (remediation): init on the node archetype yields `npm test` tasks and no mention of Cargo or `ci-mac.sh`.
- **D-06:** One context builder. Init, sync scan/status, pull and push's render-back gate (Phase 2 OD-2) all build `TemplateContext` through a single function. It takes the effective config (D-17) and explicit home/XDG roots and never reads the host home behind the caller's back. This folds the todo "push_updates scans with the host home". Without it, init and push could render the same template differently once `vars` exist, and the render-back gate would refuse valid pushes.

### Re-initialization safety (TMPL-02, remediation 4.2)
- **D-07:** A managed file with a state record stays owned by sync. This keeps Phase 1's rule (cdfa567/956c5e7): re-init never writes a recorded file or replaces its record. No backup is made for these files. Their refresh path is `ude sync pull` (3-way merge and `.conflict` sidecars). This is how remediation 4.2's "preserve ancestor records, 3-way merge modified files" is met.
- **D-08:** Backups cover the case init would currently overwrite silently. The file is a managed path with no state record, not committed (committed files are already kept), and existing on disk with bytes that differ from what init would write. Init copies it to `<file>.ude-<UTC YYYYMMDDTHHMMSSZ>.bak` beside the original, then writes the template, and lists every backup it made. When the content is identical, init makes no backup. A pre-existing `.gitignore` keeps its current behaviour: it is kept, not backed up and overwritten.
- **D-09:** `gitignore.repo` gains `*.ude-*.bak`. Backups are never managed, scanned as managed files, or published.
- **D-10:** Init works in two phases. Every read and validation init depends on completes before the first managed write: all required archetype assets exist (remediation 4.2.1), every template renders (D-15), reads of the kept files and `.gitignore`, and the backup copies themselves. Any failure there exits 2 and leaves the project untouched. This folds the todo "Make init refusals happen before any file is written". It follows the Phase 3 exit contract (2 = UDE could not do its job). Remediation said only "non-zero".
- **D-11:** No new `--force` flag for init. Remediation 4.2's "refuse to overwrite unless --force" is superseded by the roadmap's backup semantics (SC2) together with D-07.
- **D-12:** Re-init side effects that Phase 1 deferred (`01-REVIEW-REINIT.md`):
  - **WR-02:** an explicit `--type` that differs from the recorded type updates the recorded type, lists the managed files whose template changes with "run `ude sync pull` to apply", and exits 1 instead of reporting plain success.
  - **WR-03:** `git update-index --chmod=+x` runs only for hooks init wrote in this run, so an uncommitted edit to a tracked hook is never staged. The Phase 3 decision "apply executable permissions only to a script init wrote" may already cover this: the researcher verifies, and the plan adds a regression test either way.
  - **IN-01:** re-init restores the on-disk executable bit of a managed hook. It changes the mode only, never the content or the index.
- **D-13:** Push can no longer publish a file that init kept (Phase 1 verification truth; folds the todo "Never publish files that init kept over the shared template"). Init marks kept files, both committed-kept and the uncommitted kept `.gitignore`, as project-only overrides in `state.json`. Push skips them with a message and exits 1, following the D-10 skip-reporting pattern of Phase 1. Pull still merges upstream changes into them or writes a conflict sidecar, never a silent replace. Test-first, with the todo's e2e and its negative control: an ordinary local edit still publishes. — **Reversibility:** costly — this adds a state class to `.ude/state.json`. Keep the schema change additive. If a version bump is needed, follow Phase 1 D-07: migrate on load, and a state file newer than the binary is an error, never a reset.

### Strict rendering and diagnostics (TMPL-03, remediation 4.3)
- **D-14:** `TemplateRenderer::new` sets minijinja `UndefinedBehavior::Strict` for every render: init, scan, pull and the push render-back gate. Optional values are guarded explicitly with `is defined` / `default`. The researcher confirms how minijinja 2.x (Cargo pins `2.7`) treats `is defined`, `default` and `if` on undefined values under Strict.
- **D-15:** No render path falls back to raw template text. One fallback is confirmed: `src/sync/mod.rs:1362` does `render_str(...).ok()` then `.or(raw_text)`. Scan/status report a render failure for that file and exit 2. Pull already returns `IoFailed` (`src/sync/mod.rs:1877`). Init renders all templates in its pre-flight (D-10). Every shipped template must render under Strict with the default context for rust, node and generic. A test table proves it.
- **D-16:** Diagnostics name the shared template's path, the line, and the undefined variable. Phase 2's `RenderFailure` deliberately drops minijinja's detail text because it quotes template source. Keep that rule, and add an optional variable name that is shown only when it is a plain identifier path (`[A-Za-z_][A-Za-z0-9_.]*`, at most 64 chars) and passes the sanitizer's secret scan. Otherwise it is omitted. Template source lines are never echoed.

### `.ude.toml` loading, precedence and policy (TMPL-04, remediation 4.4)
- **D-17:** Precedence, highest first: CLI flags, then the project `.ude.toml`, then the global `<XDG config dir>/ude/config.toml`, then built-in defaults. Tables merge key by key. A higher layer replaces scalars and arrays wholesale; arrays are never concatenated. — **Reversibility:** costly — a published configuration contract that users' files rely on.
- **D-18:** The project `.ude.toml` is read from the project root: the project path for init, and the current directory for sync, as today. No upward search. A missing file at either layer is fine.
- **D-19:** Every section is optional and defaults when omitted. `SyncConfig::default()` and the serde field defaults become identical (remediation 4.4.4). Today an omitted `exclude` deserialises to `[]` but `Default` has four patterns, and `environment`/`matrix` are required, so a `.ude.toml` with only `[sync]` fails to parse. Main currently swallows that failure with `.ok()` (`src/main.rs:756-758`). An explicit `exclude = []` means no excludes.
- **D-20:** Validation fails loudly in every command that loads config (init, every `sync` action). The failures are malformed TOML, wrong types, unknown keys (`deny_unknown_fields`), a `strategy` other than `three-way`, or a non-string value in `[vars]`. Each exits 2 and names the file and the key or line. Remediation 4.4 said exit 1; the Phase 3 exit contract (unparseable input = 2) supersedes it. — **Reversibility:** reversible — loosening validation later breaks nobody.
- **D-21:** `sync.exclude` is applied as glob filters in `scan_project`. With `sync.auto_pr = true`, a plain `ude sync push` takes the PR path, and `--pr` keeps working. The existing "`--pr` requires a remote" refusal still applies. No `--no-pr` flag in this phase.
- **D-22:** `sync.allow_overrides` is parsed and validated but has no behaviour this phase (remediation names no behaviour for it). It is documented as reserved.
- **D-23:** Init's project type, highest first: `--type`, then the recorded state type, then `.ude.toml` `matrix.project.type`, then file detection (Cargo.toml/package.json), then `rust`. When the manifest type differs from the recorded type, init prints a notice and keeps the recorded type, per Phase 1's rule that a re-run without `--type` keeps it.

### Template root for init (IN-04)
- **D-24:** When the effective config sets `sync.central_repo`, init decides whether a file has a shared template, and renders it, from the same remote cache and lock that sync uses, so init and sync agree. Without `central_repo`, init keeps using the local template root. A fetch failure exits 2 during the pre-flight (D-10). IN-04 is marked "unverified" in `01-REVIEW-DISPOSITION.md`. The researcher reproduces it first. If it does not reproduce, record that and drop D-24 rather than building it.

### Claude's Discretion
- Exact `vars` key names (e.g. `upstream_repo`, `fork_repo`, `integration_branch`).
- Timestamp formatting helper; whether two backups in the same second get a numeric suffix.
- Glob crate for `exclude` (check what `Cargo.lock` already carries first).
- Where the config loader lives (extend `src/manifest/mod.rs` or add a sibling) and how the merged config reaches `main.rs` call sites.
- Checkpoint files were not written: `--auto` resolves every area in one pass.

**Resolved after research (auto, recommended defaults; 04-RESEARCH.md Open Questions):**
- `templates/universal/` stays out of the D-15 render table: no code renders that tree.
- The D-02 check is content-only, over both trees and including hidden files (reuse `template_corpus_files()`). It also matches `upstream/next`, which `new-worktree.sh` hard-codes and which gets parameterized under D-04. The legacy files under `template/scratch/` stay until `template/` is retired.
- The D-13 state change bumps `.ude/state.json` to version 3 with Phase 1's forward guard. This is rated one-way: older binaries refuse the file.
- `check` task: polyglot runs both the rust and node checks. Generic runs `sh -n` over the shipped shell scripts and hooks.
- D-10 "required assets": the bundled archetype files init materializes for the chosen type. Phase 1's "managed file with no template" path for kept and committed files is unchanged.
- The plan count can exceed the roadmap's 3. Research suggests 6: config loader, context builder with Strict, template cleanup, two-phase init, re-init side effects with kept files, IN-04.

### Folded Todos
- **Never publish files that init kept over the shared template** (`.planning/todos/pending/2026-10-19-never-publish-files-that-init-kept-over-the-shared-template.md`): see D-13. It is also a Phase 1 verification truth deferred to Phase 4.
- **Make init refusals happen before any file is written** (`.planning/todos/pending/2026-10-21-make-init-refusals-happen-before-any-file-is-written.md`): see D-10. The ordering half remains; the exit-code half was fixed in 7e44cf1.
- **push_updates scans with the host home, not its user_home argument** (`.planning/todos/pending/2026-10-25-push-scan-uses-host-home-not-user-home-argument.md`): see D-06. Strict rendering and `vars` make one context builder load-bearing.

**Deviation from the `--auto` todo rule:** the rule folds every todo scoring 0.4 or more, and 16 matched. 13 matched only on generic keywords (`src`, `mod`, `main`, `phase`) and belong to sync, doctor, security or tooling work. Folding them would double the phase. Only the three above relate to the phase boundary. The rest are listed under Reviewed Todos.

### Gap-closure decisions (operator, 2026-12-12, after 04-VERIFICATION.md gaps_found and 04-REVIEW.md)

- **D-25:** Init marks a kept file (`KeepCommitted`, `KeepGitignore`) as a project-only override only when the kept bytes differ from what init would have written for it. A kept file identical to the render is not an override and stays publishable (CR-01).
- **D-26:** Override marks are self-clearing: a mark is dropped once the file matches the template render again (for example after a pull leaves it In Sync), so a mark set in a clone whose committed files were merely stale cannot stick.
- **D-27:** There is a user-facing way to mark and to unmark a file as project-only by hand, documented in `docs/SPECIFICATION.md` (command or flag shape is planner's discretion). It is the removal path WR-01 asks for and the way to protect files kept by an init that ran before this phase; no separate follow-up todo is created for those.
- **D-28:** `ude sync status` and the TypeSafe push approval honour override marks: status never reports "ready to push" for a file push will skip, and a file push will not publish is never sent to the external API nor allowed to stop the push (WR-02, WR-03).
- **D-29:** Local edits to `.agents/AGENTS.md` stay unpushable (the template-logic gate is unchanged). The shipped AGENTS template gains one line telling agents to also read `AGENTS.local.md` when present; the legacy mirror follows so the mirror test keeps passing.
- **D-30:** The worktree helper and the publish-boundary check accept a `refs/remotes/<remote>/<branch>` value of `GSD_PUBLISH_BASE_REF` and fetch/hint correctly for it (WR-04), in the shipped scripts and their legacy mirrors.
- **D-31:** The new clone → init → edit → push e2e gives the clone its own template store and asserts the source checkout's `templates/` is unchanged afterwards. The build-time template-store fallback itself is not fixed in this round; it is tracked as GitHub issue #16 (high priority, breaking change, needs its own decision).

Informational (not tracked by plans): recording project-only files in the committed `.ude.toml` so every clone agrees is the preferred long-term design and is deferred to a todo; the two untrailered 04-05 docs commits are accepted as logged (no history rewrite).

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Phase scope
- `.planning/ROADMAP.md` § Phase 4: goal, the 4 success criteria, and plan sketches 04-01..04-03.
- `.planning/REQUIREMENTS.md`: TMPL-01..TMPL-04.
- `docs/REMEDIATION_PLAN.md` § Track 4 (4.1–4.4): defects #11, #18, #19, #20, #21, #26, implementation scope and negative controls.
- `docs/SPECIFICATION.md` §3.1: manifest schema (`.ude.toml` / `~/.config/ude/config.toml`).

### Work deferred to Phase 4 by Phase 1
- `.planning/phases/01-sync-engine-state-hermeticity/01-VERIFICATION.md`: `deferred:` frontmatter (three truths addressed_in Phase 4).
- `.planning/phases/01-sync-engine-state-hermeticity/deferred-items.md`: init-kept publish hole, re-init side effects, the `.ude/` ignore rule.
- `.planning/phases/01-sync-engine-state-hermeticity/01-REVIEW-REINIT.md`: WR-02, WR-03, IN-01.
- `.planning/phases/01-sync-engine-state-hermeticity/01-REVIEW-DISPOSITION.md`: IN-04.

### Prior decisions this phase must honour
- `.planning/phases/01-sync-engine-state-hermeticity/01-CONTEXT.md`: D-05 staged writes, D-07 state versioning, D-10 skip reporting, D-14 template-logic push guard.
- `.planning/phases/02-sanitizer-boundaries-security-hardening/02-CONTEXT.md` and `02-REVIEWS.md`: the shared render rule `should_render` (plan 02-02), the push render-back gate (OD-2), and `RenderFailure`'s no-echo rule.
- `.planning/phases/03-doctor-cli-hardening/03-CONTEXT.md`: D-01..D-03, the exit-code contract (1 = attention, 2 = could not do its job).

### Folded todos
- `.planning/todos/pending/2026-10-19-never-publish-files-that-init-kept-over-the-shared-template.md`
- `.planning/todos/pending/2026-10-21-make-init-refusals-happen-before-any-file-is-written.md`
- `.planning/todos/pending/2026-10-25-push-scan-uses-host-home-not-user-home-argument.md`

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `src/template/mod.rs`: `TemplateContext` (`extra` is a flattened `HashMap`; D-03 puts user vars under `vars` instead), `detect_for_project`, `should_render` (the single render rule), `TemplateRenderer` with `render_str` / `render_str_checked` and `RenderFailure`.
- `src/manifest/mod.rs`: `UdeManifest` / `SyncConfig` with serde defaults and a round-trip test. `environment` and `matrix` are currently required.
- `src/main.rs` init: `prior_state.has_record` (sync ownership), `committed_paths` / `kept_committed`, `kept_ancestor`, the `refuse_symlink_under` pre-flight loop (D-10 extends it), and `materialize_template`.
- `sync::refuse_symlink_under` and Phase 1's staged-write helpers (`tempfile` + persist) for the backup copies.

### Established Patterns
- Exit codes are `EXIT_DRIFT = 1` and `EXIT_HARD_FAILURE = 2` (Phase 3). Init failures print `Initialization failed: …` and exit 2.
- Tests are hermetic: `tempfile::TempDir`, scrubbed git env, fixture git through `GitFixture::cmd` / `scrubbed_git`. e2e tests live in `tests/e2e_lifecycle.rs`, and some already write `.ude.toml` (`write_push_fixture_manifest`).
- TDD mode is on (`workflow.tdd_mode`). Every behaviour gets a failing test with a negative control first.
- Clippy runs with `-D warnings`. rustfmt is gated on new code (Phase 1 01-01 baseline).

### Integration Points
- `src/main.rs:756-758`: `.ude.toml` read with `.ok()` swallowing errors. Replace it with the D-17/D-20 loader.
- `src/main.rs` around lines 225-300: init's type resolution, managed list and pre-flight.
- `src/sync/mod.rs:1362`: raw-text fallback on render failure (D-15). `src/sync/mod.rs:2228`: push's `detect_for_project` (D-06; the todo's line 1330 is stale). `src/sync/mod.rs:1145`: render-back gate.
- `templates/projects/agents/` and `template/`: the D-01..D-05 edits. `templates/projects/generic/gitignore.repo`: D-09.

</code_context>

<specifics>
## Specific Ideas

- Recall (MemPalace, Phase 2 plan 02-02) confirms that init, scan, pull and push render-back already share `should_render`. Strict mode and `vars` must go through that same path (D-06, D-14).
- Phase 1 scope bar: target the remediation plan's tests, and push back on guarantees that map to no requirement.

</specifics>

<deferred>
## Deferred Ideas

- Delete or retire the legacy copier tree `template/`. This phase only cleans it (D-02).
- A `--no-pr` override for `auto_pr`.
- Behaviour for `sync.allow_overrides` (D-22).
- Appending the `.ude/` ignore rules to a kept project `.gitignore` (Phase 1 deferred-items). Not in Phase 1's verification frontmatter.
- Personal-address author fields in `Cargo.toml` / `src/cli/mod.rs`: crate metadata, not templates.

### Reviewed Todos (not folded)
- Home-path placeholders leak the pusher's home path. Sync push parameterization; W2 is covered by existing tests per 01-VERIFICATION.
- Classify a symlinked managed file per file instead of aborting sync. Sync engine.
- Make generated projects' secret-scan hook self-sufficient. A new security capability in a generated hook; it needs its own plan.
- Make init and sync writes refuse a symlink created mid-run. Race hardening; not re-init semantics.
- Refuse or resolve a symlinked project root in init. Init hermeticity; separate from TMPL-02.
- Register hooks and gitconfig in a monorepo subdirectory. Needs its own design decision.
- Triage the five info findings from the first phase 01 code review. Phase 1 housekeeping.
- Close two push test gaps from the phase 01 verification. Sync tests.
- Add a clean PR-branch cutter for phase work. Tooling.
- Auto-escape literal template syntax on push. Sync push; needs a pull/merge design.
- Add end-of-options before the clone URL in ensure_remote_repo. Sync hardening.
- Doctor checks a fixed allowed_signers path. Doctor.
- Recalibrate the entropy rule for 64-char base36 tokens. Sanitizer.

</deferred>

---

*Phase: 04-templates-archetypes-manifest-decoupling*
*Context gathered: 2026-12-11*
