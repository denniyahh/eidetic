# Phase 4: Templates, Archetypes & Manifest Decoupling - Research

**Researched:** 2026-12-11
**Domain:** Rust CLI configuration loading (serde/toml), minijinja strict rendering, safe re-initialization of a managed project tree
**Confidence:** HIGH for the four researcher-verification items (each reproduced or probed this session against the pinned crate versions and a binary built from HEAD source); MEDIUM for plan structure and naming recommendations

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions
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

### Folded Todos
- **Never publish files that init kept over the shared template** (`.planning/todos/pending/2026-10-19-never-publish-files-that-init-kept-over-the-shared-template.md`): see D-13. It is also a Phase 1 verification truth deferred to Phase 4.
- **Make init refusals happen before any file is written** (`.planning/todos/pending/2026-10-21-make-init-refusals-happen-before-any-file-is-written.md`): see D-10. The ordering half remains; the exit-code half was fixed in 7e44cf1.
- **push_updates scans with the host home, not its user_home argument** (`.planning/todos/pending/2026-10-25-push-scan-uses-host-home-not-user-home-argument.md`): see D-06. Strict rendering and `vars` make one context builder load-bearing.

**Deviation from the `--auto` todo rule:** the rule folds every todo scoring 0.4 or more, and 16 matched. 13 matched only on generic keywords (`src`, `mod`, `main`, `phase`) and belong to sync, doctor, security or tooling work. Folding them would double the phase. Only the three above relate to the phase boundary. The rest are listed under Reviewed Todos.

### Deferred Ideas (OUT OF SCOPE)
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
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| TMPL-01 | All hardcoded personal repository references are decoupled into parameterized `.ude.toml` and manifest variables. | Personal-reference inventory (incl. the hidden `template/.agents/AGENTS.md` that a default `rg` misses); `vars` must always be serialized for `is defined` to work under Strict (F1/F2); reuse `template_corpus_files()` for the regression test. |
| TMPL-02 | Re-initialization detects customized files and creates timestamped backups before applying template updates. | D-08 premise reproduced (custom `mise.toml` silently overwritten, exit 0); WR-02, WR-03, IN-01 reproduced at HEAD; two-phase init plan pattern; staged-write helpers; std-only UTC timestamp. |
| TMPL-03 | Strict undefined checking, failing fast with descriptive context. | minijinja 2.24.0 Strict semantics table (F1); variable-name extraction via `err.range()` sliced from the caller's own template text and cross-checked against `undeclared_variables(true)` (F3); Strict flip breaks zero existing tests (F4); scope of the D-15 test table (F5). |
| TMPL-04 | `.ude.toml` loading with explicit precedence over global defaults. | D-19 premise reproduced (`[sync]`-only and malformed manifests silently ignored, exit 0); toml 0.8.23 `deny_unknown_fields` + struct-level `default` probe (Pattern 1); layered `toml::Table` merge pattern; `glob` 0.3.4 for `exclude`; IN-04 reproduced, so D-24 stands (F7). |
</phase_requirements>

## Project Constraints (from GEMINI.md / CLAUDE.md)

No `./CLAUDE.md`, `./.claude/CLAUDE.md` or `./AGENTS.md` exists in the worktree, and `config.json`'s `claude_md_path` (`./.agents/GEMINI.md`) does not exist either. The root `GEMINI.md` is the project instruction file. Its actionable directives:

- Rust edition 2024, zero clippy warnings (`-D warnings`).
- POSIX compatibility, no platform-specific shell dependencies, immutable-OS friendly (no `dnf`, no mutable-root assumptions). This bears on D-05's generic `check` task.
- Hermetic tests: every test runs in a `tempfile::TempDir` and clears `GIT_DIR`, `GIT_WORK_TREE`, `GIT_CONFIG`.
- Never emit raw credentials. Never bypass publication validation gates on pushes. This bears on D-13 and D-16.
- Start file changes through a GSD command (`gsd-execute-phase` for this phase).

Operator rules that also apply (from the global instructions and the worktree pin): never print environment variables (the host holds `TYPESAFE_API_KEY`), so hermetic tests scrub env with `cmd.env_clear()`/`env -i`; Conventional Commits with a `Co-Authored-By` trailer; TDD mode is on (`workflow.tdd_mode: true` in `.planning/config.json`), so every behaviour needs a failing test with a negative control first.

## Summary

Phase 4 touches four areas that are tightly coupled through one object, `TemplateContext`. The `[vars]` table (D-03), strict rendering (D-14), the single context builder (D-06) and the config loader (D-17) all have to land in a fixed order. The probe in this session shows why. Under minijinja 2.24.0 `Strict`, `{% if vars.upstream_repo is defined %}` renders when `vars` is an empty map. It fails with `UndefinedError` when `vars` is absent from the context. So `TemplateContext` must always serialize `vars`, even when it is empty, before any template uses `vars.*`. Today the user map is `#[serde(flatten)] extra`, which serializes nothing when empty.

All four items CONTEXT asked the researcher to verify were checked this session:
1. **Strict semantics (D-14).** `is defined`, `is undefined`, `default(...)`, `{% set %}` and an else-less ternary all work on undefined values. `{% if x %}`, printing, `for`, `~` and coercing filters (`upper`) all fail. Lookups two levels deep (`vars.a.b is defined`) fail even with the guard.
2. **Variable name (D-16).** minijinja does not report the variable's name: `detail()` is `None`, and `name()` is the *template* name. `err.range()` is populated even with `set_debug(false)`. Slicing the caller's own template string with it gives the failing expression. That text is not always a variable: for `{{ missing | upper }}` it is `upper`. Report it only when it also appears in `template.undeclared_variables(true)`.
3. **WR-03 (D-12).** Phase 3 did **not** cover it. `set_executable_if_written` (03-09, 97a948d) guards only the on-disk chmod. `register_init_git_config` still runs `git update-index --add --chmod=+x` for every hook that exists. The bug was reproduced at HEAD source with a negative control: an uncommitted `# wip` edit to a committed `scripts/hooks/pre-push` is staged by re-init, and nothing is staged without the edit.
4. **IN-04 (D-24).** It **reproduces**. When the local template root lacks a template that the `central_repo` remote has, init tombstones the pre-existing file as unmanaged. The first `ude sync status` then reads `Conflicted` (exit 1), and `ude sync pull` writes a `.conflict` sidecar (exit 1). In the control, with complete local templates, status reads `In Sync`. Keep D-24.

Flipping `Strict` on alone, in a scratch copy of HEAD, breaks **zero** existing tests: 557 unit tests and 157 e2e tests pass. The one shipped template that fails under Strict, `templates/universal/generic/allowed_signers.jinja`, is rendered by no code path (`templates/universal` is never referenced in `src/`). `templates/universal/generic/security/gitleaks.toml` is not valid Jinja under any mode. The D-15 "every shipped template renders" table must therefore be scoped to the templates init and sync actually render.

**Primary recommendation:** Build the effective-config loader and the always-present `vars` map first, then the single context builder. Turn on `Strict` and the diagnostics on top of those, then edit the templates. Do the two-phase init (pre-flight plan → backups → writes) last, together with WR-02/WR-03/IN-01, the kept-override state class and IN-04.

## Researcher Verification Results (requested by CONTEXT.md)

### F1. minijinja 2.24.0 `UndefinedBehavior::Strict` semantics (D-14)
`Cargo.toml` pins `minijinja = { version = "2.7", features = ["loader"] }`; `Cargo.lock` resolves `minijinja` `version = "2.24.0"` [VERIFIED: Cargo.lock grep + Read of Cargo.toml]. The crate's own docs [CITED: minijinja-2.24.0/src/utils.rs:217-224] say Strict fails on "printing", "iteration", "attribute access of undefined values", "string coercion in filters/functions" and "if true". The probe (scratch crate against `minijinja = "=2.24.0"`, `Strict`, `keep_trailing_newline`) gave these results [VERIFIED: probe run this session]:

