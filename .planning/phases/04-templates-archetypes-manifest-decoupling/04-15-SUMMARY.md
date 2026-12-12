---
phase: 04-templates-archetypes-manifest-decoupling
plan: 15
subsystem: sync
tags: [sync, cli, project-overrides, typesafe, status, pull, docs, tdd, gap-closure]

requires:
  - phase: 04-templates-archetypes-manifest-decoupling
    provides: "FileSyncState.project_override and the push skip (04-09); self-clearing marks (04-13); ude sync resolve --project-only/--publish/--take-template and override_route_lines (04-14)"
provides:
  - "locally_modified_hint(template_root, file, project_override) checks the mark first; status prints 'Locally Modified (project-only override, not published)' and 'Deleted locally (project-only override, deletion not published)' with both route lines, the shared template first"
  - "Pull advice for a locally deleted marked file: 'deleted locally — a project-only override, deletion not published' with both route lines"
  - "typesafe_push_approval returns before any snapshot when .agents/AGENTS.md is marked ('TypeSafe check not needed: .agents/AGENTS.md is a project-only override; push never publishes it') or .ude/state.json is unreadable ('TypeSafe check skipped: could not read .ude/state.json: <e>')"
  - "docs/SPECIFICATION.md: the ude sync resolve subsection and the D-25..D-28 text; IN-02 corrected"
affects: [phase-04-verification]

actuals:
  tokens: 7669
  tasks: 3
  commits: 5

plan_head_before: da3e44d6544fbdc47d38182619fd5e6213db7146
plan_head_after: f6fbb7f0eb2000dac8e65e9b89720a1b48886baf

tech-stack:
  added: []
  patterns:
    - "Every hint for a file push skips checks the mark first, in the same order push checks it"
    - "A gate that sends data to an external API returns before reading the file when the file is never published, or when the state that says so cannot be read"

key-files:
  created: []
  modified:
    - src/main.rs
    - tests/e2e_lifecycle.rs
    - docs/SPECIFICATION.md

key-decisions:
  - "status_needs_attention is unchanged: a differing project-only override keeps ude sync status at exit 1, documented as 'still counts as drift'; whether a marked file should be informational (exit 0) is an open operator question"
  - "Pull loads .ude/state.json once, only when there are pending local deletions; a load error leaves the old advice in place"
  - "Row (e) of the TypeSafe test also asserts the new skip message: today's code already sent nothing (classification failed on the corrupt state), so the message is what proves the new early return runs first"

patterns-established:
  - "override_route_lines is printed under every status, pull and push line for a marked file"

requirements-completed: [TMPL-02]

coverage:
  - id: D1
    description: "Status never says 'ready to push' or 'push to propagate' for a marked file; marked edit and marked deletion read as project-only overrides followed by both routes, shared template first; every --publish line says 'over it' or 'as well'; unmarked control keeps 'ready to push'; status exits 1 throughout"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_status_never_says_ready_to_push_for_override"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_sync_status_exit_code_follows_drift"
        status: pass
    human_judgment: false
  - id: D2
    description: "Pull advice for a marked local deletion names the override and the take-template route first; unmarked control keeps 'push to propagate'; exit code equals the control's (0)"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_pull_advice_honours_override"
        status: pass
    human_judgment: false
  - id: D3
    description: "A marked .agents/AGENTS.md is never sent to TypeSafe and cannot stop the push (policy_shift verdict or secret finding); .gitconfig still publishes; unmarked controls reach the endpoint or stop at the Security Gate; an unreadable state sends nothing; loopback fixture only"
    requirement: TMPL-02
    verification:
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_skips_project_only_agent_rules"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_policy_shift_and_force"
        status: pass
      - kind: e2e
        ref: "tests/e2e_lifecycle.rs#test_typesafe_never_sends_unscanned_or_unpublishable_text"
        status: pass
    human_judgment: false
  - id: D4
    description: "docs/SPECIFICATION.md documents ude sync resolve and its flags, the marking and clearing rules, the stale-clone and pre-v3 routes, pull's real behaviour (IN-02), status and Gate 4 behaviour for overrides, and that a differing override still counts as drift"
    verification:
      - kind: other
        ref: "plan Task 3 rg verify chain (synopsis, pre-v3 route, heading, TypeSafe sentence, drift sentence present; IN-02 sentence, Known limitation and 'kept by init as a project-only override' absent)"
        status: pass
    human_judgment: true
    rationale: "The rg checks prove the required strings are present and the stale ones gone; whether the prose matches the code's behaviour in every clause and reads clearly is a reviewer's judgment"
  - id: D5
    description: "Full gate green"
    verification:
      - kind: other
        ref: "cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test (596 unit passed, 1 ignored; 193 e2e passed) at ed36a2f"
        status: pass
    human_judgment: false

duration: 16min
completed: 2026-12-12
status: complete
---

# Phase 4 Plan 15: Override-Aware Status, Pull and TypeSafe Summary

