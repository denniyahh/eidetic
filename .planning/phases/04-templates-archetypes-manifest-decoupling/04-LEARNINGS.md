---
phase: 04
phase_name: "Templates, Archetypes & Manifest Decoupling"
project: "Universal Development Environment (UDE)"
generated: "2026-12-12"
counts:
  decisions: 8
  lessons: 7
  patterns: 8
  surprises: 7
missing_artifacts:
  - "04-UAT.md"
---

# Phase 04 Learnings: Templates, Archetypes & Manifest Decoupling

## Decisions

### Template values live in a `[vars]` table, read as `vars.<name>`
Personal values (fork name, integration branch, upstream repo) were removed from the shared templates. Users now set them in a `[vars]` table in `.ude.toml` (UDE's per-project config file), and templates read them only through the `vars.` prefix. Template prose that uses them is guarded with `is defined`.

**Rationale:** A separate namespace cannot collide with any built-in key. The context file marks this as costly to reverse, because the table name becomes a contract in users' files.
**Source:** 04-CONTEXT.md (D-03, D-04)

---

### One function builds the render context for every code path
Init, sync scan/status, pull and push's render-back gate all build their `TemplateContext` through one function that takes explicit home and config roots and never reads the host home behind the caller's back.

**Rationale:** Otherwise init and push could render the same template differently once `vars` exist, and the render-back gate would refuse valid pushes.
**Source:** 04-CONTEXT.md (D-06), 04-02-SUMMARY.md

---

### Re-init backs up unowned files and leaves recorded files to `ude sync pull`; no `--force` flag
Re-running `ude init` copies a managed file that has no state record, is uncommitted and differs from the template to `<file>.ude-<UTC stamp>.bak` before overwriting. Files with a state record are never rewritten by init; `ude sync pull` (3-way merge with `.conflict` sidecars) refreshes them.

**Rationale:** This meets the roadmap's backup requirement without a destructive flag, and keeps Phase 1's rule that sync owns recorded files.
**Source:** 04-CONTEXT.md (D-07, D-08, D-11)

---

### Init works in two phases: validate everything, then write
All reads, template renders, asset checks and backup copies finish before the first managed write. Any failure exits 2 and leaves the project untouched.

**Rationale:** A half-initialized project is worse than a refused one, and exit code 2 already means 'UDE could not do its job' from Phase 3.
**Source:** 04-CONTEXT.md (D-10), 04-07-SUMMARY.md

---

### Files init keeps are recorded as 'project-only overrides' in `.ude/state.json`, which moves to version 3
A project-only override is a file the project deliberately differs on. Push skips it (exit 1) while pull still merges upstream changes into it. The state file schema gained a `project_overrides` list; version 2 files migrate in memory on load and a file newer than the binary is refused, never reset. The operator chose the version bump explicitly.

**Rationale:** An older binary would silently drop the new list, so a version bump is the safe way to change the schema (Phase 1 D-07).
**Source:** 04-09-SUMMARY.md, 04-CONTEXT.md (D-13)

---

### Use `globset` instead of `glob` for `sync.exclude` patterns
The operator picked the `globset` crate. The executor first checked it: no `build.rs`, a dual MIT/Unlicense license already allowed by the repo's deny policy, long-established and not yanked. Matching options are set explicitly and the glob error text is not echoed.

**Rationale:** The operator wanted matching that scales to many patterns in one pass. The verifier notes the two failed plan artifact checks for `glob` are due to this decision.
**Source:** 04-04-SUMMARY.md, 04-VERIFICATION.md

---

### Strict undefined-variable rendering everywhere, with no fallback to raw template text
Every render (init, scan, pull, the push gate) uses minijinja's Strict undefined mode. A render failure is reported and exits 2, naming the template and line. The variable name appears only if it is a plain identifier that passes the secret scan.

**Rationale:** A silent fallback to raw text could publish or compare wrong content; diagnostics are pasted into logs, so they must not quote template source.
**Source:** 04-CONTEXT.md (D-14, D-15, D-16), 04-03-SUMMARY.md

---

### A kept file counts as an override only if its content differs from the render (the CR-01 fix)
Marking now compares CRLF-insensitive fingerprints and marks only files that differ from the render or have no template. Marks also clear themselves when the file matches again (pull, re-init, removal), and `ude sync resolve <file> --project-only | --publish | --take-template` lets a user set or clear a mark by hand. `--take-template` backs up local bytes first and lists the route that needs no shared-template change before the one that overwrites it.

**Rationale:** The original rule marked every committed managed file, so a fresh clone's push published nothing. CRLF-insensitive comparison matches what status already treats as In Sync.
**Source:** 04-11-SUMMARY.md, 04-13-SUMMARY.md, 04-14-SUMMARY.md, 04-VERIFICATION.md

---

## Lessons

### Green tests and a clean security audit still shipped a blocker
The first verification scored 46/47 and found CR-01: init marked every committed managed file as a project-only override, so `ude sync push` from any fresh clone published nothing. The earlier tests only started from a state where the mark was already correct, and the security audit reasons about threats, not about whether the feature works from a clone.

**Context:** Plans 04-11..04-15 were added to close it. Verification reproduced the clone scenario with the built binary and used the previous run's failing result as the control.
**Source:** 04-VERIFICATION.md, 04-REVIEW-DISPOSITION.md

---

### Test the journey that real users take, with a failing control
The fix added an end-to-end test (`test_clone_init_edit_push_publishes`) that clones a project, runs init, edits and pushes, with the original checkout as a control and a positive control where a team-edited file must still be skipped.

**Context:** A marker feature needs tests for both directions: it must skip what it should and publish what it should.
**Source:** 04-11-SUMMARY.md, 04-VERIFICATION.md

---

### A one-way marker needs a way back
The original override marks could be set but never cleared (WR-01), so one mistaken mark was permanent. Self-clearing marks and the three `resolve` flags were added in plans 04-13 and 04-14.

**Context:** Any state that suppresses publishing needs an automatic exit and a manual one.
**Source:** 04-REVIEW-DISPOSITION.md, 04-13-SUMMARY.md, 04-14-SUMMARY.md

---

### Fixing the first-round defects created two new ones in the new commands (WR-05, WR-06)
The re-review found that a mark on a file with no state record can be cleared by `--publish` but not set again, while status advises `--take-template`, which refuses. It also found that the route lines and the `--publish` confirmation promise publication for files push never publishes (local-only paths, template-logic files). Both fail safe. They remain open as follow-up warnings and do not reopen the phase goal.

**Context:** The user-facing messages of a recovery feature need the same checking as its logic; WR-05 and WR-06 stayed open at phase close.
**Source:** 04-REVIEW.md, 04-REVIEW-DISPOSITION.md, 04-VERIFICATION.md

---

### Messages and hints can disagree with what push does
WR-02 and WR-03: status said 'ready to push' for a file push always skips, and the TypeSafe gate (UDE's external API check of agent rules) could send a project-only `.agents/AGENTS.md` and stop the push over a file push would skip. 04-15 made status and the gate read the mark first.

**Context:** Every place that predicts push behaviour should read the same state push reads.
**Source:** 04-REVIEW.md, 04-15-SUMMARY.md, 04-VERIFICATION.md

---

### Scratch scripts mishandled `refs/remotes/...` base refs
The boundary check accepted a `refs/remotes/origin/main` base ref that the shipped scripts then mishandled (WR-04, tracked as issue #17). All five scripts now strip the prefix once and refuse values without a slash before any fetch or diff. `refs/heads/<branch>` is still accepted with a misleading message (IN-09).

**Context:** Shape checks and the code that uses the value must agree on every accepted form.
**Source:** 04-12-SUMMARY.md, 04-REVIEW-DISPOSITION.md

---

### Moving 'is a clean tree' checks before writes needed fixture care
Running directory creation after planning meant the git identity lookup failed for new projects, so the nearest existing directory is now used. Git's background auto-maintenance also left a transient lock that made a snapshot test fail about once in four parallel runs; the fixture now disables it.

**Context:** Two-phase init changes when things happen; hidden background work can break tree-snapshot tests.
**Source:** 04-07-SUMMARY.md

---

## Patterns

### Plan, then apply: collect intents first, write last
Init builds a plan (including state-record intents) with no writes, then applies it. Collecting override paths while planning, and marking exactly those, replaced matching on action kinds afterward.

**When to use:** Any command that must refuse cleanly before touching the user's tree.
**Source:** 04-07-SUMMARY.md, 04-11-SUMMARY.md

---

### Refuse-before-write for user-invoked overwrites
`--take-template` checks path, state, open conflicts, template, symlinks and render first; then backs up with a never-overwrite create; then stages; files commit before state.

**When to use:** Any command that replaces a user's file on request.
**Source:** 04-14-SUMMARY.md

---

### Failing control instead of a RED test that was already green
When a new test passed before its fix, the plans proved the test meaningful by running it against the plan-base source in a fresh target dir, or by adding an assertion that fails first.

**When to use:** TDD plans where earlier work already made a row pass.
**Source:** 04-01-SUMMARY.md, 04-15-SUMMARY.md

---

### Each e2e project gets its own template store and the source tree is snapshotted
Clone and probe tests copy `templates/` into each project and assert the source `templates/` is unchanged before and after.

**When to use:** Tests that run init and push, which could otherwise write into the real checkout.
**Source:** 04-11-SUMMARY.md, 04-VERIFICATION.md

---

### Isolate the e2e harness from the host's global config
`ude_command` defaults `XDG_CONFIG_HOME` to an uncreated temp path, so a developer's own config cannot change what a test fetches or publishes. Tests prove this with a temp-root control and a failing control.

**When to use:** Any harness that runs a binary which reads user-level config.
**Source:** 04-VALIDATION.md, 04-SECURITY.md (T-04-31)

---

### Redact diagnostics by keeping only key names
Config and render errors cut every quoted value from the parser's message and keep key names and line numbers, with sentinel tests against the raw message.

**When to use:** Errors that users paste into issues or logs.
**Source:** 04-01-SUMMARY.md, 04-SECURITY.md (T-04-01)

---

### Keep copies of a script's logic from drifting by comparing line for line
The ci-mac test compares the script with the shipped normalize block line for line instead of restating it in Rust.

**When to use:** Logic duplicated across `template/`, `templates/` and a script.
**Source:** 04-12-SUMMARY.md

---

### Run mutation testing on new gate functions
`cargo mutants` on the new template functions found one survivor (`c == '_'` flipped); added rows, and the rerun caught all 11 mutants.

**When to use:** Small validation functions guarding secrets or identifiers.
**Source:** 04-03-SUMMARY.md

---

## Surprises

### The roadmap's personal URL did not exist in any template
The literal `github.com/d10475u5/...` address appeared only in crate author fields; the real personal references were agent prose, `mise.toml` tasks and scratch scripts, including references to scripts the store does not ship.

**Impact:** The definition of 'personal reference' was widened to usernames, home paths and missing-file references, backed by a corpus test.
**Source:** 04-CONTEXT.md (D-01, D-02), 04-06-SUMMARY.md

---

### Parameterizing AGENTS.md made it unpushable
Guards added to `agents.md.jinja` count as template logic, which push's earlier gate refuses to publish over. A local AGENTS.md edit is now skipped, with a hint to use `.agents/AGENTS.local.md`, and 18 TypeSafe e2e tests that assumed a logic-free template had to be updated.

**Impact:** The TypeSafe path is reached only through a plain agent template. The operator was told.
**Source:** 04-05-SUMMARY.md, 04-12-SUMMARY.md

---

### The generic container script still runs `cargo` for every archetype
The node archetype's generated `mise.toml` has no Cargo or `ci-mac`, but `scripts/check-in-container.sh` still defaults to a Rust image and runs `cargo test` and `cargo clippy`.

**Impact:** The 'no Rust for node' negative control held for generated tasks but not for every file init writes. Left as a follow-up.
**Source:** 04-05-SUMMARY.md

---

### Projects initialized before this phase can still publish kept files
A file kept by an earlier init already has a state record, and re-init never re-records, so it never gets the marker.

**Impact:** A documented known limitation, presented to the operator with the version decision.
**Source:** 04-09-SUMMARY.md

---

### A plan's expected failure point was wrong in several plans
The `vars` publish test could not pass until push used the caller's context; a pull test saw the scan reject the template before pull did; a RED row was already green. Each was recorded as a deviation.

**Impact:** Small plan-ordering errors, caught by the test gate and fixed without changing scope.
**Source:** 04-02-SUMMARY.md, 04-03-SUMMARY.md, 04-15-SUMMARY.md

---

### One e2e test failed once in a full parallel run
`test_typesafe_http_status_gate` failed once during 04-09 under load, passed alone and in two later full runs, and did not recur in the final verification run (789 passed, 1 skipped). It is tracked as issue #18 and is possibly timing-sensitive.

**Impact:** An intermittent test is still open and not caused by that plan.
**Source:** deferred-items.md, 04-09-SUMMARY.md, 04-VERIFICATION.md

---

### `ude sync status` and `ude sync push` both exit 1 forever while a genuine override exists
A deliberate project-only override keeps both commands at exit 1, so neither can serve as a CI gate in such a project. Status exit 1 was kept by plan, and the operator should decide both exit codes together.

**Impact:** An open operator decision (IN-08) left for follow-up.
**Source:** 04-VERIFICATION.md, 04-REVIEW-DISPOSITION.md

---