| Template | ctx `vars = {}` | ctx without `vars` | ctx `vars.upstream_repo = "org/repo"` |
|---|---|---|---|
| `{{ missing }}` | UndefinedError | UndefinedError | UndefinedError |
| `{% if missing %}` | UndefinedError | UndefinedError | UndefinedError |
| `{% if missing is defined %}x{% endif %}` | OK `""` | OK `""` | OK `""` |
| `{% if missing is undefined %}u{% endif %}` | OK `"u"` | OK | OK |
| `{{ missing \| default('d') }}` | OK `"d"` | OK `"d"` | OK `"d"` |
| `{{ missing \| upper }}` | UndefinedError | UndefinedError | UndefinedError |
| `{{ missing ~ 'a' }}` | UndefinedError | UndefinedError | UndefinedError |
| `{% set x = missing %}ok` | OK | OK | OK |
| `{% for i in missing %}` | UndefinedError | UndefinedError | UndefinedError |
| `{{ 'x' if missing is defined }}` | OK `""` | OK | OK |
| `{{ vars.upstream_repo }}` | UndefinedError | UndefinedError | OK `"org/repo"` |
| `{% if vars.upstream_repo is defined %}[{{ vars.upstream_repo }}]{% endif %}` | **OK `""`** | **UndefinedError** | OK `"[org/repo]"` |
| `{% if vars.upstream_repo %}` | UndefinedError | UndefinedError | OK |
| `{{ vars.upstream_repo \| default('none') }}` | OK `"none"` | UndefinedError | OK |
| `{% if vars.upstream_repo is defined and vars.upstream_repo %}` | OK `""` | UndefinedError | OK `"y"` |
| `{% if vars.a.b is defined %}` | UndefinedError | UndefinedError | UndefinedError |

Rules for template authors (state them in the plan):
- Guard optional values with `is defined` or `| default(...)`, never with a bare `{% if x %}`.
- `vars` must exist in every render context, even as an empty map, or every `vars.*` guard errors.
- Only one level below a defined object can be tested (`vars.x`). Since D-03 makes `[vars]` values strings, `vars.x.y` is never valid.