**`ude sync status` and pull advice now describe a project-only override as `project-only override, not published` and list both ways out, the shared template first, instead of saying "ready to push" or "push to propagate" (WR-02). `typesafe_push_approval` returns before reading a marked `.agents/AGENTS.md` or when `.ude/state.json` cannot be read, so a marked file is never sent to TypeSafe and cannot stop the push (WR-03). docs/SPECIFICATION.md documents `ude sync resolve` and the D-25..D-28 rules.**

## Performance

- **Duration:** about 16 min
- **Started:** 2026-12-12T17:29:29.814Z
- **Completed:** 2026-12-12T17:45:56.379Z
- **Tasks:** 3 (Tasks 1 and 2 TDD; Task 1 is the tracer)
- **Files modified:** 3

## Accomplishments

- `locally_modified_hint` takes `project_override` and returns `project-only override, not published` before every other check, as push does. The status loop passes `s.project_override` and prints `override_route_lines(&s.relative_path, false)` under a marked Locally Modified line, indented six spaces like push.
- The status LocalDeleted arm uses `project-only override, deletion not published` before the boundary match and prints `override_route_lines(&s.relative_path, true)`.
- The pull arm loads the state once when there are pending local deletions. A marked file gets `deleted locally — a project-only override, deletion not published` and both route lines. A load error leaves the old advice.
- `typesafe_push_approval` loads the state right after the exclude check. On `Err(e)` it prints `! TypeSafe check skipped: could not read .ude/state.json: <e>` (stderr) and returns the fallback. For a marked `.agents/AGENTS.md` it prints `ℹ TypeSafe check not needed: .agents/AGENTS.md is a project-only override; push never publishes it` (stdout) and returns the fallback. Both returns come before `scan_agent_rule_snapshot`.
- `status_needs_attention` is byte-identical to 6cd3e8f (sha256 of the function text matches).
- docs/SPECIFICATION.md: a `#### \`ude sync resolve\`` subsection with the synopsis `ude sync resolve <file> [--project-only | --publish | --take-template]`; §2.2 marking (D-25) and re-init clearing (D-26); status override wording, route lines and the drift sentence; pull merges into an override like any recorded file (IN-02), plus the stale-clone and deleted-file route; the new push skip output; the Gate 4 sentence; §3.2 `project_overrides` set and clear points and the `**Files kept before version 3.**` paragraph.
- Issue #14 got an `## Attribution` comment before the first fix commit: https://github.com/denniyahhco/universal-dev-env/issues/14#issuecomment-7656513397 (introduced by fb0980c, author Dennis Kim with a Claude Opus 5.5 co-author; `typesafe_push_approval` from 521db35; missed safeguard: no test compared status, pull advice or the TypeSafe gate with push's decision for a marked file).

## Task Commits