The same probe under `Lenient` (today's default) renders `{{ missing }}` as `""`, which is defect #26.

### F2. `vars` must always serialize (consequence of F1)
`TemplateContext.extra` is `#[serde(flatten)] pub extra: HashMap<String, String>` [VERIFIED: src/template/mod.rs:29-30]. A flattened empty map adds no key. D-03's `vars` must be a named, non-flattened field with no `skip_serializing_if`, for example `pub vars: BTreeMap<String, String>` (proposed name). It serializes as `{}` when empty. `extra` is only ever initialized empty (`extra: HashMap::new()` at src/template/mod.rs:138, 268, 294; src/sanitizer/mod.rs:753; src/sync/mod.rs:8862, 9030), so it can be removed or replaced without a behaviour change [VERIFIED: grep this session; usage sites, not discrete values].

### F3. Getting the undefined variable's name (D-16)
- `Error::detail()` is `None` for every undefined case in the probe. `Error::name()` returns the template name (`Some("t")`), not the variable [VERIFIED: probe; CITED: minijinja-2.24.0/src/error.rs:268-271 "Returns the filename of the template that caused the error."].
- `Error::range()` is `#[cfg(feature = "debug")]` [CITED: minijinja-2.24.0/src/error.rs:302-308]. `debug` is a default feature, and ude does not disable default features [VERIFIED: minijinja-2.24.0/Cargo.toml `[features]` default list includes `"debug"`]. In the probe `range()` was `Some(..)` with `set_debug(false)` too. `template_source()` was only available with `set_debug(true)`. Do **not** enable debug mode: slice the template string that `render_str_checked` already holds, using `template_str.get(range)` (`get`, not indexing, to stay safe on char boundaries).
- What the range covers depends on the expression: `missing`, `vars.upstream_repo` and `secrets.TOKEN` come back as the identifier path, `upper` (the *filter* name) for `{{ missing | upper }}`, `missing ~ 'a'` for a concat, and `.a.b` for a deep lookup. D-16's identifier regex alone would therefore report `upper` as the undefined variable. The fix: `Template::undeclared_variables(true)` returns dotted names (`{"vars.upstream_repo"}`, `{"missing"}`) [VERIFIED: probe; CITED: minijinja-2.24.0/src/template.rs:425]. Report the sliced text only if (a) it matches `[A-Za-z_][A-Za-z0-9_.]*` with at most 64 characters, (b) it is a member of `undeclared_variables(true)`, and (c) `Sanitizer::check_secrets` passes it (src/sanitizer/mod.rs:227). Otherwise omit it.
- The fixed category text stays `ErrorKind::UndefinedError => "undefined value"` [VERIFIED: minijinja-2.24.0/src/error.rs:159], and the line comes from `e.line()`. The existing test `test_render_str_checked_reports_category_and_line_only` (src/template/mod.rs:299) already asserts `category: "undefined value"`, `line: Some(2)` for `${{ secrets.TOKEN }}` and still holds under Strict.

### F4. Strict flip regression check
In a scratch copy of HEAD (`src`, `tests`, `templates`, `template`, `Cargo.*`, `README.md`), I added one line, `env.set_undefined_behavior(minijinja::UndefinedBehavior::Strict);`, to `TemplateRenderer::new` and ran `cargo test --offline --no-fail-fast` with `TYPESAFE_API_KEY` removed. Result: the e2e target had `157 passed; 0 failed`. The unit target had `555 passed; 2 failed`, and both failures were `walk the template corpus ... template ... NotFound`, caused by the copy missing `template/`. After copying `template/` in, both tests pass [VERIFIED: run this session]. So turning on Strict breaks no existing test. The RED tests for D-14 must be new tests.

### F5. Which shipped templates render under Strict (D-15 table scope)
I rendered every file under `templates/` that passes the `should_render` rule (`.jinja` extension or contains `{{`) under Strict, with a `TemplateContext`-shaped context plus `vars = {}`, for `rust`, `node`, `generic` and `polyglot` [VERIFIED: probe]:
- OK: `projects/agents/agents.md.jinja`, `projects/agents/mise.toml.jinja`, `projects/agents/mempalace.yaml.jinja`, `universal/agents/claude/settings.json.jinja`, `universal/agents/codex/hooks.json.jinja`, `universal/generic/gitconfig.global.jinja`.
- FAIL: `universal/generic/allowed_signers.jinja` (UndefinedError at line 7, `maintainer_ssh_pubkey`, which `TemplateContext` skips when `None`) and `universal/generic/security/gitleaks.toml` (SyntaxError at line 13. It holds a regex `{{[ \t]*[a-zA-Z0-9_]+[ \t]*}}` and fails under Lenient too).
- No `src/` code references `templates/universal` (grep `universal` in `src/` returns only manifest struct fields and test strings). Init and sync render only the 11 `MANAGED_FILES` templates via `map_to_upstream` (src/sync/mod.rs:4789-4810) plus `projects/agents/mempalace.yaml.jinja`.

**Recommendation:** the D-15 table iterates `MANAGED_FILES` through `map_to_upstream`, plus `mempalace.yaml.jinja`, for each `--type` value. It does not walk all of `templates/`. The universal tree stays out of scope (Open Question 1).

### F6. WR-03 (D-12) — not covered by Phase 3; reproduced
- Phase 3 decision "Apply executable permissions only to a script init wrote." (STATE.md:237) was implemented in 97a948d / 21e85d6 as `set_executable_if_written(wrote, path)` (src/main.rs:2299-2301). It guards only `fs::set_permissions`.
- `register_init_git_config` (src/main.rs:2216-2256) loops `for hook in ["commit-msg", "pre-commit", "pre-push"]` and runs `git(&["update-index", "--add", "--chmod=+x", "--", &relative])` for every hook whose `symlink_metadata` is `Ok`, whether or not init wrote it [VERIFIED: Read src/main.rs:2238-2254].
- Repro (binary built from HEAD source, hermetic `env -i`, commit made with `--no-verify` and `commit.gpgsign=false`). Edit variant: `staged after re-init: [scripts/hooks/pre-push ]`, `staged diff adds wip: 1`. Control (no edit): `staged after re-init: []` [VERIFIED: run this session].
- Fix: pass the list of hooks written in this run into `register_init_git_config` and run `update-index` only for those. Regression test = this repro plus the control.

### F7. IN-04 (D-24) — reproduced; keep D-24
Repro: bare remote holds full `templates/`. Init runs from a cwd whose `templates/` lacks `projects/agents/scratch/check-publish-boundary.sh` (`find_templates_dir` tries `./templates` first, src/main.rs:2018-2034). The project has a pre-existing `scratch/check-publish-boundary.sh` and a full `.ude.toml` with `central_repo = "file://…/remote.git"`.
- local-missing: init prints `Kept existing scratch/check-publish-boundary.sh (not overwritten); no shared template, so sync leaves it unmanaged until one is published` and records a tombstone. `sync status` then exits 1 with `scratch/check-publish-boundary.sh: Conflicted (requires manual resolution)`, and `sync pull` exits 1 after writing `scratch/check-publish-boundary.sh.conflict`.
- local-complete control: no tombstone, `sync status` exits 0 with `In Sync`, and `sync pull` exits 0 [VERIFIED: run this session].

### F8. Other CONTEXT premises reproduced
- **D-08 premise:** an uncommitted, unrecorded `mise.toml` containing `custom = true` is overwritten by `ude init . --type rust` (exit 0, first line becomes `[tools]`, no `.bak`) [VERIFIED].
- **D-12 WR-02:** `init --type rust`, then `init --type node`: both exit 0, `mise.toml` still says `rust = "latest"`, and `state.json` says `"project_type": "node"` [VERIFIED].
- **D-12 IN-01:** after `chmod -x scripts/hooks/pre-push` and a re-init, the mode is still `-rw-r-xr-x` [VERIFIED].
- **D-19 premise:** a `.ude.toml` with only `[sync] central_repo = …` gives `sync status` exit 0 and no remote line (the parse failure is swallowed). A malformed `[sync` also exits 0. The full manifest with the same `central_repo` reaches the remote and exits 2 [VERIFIED].
- **Repro scripts:** `/tmp/claude-1000/s/715179404812/scratchpad/scripts/repro.sh` and `repro-wr03.sh` (scratch; may be cleared).

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Layered config load + validation (D-17..D-20) | Config module (`src/manifest/`) | CLI dispatcher (`src/main.rs`) applies CLI flags last | Per-file validation needs the file path for diagnostics; main should receive one typed `EffectiveConfig` (proposed name). |
| Template context construction (D-06, D-03) | Template module (`src/template/mod.rs`) | Config module supplies `vars` | One builder that takes explicit roots; never reads the host home behind the caller's back. |
| Strict rendering + diagnostics (D-14..D-16) | Template module (`TemplateRenderer`, `RenderFailure`) | Sanitizer (`check_secrets` for the variable name) | Single renderer shared by init, scan, pull and the push render-back gate. |
| Exclude filtering, auto_pr routing (D-21) | Sync engine (`scan_project`) / CLI dispatcher (push routing) | — | Exclude belongs where the managed list is iterated; auto_pr is a dispatch decision in main. |
| Kept-override state class (D-13) | State ledger (`src/sync/state.rs`) | Sync engine push skip list | A new persisted record class; push reads it. |
| Two-phase init, backups, re-init side effects (D-08..D-12) | CLI init handler (`src/main.rs`, extract to a module if it grows) | Filesystem staging helpers (`src/sync/staging.rs`), git subprocess (`process::run_bounded`) | All reads/validation before the first write; writes via staged temp + persist. |
| Template root for init (D-24) | CLI dispatcher (`open_sync_templates`) | Sync engine `ensure_remote_repo` + cache lock | Init must use the same root and lock that sync uses. |

## Standard Stack

### Core (already in the tree; no change)
| Library | Version (Cargo.lock) | Purpose | Why Standard |
|---------|---------|---------|--------------|
| minijinja | 2.24.0 | Template rendering; `set_undefined_behavior(UndefinedBehavior::Strict)`, `Error::range`, `Template::undeclared_variables` | Already the engine; all needed APIs verified present in 2.24.0 [VERIFIED: crate source + probe] |
| toml | 0.8.23 | Manifest parsing; `toml::Table` for layered merge; `de::Error::message()`/`span()` for diagnostics | Already used by `UdeManifest::parse_str` [VERIFIED: probe] |
| serde | 1.0.229 | `#[serde(deny_unknown_fields, default)]` | Verified to combine correctly with toml 0.8.23 [VERIFIED: probe] |
| tempfile | 3.27.0 | Staged writes for backups (`NamedTempFile::new_in(parent)` + `persist`), hermetic tests | Phase 1 staged-write pattern |
| walkdir | 2.5.0 | Already used by `template_corpus_files()` (tests) | Reuse for the D-02 regression test |

### Supporting (new)
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| glob | 0.3.4 | Compile and match `sync.exclude` patterns (`Pattern::new`, `matches_path_with`) | D-21. Zero dependencies, rust-lang org, `MIT OR Apache-2.0` (both allowed by `deny.toml`) [VERIFIED: cargo info glob; deny.toml Read] |

No glob crate is in `Cargo.lock` today (full package list checked). There is also no date/time crate (`chrono`/`time` absent): see Don't Hand-Roll for the timestamp.

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| glob 0.3.4 | globset 0.4.22 (ripgrep) | GlobSet matches many patterns at once and supports gitignore-like options, but adds `bstr` and `log` to the tree. With 11 managed paths and a handful of patterns, `glob` is enough. |
| layered `toml::Table` merge | merging typed structs | Typed structs lose "was this key set?" (a `false` that was set looks like the default), so D-17's key-by-key merge can't be expressed. |
| std-only UTC formatter | `time` crate | A new dependency for one 15-line function; cargo-deny keeps the tree deliberately small. |

**Installation:**
```bash
cargo add glob@0.3.4
```

## Package Legitimacy Audit

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| glob | crates.io | first published 2014-11-11 | ~16.0M/wk | github.com/rust-lang/glob | OK | Approved (recommended) |
| globset | crates.io | first published 2016-10-11 | ~7.3M/wk | github.com/BurntSushi/ripgrep (crates/globset) | OK | Approved as alternative only |

Source: `gsd-tools query package-legitimacy check --ecosystem crates globset glob` this session; versions from `cargo search` and `cargo info`. Rust crates have no postinstall hook (`postinstall: null`), though a `build.rs` could run arbitrary code: `glob` 0.3.4 needs a check before adding (Assumption A3).

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none
Both names came from training knowledge plus registry confirmation, not from official docs or Context7, so by the provenance rule they stay `[ASSUMED]` for naming purposes. The docs.rs pages for `glob` 0.3.4 were fetched this session.

## Architecture Patterns

### System Architecture Diagram

```
 CLI flags ──────────────────────────────┐
                                         ▼
 built-in defaults ─▶ global <XDG>/ude/config.toml ─▶ project .ude.toml
   (each layer: read ─▶ toml::Table ─▶ validate alone, deny_unknown_fields; error = file + line, exit 2)
                         │ deep-merge tables, scalars/arrays replace
                         ▼
                 EffectiveConfig (typed) ◀── CLI overrides (--remote, --branch, --type, --pr)
                         │
          ┌──────────────┼────────────────────────────┐
          ▼              ▼                            ▼
  template root     TemplateContext::build      sync policy
  (central_repo? ─▶ (roots, project name,       (exclude globs, auto_pr,
   remote cache+lock  type, vars = {} or map)    branch, strategy)
   : local dir)          │
          │              ▼
          │      TemplateRenderer (Strict) ──▶ Ok(text) | RenderFailure{template, line, category, var?}
          ▼              │
  ┌───────────────── init ──────────────────────────────────────────────┐
  │ PRE-FLIGHT (no writes): symlink checks, required assets, render all, │
  │ read kept files/.gitignore, classify each managed path:              │
  │   recorded ─▶ skip (sync owns)   committed ─▶ keep + mark override   │
  │   absent ─▶ write                existing==render ─▶ write, no bak   │
  │   existing!=render ─▶ backup + write   (any failure ─▶ exit 2)       │
  │ WRITE PHASE: backups (staged) ─▶ templates (staged) ─▶ chmod written │
  │   + restore exec bit on existing hooks ─▶ git config/update-index    │
  │   for written hooks only ─▶ state.json (overrides class) ─▶ report   │
  └──────────────────────────────────────────────────────────────────────┘
          sync status/pull/push: scan_project(filter exclude) ─▶ render failure = exit 2
          push: skip kept overrides (exit 1); auto_pr ⇒ PR path
```

### Recommended Project Structure
```
src/
├── manifest/mod.rs      # UdeManifest (all-optional sections), layered loader, validation, EffectiveConfig
├── template/mod.rs      # TemplateContext::build (single builder), vars, TemplateRenderer (Strict), RenderFailure{variable}
├── sync/state.rs        # kept-override record class (additive) + version handling
├── sync/mod.rs          # scan_project exclude filter; no raw-text fallback; push skip list for overrides
└── main.rs              # init: pre-flight plan + write phase; sync: load EffectiveConfig once; auto_pr routing
```
If the init pre-flight grows big, moving it into a sibling module (e.g. `src/init.rs`) is within Claude's discretion. Main is 2852 lines today.

### Pattern 1: Layered config with per-layer validation
**What:** Parse each file to `toml::Table`. Validate each table alone by deserializing it into `UdeManifest`, whose structs are all `#[serde(deny_unknown_fields, default)]`, so errors name the right file. Deep-merge the tables over `toml::Table::try_from(UdeManifest::default())`, deserialize the merged table, then apply CLI flags.
**When to use:** every command that loads config: init and every `sync` action (D-20).
**Example (verified mechanics, proposed names):**
```rust
// Mechanics verified with toml 0.8.23 + serde 1.0 this session.
fn merge(base: &mut toml::Table, over: toml::Table) {
    for (k, v) in over {
        match (base.get_mut(&k), v) {
            (Some(toml::Value::Table(b)), toml::Value::Table(o)) => merge(b, o),
            (_, v) => { base.insert(k, v); } // scalars and arrays replace wholesale (D-17)
        }
    }
}
fn load_layer(path: &Path) -> Result<Option<toml::Table>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None), // D-18: missing is fine
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let describe = |e: toml::de::Error| {
        let line = e.span().map(|s| text[..s.start].matches('\n').count() + 1);
        format!("{}{}: {}", path.display(),
                line.map(|l| format!(":{l}")).unwrap_or_default(), e.message())
    };
    // validate alone: unknown keys, wrong types, bad strategy, non-string vars
    UdeManifest::parse_str(&text).map_err(describe)?;
    toml::from_str::<toml::Table>(&text).map(Some).map_err(describe)
}
```
Probe results for `e.message()` (toml 0.8.23) [VERIFIED: probe this session]:
- unknown key: `unknown field `autopr`, expected one of …` at line 3
- unknown table: `unknown field `sinc`, expected `sync` or `vars``
- wrong type: `invalid type: string "yes", expected a boolean`
- non-string var: `invalid type: integer `3`, expected a string`
- strategy as a serde enum with `rename_all = "kebab-case"`: `unknown variant `two-way`, expected `three-way``
- malformed header: `invalid table header\nexpected `.`, `]`` at line 1
- `[sync]`-only file with struct-level `#[serde(default)]`: parses, the omitted `exclude` takes the `Default` value, and an explicit `exclude = []` stays empty