1. **Task 1 (RED): override hints in status and pull** - `4878abd` (test)
2. **Task 1 (GREEN): describe project-only overrides in status and pull** - `741cfa3` (fix, Refs: #14)
3. **Task 2 (RED): TypeSafe and project-only agent rules** - `e84a1f2` (test)
4. **Task 2 (GREEN): never send project-only agent rules to TypeSafe** - `ed36a2f` (fix, Refs: #14)
5. **Task 3: specification text** - `f6fbb7f` (docs)

No REFACTOR commits were needed. Every commit was made with plain `git commit` and hooks enabled (gitleaks: no leaks), and each carries the `Co-Authored-By: Claude Opus 5.5` trailer.

## TDD Evidence

RED evidence comes from the nextest JUnit report (`target/nextest/default/junit.xml`), checked with `gsd_run check tdd-red-evidence`. The records are in `.gsd/tdd-evidence/04-15/`, which is git-ignored (`git check-ignore` exit 0). Every record returned `RED_EVIDENCE_OK`.

- **Task 1 RED** (`4878abd`), records `task1-e2e-red-test_status_never_says_ready_to_push_for_override` and `task1-e2e-red-test_pull_advice_honours_override`:
  - Status test: the unmarked control passed (exit 1, `ready to push`), the mark succeeded and status exited 1. It then failed on the planned marked-line assertion (tests/e2e_lifecycle.rs:9917): the line read `Locally Modified (ready to push)`.
  - Pull test: the unmarked control passed (`push to propagate`), and the marked pull exited 0 like the control. It then failed on the planned advice assertion (tests/e2e_lifecycle.rs:10000): the line read `deleted locally — push to propagate`.
  - Semantic assessment: both targets ran and failed on the planned assertion for the intended reason (the mark was ignored).
- **Tracer gate:** the auto chain is active (`workflow._auto_chain_active` true). Task 1's verify ran 3/3 passed after `741cfa3` before Task 2 started.
- **Task 2 RED** (`e84a1f2`), record `task2-e2e-red-test_typesafe_skips_project_only_agent_rules`: init, the edits and the mark succeeded. The test then failed on row (a)'s zero-connection assertion (tests/e2e_lifecycle.rs:8629). The marked file reached the loopback endpoint (1 connection in the recorded run, 3 in the first run) and the `[policy_shift]` verdict exited the push.
  - Rows probed one at a time against the same code (uncommitted single-row runs, file restored and checked identical afterwards): (b) passed, so the control reaches the endpoint; (c) failed at the Security Gate assertion (`Security Gate: Secret detected in ./.agents/AGENTS.md`); (d) passed, so the control stops at the Security Gate; (e) already sent nothing, because classification failed on the corrupt state. So (e) now also asserts the new `TypeSafe check skipped: could not read .ude/state.json` line, which failed before GREEN.
- **GREEN:** Task 1 verify passed 3/3. Task 2 verify passed 3/3.

### Loopback connections per row (after GREEN)

Measured with a temporary `eprintln!` that was not committed (the file was restored):

| Row | Setup | Connections | Outcome |
|-----|-------|-------------|---------|
| (a) | AGENTS.md marked | 0 | not-needed line, .gitconfig published, AGENTS template unchanged, skip line, exit 1 |
| (b) | unmarked control | 1 | `[policy_shift]`, .gitconfig template unchanged, exit 1 |
| (c) | marked + scanner hit | 0 | no Security Gate line, .gitconfig published, exit 1 |
| (d) | unmarked + scanner hit | 0 | Security Gate names .agents/AGENTS.md and GitHub Personal Access Token, .gitconfig unchanged, exit 1 |
| (e) | state.json is `{` | 0 | skip line, exit 2 |

No row prints the `cli_token()` value. Every row builds `ude` with `typesafe_loopback_cli`, so no test contacts the real TypeSafe API. `test_typesafe_http_status_gate` is unchanged: its function text has the same sha256 at `da3e44d` and at HEAD.

## Files Created/Modified

- `src/main.rs`: `locally_modified_hint` signature and doc; status LocallyModified and LocalDeleted arms; pull advice loop; `typesafe_push_approval` early returns.
- `tests/e2e_lifecycle.rs`: `lines_after`, `assert_publish_route_labelled`, `test_status_never_says_ready_to_push_for_override`, `test_pull_advice_honours_override`, `test_typesafe_skips_project_only_agent_rules` (with its own local `serve` helper).
- `docs/SPECIFICATION.md`: §2.2, §2.3 (status, pull, push, the new resolve subsection), §3.2.

## Decisions Made

See key-decisions in the frontmatter.

## Open Question for the Operator

`ude sync status` still exits 1 while a deliberate project-only override differs from the shared template, because `status_needs_attention` counts Locally Modified and Deleted-locally files whatever their mark. This plan keeps that, as instructed, and documents it in docs/SPECIFICATION.md ("A project-only override that differs from the shared template still counts as drift: `ude sync status` exits 1 while it differs."). **Should a marked file be informational (exit 0) instead?** That would change `status_needs_attention` and one spec sentence, and it waits on the operator's answer.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing Critical, test-side] Row (e) asserts the skip message**
- **Found during:** Task 2 RED
- **Issue:** The plan expected row (e) to be RED today. It was green: the current code already sent nothing because `scan_agent_rule_snapshot` failed on the corrupt state. Zero connections alone could not show that the new early return runs before classification.
- **Fix:** Row (e) also asserts stderr contains `TypeSafe check skipped: could not read .ude/state.json`, which failed before GREEN and passes after it.
- **Files modified:** tests/e2e_lifecycle.rs
- **Committed in:** `e84a1f2` (part of the RED commit)

**Total deviations:** 1 auto-fixed (Rule 2, test-side). **Impact:** the row is stricter than planned; no planned assertion was dropped.

## Issues Encountered

- The bash-command-guard hook kept reporting GSD index drift (ROADMAP.md does not list 04-01..04-03-PLAN.md). This predates this plan and was left alone, as in 04-11 to 04-14.
- In the first Task 2 RED run row (a) saw 3 connections, and in the recorded run it saw 1. The row asserts zero connections, so the count does not affect the result.

## Repository Hygiene

- `git status --porcelain --ignored -- templates` is empty after the full gate. Each new fixture has its own template store.
- The `git config --local --list` hash (`0a22ab1a...`) is the same before and after.
- `git status --short` shows only the four pre-existing unrelated paths.
- `graphify update .` reported the code graph current.

## Known Stubs

None.

## User Setup Required

None. No external service configuration is required.

## Next Phase Readiness

This was the last gap plan. The last 04-VERIFICATION.md gap item, "status hint and TypeSafe approval honour project_override", is met. The phase is ready for re-verification. One operator question stays open: the status exit code for a differing override. Issue #14 stays open for the operator to close after verification.

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-12*

## Self-Check: PASSED

- Files: src/main.rs, tests/e2e_lifecycle.rs, docs/SPECIFICATION.md FOUND. All three new test functions are present.
- Commits: 4878abd, 741cfa3, e84a1f2, ed36a2f, f6fbb7f FOUND (ancestors of HEAD)