`e.to_string()` (Display) echoes the whole source line. Use `message()` + `span()` and print `file:line: message` instead.

### Pattern 2: Single context builder (D-06)
**What:** `TemplateContext::build(project_dir, roots, project_name, project_type, vars)` (proposed). `roots` holds home/XDG config/XDG data, normalized with `sanitizer::normalize_root` as `detect_for_project` does today. Init, status, pull, push's scan and push's render-back gate all call it with the same arguments.
**Why it is load-bearing:**
- `push_updates` builds `dummy_ctx` from the host (`detect_for_project(local_root, "project", "generic")`, src/sync/mod.rs:2227-2228). Only afterwards does it patch home/XDG into `render_ctx` (2241-2245).
- Status and pull pass the project name `"project"` (src/main.rs:800-804, 967-971), while init passes the directory name (src/main.rs:306-309, 321-325). No managed template uses `project_name` today, but once one does (or uses `vars`), init and sync render differently and the render-back gate refuses valid pushes. The builder should derive the project name and type the same way for every caller.
- Keep the git `user.name`/`user.email` lookup, which reads the project's git config through `run_bounded`.
- `detect_for_project` also resolves the project type from `.ude/state.json` when given `"generic"` (src/template/mod.rs:113-129). D-23's chain should live in one function used by init and sync.

### Pattern 3: Two-phase init (D-10, D-08)
**What:** Build an in-memory plan before any write. The plan is a list of `(rel, action)` with `action ∈ {SkipRecorded, KeepCommitted, KeepGitignore, Write(bytes), BackupThenWrite(bytes, backup_path), RestoreExecBit}` (proposed). Every read that init depends on moves into the pre-flight:
- template reads and renders (today in `materialize_template`/`render_and_write`)
- `fs::read(.gitignore)` (src/main.rs:392)
- `kept_ancestor` renders (566) and the committed-file read (575)
- the local read (591)

Then execute in order: backups (staged temp + persist beside the original), templates (staged), chmod for written scripts, exec-bit restore for existing hooks (IN-01), git config plus `update-index` for written hooks only (WR-03), `state.json`, report.
**Note:** the post-write `scan_project` for missing tracked files (src/main.rs:668-679) is a reporting read. If it can fail with exit 2 it belongs in the pre-flight (D-10 wording).
**Note:** today the directories `scripts/hooks`, `scratch`, `.agents` and `scripts` are created (src/main.rs:341-360) before any template is read. Directory creation is a write and must move after the pre-flight.

### Pattern 4: Strict renderer with a safe diagnostic (D-14..D-16)
```rust
// Mechanics verified against minijinja 2.24.0 this session; field names proposed.
let mut env = minijinja::Environment::new();
env.set_keep_trailing_newline(true);
env.set_undefined_behavior(minijinja::UndefinedBehavior::Strict);
// in render_str_checked:
let tmpl = env.get_template("template").map_err(reduce)?;
let undeclared = tmpl.undeclared_variables(true);          // e.g. {"vars.upstream_repo"}
tmpl.render(ctx).map_err(|e| RenderFailure {
    category: e.kind().to_string(),                         // "undefined value"
    line: e.line(),
    variable: (e.kind() == minijinja::ErrorKind::UndefinedError)
        .then(|| e.range().and_then(|r| template_str.get(r)))
        .flatten()
        .filter(|s| is_plain_identifier_path(s) && s.len() <= 64 && undeclared.contains(*s))
        .filter(|s| secret_scan_passes(s))
        .map(str::to_owned),
})
```
`describe()` becomes e.g. `undefined value at line 2 (vars.upstream_repo)`. Callers prefix the shared template path (`shared_template_path` in main.rs already makes a path relative to the template root).

### Pattern 5: Kept-override state class (D-13)
`ProjectState` today: `version`, `project_type`, `files`, `tombstones` (`#[serde(default, skip_serializing_if = "BTreeMap::is_empty")]`) and `conflicts` (same), with no `deny_unknown_fields` [VERIFIED: src/sync/state.rs:47-60]. A new map (e.g. `project_overrides: BTreeSet<String>` with `#[serde(default, skip_serializing_if = "…is_empty")]`) is additive for *reading*. The catch: an **older** binary loads a file carrying it, silently drops the unknown field, and its next save erases the marker. That reopens the publish hole. Bumping `CURRENT_STATE_VERSION` (now `2`, src/sync/state.rs:66) to 3 makes older binaries refuse the file instead (`v if v > CURRENT_STATE_VERSION => Err(…)`, state.rs:149-150), which is Phase 1 D-07's intent. Recommend v3 with an identity migration from v2 (Open Question 3). Push adds a `skipped_overrides: Vec<PathBuf>` (proposed) to `PushResult::Success` (src/sync/mod.rs:413-438) and folds it into `describe_push_completion`'s `other_skips` (src/main.rs:1390-1409) so the exit is 1.

### Pattern 6: Exclude filter (D-21)
```rust
// glob 0.3.4 docs: MatchOptions::new() = case_sensitive: true, require_literal_separator: false,
// require_literal_leading_dot: false. MatchOptions::default() sets case_sensitive to false: use new().
let opts = glob::MatchOptions { require_literal_separator: true, ..glob::MatchOptions::new() };
let patterns: Vec<glob::Pattern> = cfg.sync.exclude.iter()
    .map(|p| glob::Pattern::new(p))      // compile at config load; error = exit 2 (D-20)
    .collect::<Result<_, _>>()?;
for rel in MANAGED_FILES.iter().map(PathBuf::from)
    .filter(|rel| !patterns.iter().any(|p| p.matches_path_with(rel, opts))) { /* … */ }
```
Check the defaults against `MANAGED_FILES`. The default excludes are `"*.local.*"`, `".ude/overrides/**"`, `"target/**"`, `"node_modules/**"` [VERIFIED: src/manifest/mod.rs:59-75]. None of them match any of the 11 entries `".gitconfig"`, `".gitignore"`, `"scripts/hooks/commit-msg"`, `"scripts/hooks/pre-commit"`, `"scripts/hooks/pre-push"`, `"scripts/check-in-container.sh"`, `"mise.toml"`, `".agents/AGENTS.md"`, `"scratch/sync-personal-env.sh"`, `"scratch/new-worktree.sh"`, `"scratch/check-publish-boundary.sh"` [VERIFIED: src/sync/mod.rs:518-530]. So aligning the defaults (D-19) changes no current status output. The negative control needs a custom pattern, e.g. `exclude = ["scratch/**"]`.

### Anti-Patterns to Avoid
- **`.ok()` on config parse** (src/main.rs:756-758 today): replace with the loader. Swallowing is defect #21.
- **`render_str(...).ok()` then `.or(raw_text)`** (src/sync/mod.rs:1358-1366): this is the D-15 fallback. Propagate a `RenderFailure` instead.
- **Formatting minijinja errors with `{e}`** (main.rs:2068-2069, 2127-2128, 2155-2156; sync/mod.rs:1877-1883): Display quotes template source and, in debug builds, debug context. Switch every init/pull render to `render_str_checked`.
- **`set_debug(true)` to get `template_source()`**: unnecessary. The caller already holds the source and `range()` works without debug.
- **`#[serde(flatten)]` for `vars`**: the key disappears when empty, and every Strict `vars.*` guard then errors (F1/F2).
- **Typed-struct merge for precedence**: can't tell "set to the default value" apart from "unset".

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Glob matching for `exclude` | custom `*`/`**` matcher | `glob::Pattern` 0.3.4 | `**` component rules, bracket classes, separator handling and pattern validation errors |
| Finding referenced template variables | regex over template text | `Template::undeclared_variables(true)` | Handles `set`, loops, filters and nesting; gives dotted names |
| Locating the failing expression | parsing `Error` Display text | `Error::range()` + caller's source + `Error::line()` | Display is unstable and leaks source |
| Unknown-key / type validation | manual table walking | `#[serde(deny_unknown_fields, default)]` + serde enum for `strategy` | Messages and spans come for free (Pattern 1 probe) |
| Atomic backup/write | `fs::write` | `tempfile::NamedTempFile::new_in(parent)` + `persist` (Phase 1 staging pattern, `src/sync/staging.rs`) | No torn files on crash; same pattern as sync |
| Git index mode | editing the index manually | `git update-index --chmod=+x -- <path>` via `process::run_bounded`, only for files init wrote | Bounded subprocess, existing helper `run_git_step` |

**Exception (acceptable small hand-roll):** UTC `YYYYMMDDTHHMMSSZ` from `SystemTime`. No time crate is in the tree. Howard Hinnant's `civil_from_days` integer algorithm is about 15 lines, well known, and easy to test against fixed epochs (e.g. `0 → 19700101T000000Z`, `951782400 → 20000229T000000Z`, a leap day). This is Assumption A2. Same-second collisions: append `-1`, `-2` (discretion), and create the file with `create_new` so an existing backup is never overwritten.

## Runtime State Inventory

This phase is not a rename, but it changes a persisted schema and the meaning of user config files.

| Category | Items Found | Action Required |
|----------|-------------|------------------|
| Stored data | `.ude/state.json` in every initialized project (version `2`). D-13 adds a record class. | Code: additive field + version handling (Pattern 5). Data migration: v2 → v3 identity on load; projects with already-kept files get no marker until the next init (re-init marks kept files). Note this in the plan. |
| Live service config | Remote template repositories (`central_repo`) hold `projects/agents/agents.md.jinja` and `mise.toml.jinja`. The cleaned templates must be published upstream by the operator; ude does not migrate remotes. | Manual/operator: after merge, update the central template repo. Out of scope for code. |
| OS-registered state | None — verified: ude registers no OS services. Git config (`core.hooksPath`, `include.path`) is per repo and unchanged by this phase. | None |
| Secrets/env vars | `GSD_PERSONAL_WORKSPACE` (read by `scratch/sync-personal-env.sh`). Its hard-coded fallback `/var/home/denniyahh/Github/gsd-core-personal-workspace` is removed (D-05). | Code edit only; users who relied on the fallback must set the variable (the script now fails with a message). |
| Build artifacts | None — templates are read at runtime from the template root (`find_templates_dir`, src/main.rs:2018-2034); an installed `~/.local/share/ude/templates` copy would keep old templates. | Operator re-installs templates with the binary; mention in release notes. |

## Common Pitfalls

### Pitfall 1: Default `rg` misses the hidden personal file
**What goes wrong:** D-02's check passes while `template/.agents/AGENTS.md` still says `Personal fork (`denniyahh/gsd-core`)` and `file:///home/denniyahh/...`.
**Why:** `rg` skips hidden paths by default. Only `rg --hidden -uu` found `template/.agents/AGENTS.md` this session. `template/` also has `.gitconfig`, `.gitignore`, `.planning/.mempalace-stage/.gitignore`.
**How to avoid:** back the check with a Rust test over `template_corpus_files()` (src/sanitizer/entropy.rs:376-389). It walks `templates/` and `template/` with walkdir, which includes hidden files. Write any shell form as `rg --hidden -uu`.
**Also:** `template/scratch/ci-mac.sh` and `template/scratch/check-workflow-budgets.sh` still exist as *files* in the legacy tree, and a content grep will not flag their names. D-02 keeps `template/`. Decide whether the test also asserts that no file *name* matches (Open Question 2).

### Pitfall 2: `vars` absent from the context
**What goes wrong:** every `{% if vars.x is defined %}` fails under Strict (F1).
**How to avoid:** a named, always-serialized `vars` field, plus a unit test that renders `{% if vars.nope is defined %}x{% endif %}` with an empty `vars` and expects `""`.

### Pitfall 3: Misnamed variable in diagnostics
**What goes wrong:** `{{ missing | upper }}` reports `upper`.
**How to avoid:** cross-check against `undeclared_variables(true)` (F3). Add that test row.

### Pitfall 4: `deny_unknown_fields` is per struct
**What goes wrong:** unknown keys under `[matrix.project]` pass silently because only `UdeManifest` has the attribute.
**How to avoid:** put `#[serde(deny_unknown_fields)]` on every manifest struct, with one test row per table. Note that `[vars]` is a `BTreeMap<String, String>`: any key is allowed and only non-string values fail.

### Pitfall 5: `SyncConfig` default vs omitted
**What goes wrong:** today an omitted `exclude` deserializes to `[]` (`#[serde(default)]` on the field) while `Default` has four patterns. `environment`/`matrix` are required (src/manifest/mod.rs:5-10), so a `[sync]`-only file fails to parse.
**How to avoid:** struct-level `#[serde(default)]` driven by `impl Default` (probe: an omitted `exclude` gets the `Default` value and `exclude = []` stays empty). The existing `test_default_manifest_roundtrip` and `test_custom_manifest_parsing` must keep passing.

### Pitfall 6: Diagnostics echo source
**What goes wrong:** toml's `Display` prints the offending source line, and minijinja's `Display` quotes template identifiers and tokens.
**How to avoid:** toml → `message()` + span-derived line. minijinja → `RenderFailure` only. Even `message()` quotes a mistyped string value (`invalid type: string "yes"`); that is the user's own file, which is acceptable, but do not log it anywhere persistent.

### Pitfall 7: Backups scanned or published
**What goes wrong:** `mise.toml.ude-…bak` could be committed.
**How to avoid:** D-09 adds `*.ude-*.bak` to `templates/projects/generic/gitignore.repo`. That file already ignores `*.conflict`, `.ude/state.json` and `.ude/.tmp*` [VERIFIED: Read]. `scan_project` iterates the fixed `MANAGED_FILES`, so backups are never scanned as managed files. A *kept* user `.gitignore` does not get the rule (deferred). Init's backup report line should tell the user where backups went.

### Pitfall 8: Init/sync template root disagreement (IN-04)
**What goes wrong:** reproduced in F7.
**How to avoid:** D-24. Init calls `open_sync_templates` (or a non-exiting variant) and holds the `RemoteCache` lock for the whole run. A fetch failure is a pre-flight exit 2.
**Watch:** `open_sync_templates` calls `std::process::exit` on failure (src/main.rs:1912-1945). Init's pre-flight needs a `Result`-returning variant so it can report `Initialization failed: …`. Init today does not read `.ude.toml` at all (only the `Sync` arm does, src/main.rs:756-758), so D-24 depends on the loader landing first.

### Pitfall 9: `MatchOptions::default()` is case-insensitive
**How to avoid:** build from `MatchOptions::new()` [CITED: docs.rs/glob/0.3.4 MatchOptions].

### Pitfall 10: e2e fixtures and `deny_unknown_fields`
`write_push_fixture_manifest` (tests/e2e_lifecycle.rs:2614-2627) writes `[environment] version/profile`, `[matrix.universal] generic`, `[matrix.project] type` and `[sync] central_repo`, all known keys, so it survives `deny_unknown_fields`. Keep `environment.version`/`profile` and `matrix.*` as known (now optional) keys.

### Pitfall 11: Adding `{{ … }}` to a shell script changes how it is handled
`should_render` renders any file whose text contains `{{` (src/template/mod.rs:152-154). Put a `vars` reference into `scratch/new-worktree.sh` and the whole script becomes a template: every literal `{{`, `{%` or `{#` in it must then be escaped, and push's render-back gate applies to it. Keep the shell scripts template-free and parameterize them through env vars or arguments (D-05 already does this for `GSD_PERSONAL_WORKSPACE`).

## Code Examples

### Strict `agents.md.jinja` fragment (D-04)
```jinja
{# Source: probe F1 — valid under Strict when vars is a (possibly empty) map #}
{% if vars.upstream_repo is defined %}
> **Repository context**: fork of `{{ vars.upstream_repo }}`{% if vars.fork_repo is defined %} (this fork: `{{ vars.fork_repo }}`){% endif %}.
{% endif %}
{% if vars.integration_branch is defined %}
* Integration branch: `{{ vars.integration_branch }}`.
{% endif %}
* CI and pre-PR checks: run `mise run check`.
```
The `vars` key names are discretion (`upstream_repo`, `fork_repo`, `integration_branch` are CONTEXT's examples, not existing values).

### `mise.toml.jinja` check task (D-05)
```jinja
{# run arrays: "Array entries run in order. If one fails, the task stops" — mise.jdx.dev/tasks/toml-tasks.html #}
[tasks.check]
description = "Run project checks"
{% if project_type == 'node' %}
run = ["npm test", "npm run lint"]
{% elif project_type == 'rust' %}
run = ["cargo test", "cargo clippy --all-targets -- -D warnings"]
{% else %}
run = "sh -n scripts/hooks/commit-msg scripts/hooks/pre-commit scripts/hooks/pre-push"
{% endif %}
```
Today's template already branches on `project_type == 'node'` / `'rust'` / `else` for `[tools]`, and its `[tasks.check]` runs `./scratch/ci-mac.sh` [VERIFIED: Read templates/projects/agents/mise.toml.jinja]. `--type` accepts `["rust", "node", "polyglot", "generic"]` [VERIFIED: Read src/cli/mod.rs, InitArgs `value_parser`]. `polyglot` falls into `else`, and the generic command is a placeholder (Open Question 4). The clippy flags beyond D-05's "`cargo clippy`" are [ASSUMED]. The `sync:env`/`push:env`/`start:wt` tasks call the scratch scripts and stay.

### WR-03 regression test shape (e2e)
```rust
// Repro from F6, as a hermetic e2e (GitFixture / scrubbed_git helpers in tests/e2e_lifecycle.rs).
// 1. init --type rust; git add -A; commit (--no-verify, commit.gpgsign=false)
// 2. append "# wip" to scripts/hooks/pre-push
// 3. init (re-run), then assert: git diff --cached --name-only prints nothing
// negative control: without step 2, also nothing; and a first init in a fresh repo
// still records mode 100755 for the hooks it wrote
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| minijinja `Lenient` default | Explicit `Strict` (also `SemiStrict` exists: like Strict but `if undefined` is false) | SemiStrict documented in 2.24.0 source (src/utils.rs:209-216) | D-14 locks Strict; SemiStrict would allow bare `{% if vars.x %}` but is not what CONTEXT chose |
| `#[serde(flatten)] extra` | named `vars` namespace | this phase | Contract in users' templates (D-03, costly to reverse) |

**Deprecated/outdated:** remediation 4.2's `--force` (superseded by D-11). Remediation 4.4's "exit 1 on invalid manifest" (superseded by D-20: exit 2).

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | `glob` 0.3.4 semantics with `require_literal_separator: true` are what users expect for `exclude` (`*` does not cross `/`; `*.local.*` matches only top-level files) | Pattern 6 | Users expecting gitignore-style basename matching get no match for nested files; document, or match the basename too |
| A2 | Hand-rolled Hinnant civil-date conversion is acceptable instead of a time crate | Don't Hand-Roll | Low; covered by fixed-epoch unit tests |
| A3 | `glob` 0.3.4 has no build script or other supply-chain concern beyond the legitimacy check | Package audit | Run `mise run supply-chain` (cargo-deny) after adding |
| A4 | Bumping state to v3 is preferable to an additive v2 field | Pattern 5 | v3 makes older binaries refuse the project, which may surprise users running mixed versions; additive v2 lets an old binary erase the override marker |
| A5 | Generic `check` = `sh -n` over the hooks | Code Examples | Hooks may use bash-only syntax; `sh -n` would then fail. Check shebangs, or use the hooks' own interpreter |
| A6 | `cargo clippy --all-targets -- -D warnings` for the rust check task | Code Examples | D-05 says only "cargo clippy" |
| A7 | `upstream/next` in `scratch/new-worktree.sh` is personal workflow (gsd-core's integration branch) and should be parameterized or dropped | Open Q 5 | Not in D-01's regex; leaving it keeps a gsd-core-specific ref in a shared script |

## Open Questions (RESOLVED)

All seven were settled in 04-CONTEXT.md "Resolved after research" (L70-76); each item below points at its line.

1. **`templates/universal/` under the D-15 table.** **RESOLVED:** 04-CONTEXT.md L71.
   - What we know: nothing in `src/` renders it. `allowed_signers.jinja` fails under Strict (needs `maintainer_ssh_pubkey`). `gitleaks.toml` is not valid Jinja.
   - Recommendation: scope D-15's table to what init and sync render (F5), and record `templates/universal` as unrendered and out of scope.
2. **D-02 and file names.** **RESOLVED:** 04-CONTEXT.md L72. Should the regression test also fail on file names (`template/scratch/ci-mac.sh`, `check-workflow-budgets.sh`)? D-01 counts "a reference to a file the store does not ship". Their presence in `template/` is not a reference. Recommendation: content-only check (D-02's wording) plus removing the `copy_required_file` lines in both `new-worktree.sh` copies (`templates/projects/agents/scratch/new-worktree.sh:55-56`, line 116, and the same lines in `template/scratch/new-worktree.sh`).
3. **State version for D-13.** **RESOLVED:** 04-CONTEXT.md L73 (the operator confirms at the 04-09 Task 2 checkpoint). v3 (older binaries refuse) or additive v2 (older binaries drop the marker). Recommendation: v3 (A4), following Phase 1 D-07.
4. **Polyglot and generic `check`.** **RESOLVED:** 04-CONTEXT.md L74 (04-05 Phase notes refine the generic check to the shell each shebang names). D-05 names rust, node and generic. `polyglot` exists as a `--type` value. Recommendation: polyglot runs both the cargo and npm commands; generic runs a POSIX syntax check over shipped shell scripts whose shebang matches (A5).
5. **`upstream/next` base ref** (**RESOLVED:** 04-CONTEXT.md L72; 04-05 reads it from `GSD_PUBLISH_BASE_REF`, default `origin/main`) in `templates/projects/agents/scratch/new-worktree.sh` (and the `template/` copy): not matched by D-01's regex. Recommendation: take the base ref from an argument or env var with a neutral default, not a template variable (Pitfall 11).
6. **"Required archetype assets" (D-10, remediation 4.2.1).** **RESOLVED:** 04-CONTEXT.md L75. Phase 1 deliberately supports a managed path with no template (kept as unmanaged, `MissingUpstream`). Recommendation: "required" = the template for each managed path init would **write** in this run (no record, not kept, not an existing file without a template). Missing → exit 2 in the pre-flight. A missing template for a kept or existing file keeps today's unmanaged behaviour. Today a missing template for an absent file is skipped silently and init still prints its success lines (deferred-items.md "First init reports success when template sources are missing").
7. **Plan count.** **RESOLVED:** 04-CONTEXT.md L76. The roadmap sketches 3 plans, but D-01..D-24 spans ~20 behaviours, and TDD mode wants RED/GREEN per behaviour. Recommended split (`granularity: fine`):
   - (a) config loader + validation + precedence + auto_pr/exclude wiring (TMPL-04)
   - (b) context builder + `vars` + Strict + diagnostics + no-fallback (TMPL-03, D-06)
   - (c) template decoupling + D-02 test (TMPL-01)
   - (d) two-phase init + backups (TMPL-02 core)
   - (e) re-init side effects WR-02/WR-03/IN-01 + kept overrides D-13
   - (f) IN-04 template root

   Hard dependencies: (b) needs (a)'s `vars`; (c) needs (b); (f) needs (a) and (d). Inside each plan, (d) and (e) both edit the init block of `src/main.rs`, so run them sequentially, not in parallel worktrees.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| cargo / rustc | build, tests | ✓ | 1.100.1 | — |
| cargo clippy | `-D warnings` gate | ✓ | 0.1.100 | — |
| cargo-nextest | RED-evidence JUnit (`.config/nextest.toml`) | ✓ | 0.9.152 | `cargo test` (the nextest.toml comment says the RED classifier does not accept its console output) |
| git | init/sync, e2e | ✓ | 2.56.1 | — |
| gh | PR path (auto_pr e2e) | ✓ | (linuxbrew) | stub binary in e2e, as existing tests do |
| mise | `mise run supply-chain` | ✓ | — | run pinned cargo-deny directly |
| gitleaks | supply-chain/secret hooks | ✓ | 8.30.1 | — |
| crates.io network | `cargo add glob` | ✓ (`cargo search`/`cargo info` worked) | — | — |

**Missing dependencies with no fallback:** none.
**Missing dependencies with fallback:** none.

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in test harness + cargo-nextest 0.9.152 (JUnit at `target/nextest/default/junit.xml`) |
| Config file | `.config/nextest.toml` |
| Quick run command | `cargo nextest run --bin ude <filter>` (unit) / `cargo nextest run --test e2e_lifecycle <filter>` (e2e) |
| Full suite command | `cargo test`, then `cargo clippy --workspace --all-targets -- -D warnings`, then `cargo fmt --check` |
| Measured full-suite time | unit ~128 s, e2e ~136 s on this host (debug build, this session) |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| TMPL-01 | No personal refs in `templates/` + `template/`, hidden files included (D-02) | unit | `cargo nextest run --bin ude no_personal_references` | ❌ Wave 0 (reuse `template_corpus_files`) |
| TMPL-01 | node init yields `npm test`, no `cargo`/`ci-mac`; negative: rust yields cargo (D-05) | e2e | `cargo nextest run --test e2e_lifecycle init_node_check_task` | ❌ |
| TMPL-01 | `agents.md` renders repo prose only when `vars` set; empty `vars` renders cleanly (D-04) | unit | `cargo nextest run --bin ude agents_template_vars` | ❌ |
| TMPL-01 | `sync-personal-env.sh` fails with a message when `GSD_PERSONAL_WORKSPACE` is unset | e2e (env_clear) | `… sync_personal_env_requires_workspace` | ❌ |
| TMPL-02 | differing unrecorded uncommitted file → `.ude-<ts>.bak` + overwrite + listed; identical → no backup (D-08) | e2e | `… init_backs_up_modified_unrecorded` | ❌ |
| TMPL-02 | recorded file untouched, no backup (D-07 behaviour pin) | e2e | existing re-init tests + new no-backup assertion | partial |
| TMPL-02 | any pre-flight failure leaves the tree untouched, exit 2 (D-10) | e2e | extend `test_init_refuses_unreadable_gitignore` (tests/e2e_lifecycle.rs:6813) and `test_init_refuses_unreadable_committed_file_without_template` (:8547) to assert no managed file or directory was written | ✅ extend |
| TMPL-02 | WR-02 type change → exit 1 + "run `ude sync pull`" | e2e | `… reinit_type_change_exits_1` | ❌ |
| TMPL-02 | WR-03 uncommitted hook edit not staged (control: no edit) | e2e | `… reinit_does_not_stage_hook_edit` | ❌ |
| TMPL-02 | IN-01 exec bit restored, content and index unchanged | e2e (unix) | `… reinit_restores_hook_exec_bit` | ❌ |
| TMPL-02 | D-13 kept `.gitignore` not published by push (exit 1); an ordinary edit still publishes | e2e | `… push_skips_init_kept_override` (+ extend `test_init_keeps_uncommitted_gitignore_when_template_is_absent` :8470 with a push step, per the todo) | ❌ / ✅ extend |
| TMPL-02 | IN-04 init uses the central_repo root (F7 repro as RED; local-only control) | e2e | `… init_uses_central_repo_template_root` | ❌ |
| TMPL-03 | undefined var fails; `is defined`/`default` pass; `vars` absent vs empty (F1 rows) | unit | `cargo nextest run --bin ude strict_undefined` | ❌ |
| TMPL-03 | diagnostic names template path, line, variable; omits `upper`, `.a.b`, >64 chars and secret-looking names; never echoes source | unit | `… render_failure_variable_name` | ❌ |
| TMPL-03 | scan/status render failure → exit 2, never raw text (D-15) | unit + e2e | `… scan_propagates_render_failure` | ❌ |
| TMPL-03 | every managed template renders under Strict for rust/node/polyglot/generic | unit | `… managed_templates_render_strict` | ❌ |
| TMPL-04 | precedence CLI > project > global > default; tables merge, arrays replace | unit | `cargo nextest run --bin ude manifest_precedence` | ❌ |
| TMPL-04 | malformed / wrong type / unknown key / bad strategy / non-string var / bad glob → exit 2 naming file+line, for init and each sync action | unit + e2e | `… manifest_validation_exit_2` | ❌ |
| TMPL-04 | `[sync]`-only manifest parses; omitted exclude = default; `exclude = []` = none (D-19) | unit | `… manifest_optional_sections` | ❌ |
| TMPL-04 | `exclude` filters scan; negative: default excludes change nothing | unit | `… scan_applies_exclude` | ❌ |
| TMPL-04 | `auto_pr = true` routes a plain push to the PR path; no remote → existing refusal | e2e | `… auto_pr_routes_push` | ❌ |
| TMPL-04 | D-23 type precedence incl. the manifest notice | e2e | `… init_type_precedence` | ❌ |
| D-06 | push scan uses the argument home (todo test: `user_home` ≠ host, template with `{{ user.home }}` → no drift) | unit | `… push_scan_uses_argument_home` | ❌ |

Test names are proposals; the planner fixes them.

### Sampling Rate
- **Per task commit:** `cargo nextest run --bin ude <filter>` or `--test e2e_lifecycle <filter>` for the touched behaviour (< 30 s with a warm build); RED evidence via nextest JUnit.
- **Per wave merge:** `cargo test` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo fmt --check`.
- **Phase gate:** full suite green, `mise run supply-chain` after adding `glob`, then `/gsd-verify-work`.

### Wave 0 Gaps
- [ ] Test helpers building a `TemplateContext` with `vars`: `alice_ctx()` (src/template/mod.rs) and the struct literals in src/sanitizer/mod.rs:753 and src/sync/mod.rs:8862, 9030 need the new field.
- [ ] e2e helper writing a project and a **global** config under a temp `XDG_CONFIG_HOME` (hermetic; set via `cmd.env`, never by printing env).
- [ ] e2e helper for a bare local remote with a custom `templates/` (generalize the F7 repro) for IN-04 and auto_pr.
- [ ] No framework install needed.

## Security Domain

`security_enforcement: true`, ASVS level 1, `security_block_on: high` (`.planning/config.json`).

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | — |
| V3 Session Management | no | — |
| V4 Access Control | partial | Publish boundary: kept overrides never published (D-13), following the `skipped_*` pattern |
| V5 Input Validation | yes | serde `deny_unknown_fields`, typed fields, serde enum for `strategy`, `glob::Pattern::new` validation, string-only `[vars]` |
| V6 Cryptography | no (SHA-256 fingerprints unchanged) | — |
| V7 Error handling / logging | yes | `RenderFailure` no-echo; toml `message()` not Display; variable name gated by identifier regex + `undeclared_variables` + `check_secrets` |
| V12 Files and resources | yes | `refuse_symlink_under` for backup targets; `create_new` for backups; staged writes |

### Known Threat Patterns for this stack

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Template-source or secret echo in diagnostics | Information disclosure | `RenderFailure` fields only; gated variable name (D-16) |
| Config value echoed by toml Display (a token in a mistyped field) | Information disclosure | print `file:line: message()` only |
| `[vars]` value containing a secret rendered into a local file, then pushed | Information disclosure | Push's sanitizer gates run on published text; push's render-back must use the same `vars` (D-06) or valid pushes are refused |
| Init-kept file published over the shared template | Tampering | D-13 override class + push skip |
| Backup written through a symlink | Tampering / elevation | add backup paths to the `refuse_symlink_under` pre-flight; `create_new` |
| Uncommitted edit staged into the index by init | Tampering (integrity of the user's commits) | WR-03 fix |
| Silent fallback to defaults on malformed policy | Tampering (policy bypass, e.g. lost `exclude`) | D-20 loud failure, exit 2 |

## Sources

### Primary (HIGH confidence)
- minijinja 2.24.0 crate source (`~/.cargo/registry/src/…/minijinja-2.24.0`): `src/utils.rs:186-299` (UndefinedBehavior), `src/error.rs:250-350` (Error API), `src/error.rs:159`, `src/template.rs:425`, `Cargo.toml [features]`
- Probe crate against `minijinja = "=2.24.0"` (F1, F3, F5) and `toml = "=0.8.23"` (Pattern 1 messages): scratch runs this session
- Binary built from HEAD source (`998cbda` is the last commit touching src/tests/templates/Cargo.lock) with hermetic repro scripts (F6, F7, F8)
- Repo reads: src/template/mod.rs, src/manifest/mod.rs, src/main.rs (196-760, 1068-1200, 1390-1411, 1907-2320), src/sync/mod.rs (413-453, 518-530, 1130-1420, 1586-1700, 1860-1900, 2205-2250, 4789-4810), src/sync/state.rs:1-70, src/cli/mod.rs, src/sanitizer/entropy.rs:376-389, templates/*, deny.toml, Cargo.toml/Cargo.lock, GEMINI.md
- Planning: 04-CONTEXT.md, REQUIREMENTS.md, docs/REMEDIATION_PLAN.md Track 4, docs/SPECIFICATION.md §3.1, 01-REVIEW-REINIT.md, 01-REVIEW.md IN-04, 01-REVIEW-DISPOSITION.md, 01-VERIFICATION.md frontmatter, deferred-items.md, the three folded todos, STATE.md:237

### Secondary (MEDIUM confidence)
- docs.rs/glob/0.3.4 `Pattern` and `MatchOptions` (fetched this session)
- mise.jdx.dev/tasks/toml-tasks.html (`run` arrays; fetched this session)
- `gsd-tools query package-legitimacy` (glob, globset: OK); `cargo search`/`cargo info`

### Tertiary (LOW confidence)
- None used for recommendations.

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH. Everything is already in the tree except `glob`, which passed the legitimacy check, with docs fetched.
- Architecture: MEDIUM-HIGH. Patterns derive from verified code paths; names are proposals.
- Pitfalls: HIGH. Pitfalls 1-3, 5, 6 and 8 were observed directly this session.

**Research date:** 2026-12-11
**Valid until:** 2027-01-10 (crates are pinned by Cargo.lock; re-check if `minijinja` or `toml` is bumped)
