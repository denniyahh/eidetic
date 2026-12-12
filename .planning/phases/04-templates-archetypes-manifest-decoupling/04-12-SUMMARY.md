---
phase: 04-templates-archetypes-manifest-decoupling
plan: 12
subsystem: templates
tags: [templates, agents-md, scratch-scripts, bash, git, tdd, gap-closure]

requires:
  - phase: 04-templates-archetypes-manifest-decoupling
    provides: "shipped AGENTS template with vars guards (04-04); GSD_PUBLISH_BASE_REF scratch scripts (04-05); legacy template mirror (04-06)"
provides:
  - "Every rendered AGENTS.md and template/.agents/AGENTS.md carry one plain line pointing agents at .agents/AGENTS.local.md"
  - "new-worktree.sh and check-publish-boundary.sh (shipped and legacy) normalize a refs/remotes/ GSD_PUBLISH_BASE_REF once and refuse any non <remote>/<branch> value before acting"
  - "template/scratch/ci-mac.sh carries the same normalize block"
  - "Unit rows that run both scratch scripts in a scratch git repository (ScratchGitFixture)"
affects: [templates, phase-04-verification, 04-13, 04-14, 04-15]

actuals:
  tokens: 5344
  tasks: 2
  commits: 4

plan_head_before: 23600c3750cd0ab79ba2c6b233868060a003e460
plan_head_after: 78b3cf76adae3e9875b7f985c7fb9261bc1d26d0

tech-stack:
  added: []
  patterns:
    - "Scratch scripts run in unit tests against a bare origin plus clone in a temp dir, with HOME, GIT_CONFIG_GLOBAL, GIT_CONFIG_NOSYSTEM and GIT_TERMINAL_PROMPT set on an env-cleared command"
    - "The legacy-only ci-mac.sh is checked against the shipped normalize block line for line instead of a restated copy"

key-files:
  created: []
  modified:
    - templates/projects/agents/agents.md.jinja
    - template/.agents/AGENTS.md
    - templates/projects/agents/scratch/new-worktree.sh
    - templates/projects/agents/scratch/check-publish-boundary.sh
    - template/scratch/new-worktree.sh
    - template/scratch/check-publish-boundary.sh
    - template/scratch/ci-mac.sh
    - src/template/mod.rs

key-decisions:
  - "The AGENTS.local.md pointer is plain text in section 2 of agents.md.jinja, so the vars guards and the template-logic push gate stay unchanged (D-29)"
  - "GSD_PUBLISH_BASE_REF is normalized once with BASE_REF=\"${BASE_REF#refs/remotes/}\" and shape-checked with case ?*/?* before any fetch, worktree or diff; the refusal names both accepted shapes and exits 1 (D-30)"
  - "WR-04 got its own issue #17 with an Attribution section, filed before the RED commit"

patterns-established:
  - "Run shipped shell scripts in unit tests through ScratchGitFixture instead of checking their text"

requirements-completed: [TMPL-01]

coverage:
  - id: D1
    description: "Every archetype's AGENTS.md render (empty and populated vars) has exactly one plain line naming .agents/AGENTS.local.md; the legacy mirror is still the empty-vars render; vars guards unchanged"
    requirement: TMPL-01
    verification:
      - kind: unit
        ref: "src/template/mod.rs#test_shipped_agents_template_points_at_local_rules"
        status: pass
      - kind: unit
        ref: "src/template/mod.rs#test_legacy_template_mirror_matches_shipped"
        status: pass
      - kind: unit
        ref: "src/template/mod.rs#test_shipped_agents_template_vars"
        status: pass
      - kind: unit
        ref: "src/sanitizer/entropy.rs#test_no_personal_references_in_template_corpus"
        status: pass
    human_judgment: false
  - id: D2
    description: "check-publish-boundary.sh: refs/remotes hint names git fetch origin main, plain-shape control, main refused with both shapes, pass with the base present, diff blocked against the normalized base"
    requirement: TMPL-01
    verification:
      - kind: unit
        ref: "src/template/mod.rs#test_publish_boundary_base_ref_rows"
        status: pass
    human_judgment: false
  - id: D3
    description: "new-worktree.sh fetches and creates the worktree for refs/remotes/origin/main and origin/main; main is refused before any fetch, worktree or branch"
    requirement: TMPL-01
    verification:
      - kind: unit
        ref: "src/template/mod.rs#test_new_worktree_fetches_remote_tracking_base_ref"
        status: pass
    human_judgment: false
  - id: D4
    description: "template/scratch/ci-mac.sh carries the shipped normalize block directly after its default line and parses with bash -n; legacy mirrors byte-identical"
    requirement: TMPL-01
    verification:
      - kind: unit
        ref: "src/template/mod.rs#test_legacy_ci_mac_normalizes_base_ref"
        status: pass
      - kind: other
        ref: "cmp templates/projects/agents/scratch/{new-worktree,check-publish-boundary}.sh template/scratch/ (exit 0)"
        status: pass
    human_judgment: false
  - id: D5
    description: "Full gate green"
    verification:
      - kind: other
        ref: "cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test (591 unit passed, 1 ignored; 183 e2e passed)"
        status: pass
    human_judgment: false

duration: 7min
completed: 2026-12-12
status: complete
---

# Phase 4 Plan 12: AGENTS.local.md Pointer and refs/remotes Base Refs Summary

**The shipped AGENTS template and its legacy mirror now tell agents to also read `.agents/AGENTS.local.md` (D-29). The scratch worktree helper, the publish-boundary pre-push check and the legacy ci-mac.sh accept `GSD_PUBLISH_BASE_REF=refs/remotes/<remote>/<branch>` and refuse other shapes before acting (D-30, WR-04, issue #17).**

## Performance

- **Duration:** about 7 min
- **Started:** 2026-12-12T16:33:46.569Z
- **Completed:** 2026-12-12T16:41:24.564Z
- **Tasks:** 2 (both TDD; Task 1 is the tracer)
- **Files modified:** 8

## Accomplishments

- One plain bullet under `## 2. Environment & Tooling` in `templates/projects/agents/agents.md.jinja` and `template/.agents/AGENTS.md`: `* **Local Instructions**: When \`.agents/AGENTS.local.md\` exists, read it as well and follow it alongside this file.` Exactly one inserted line per file, no deletions (`git diff --stat 6cd3e8f`). The vars guards and the push gate are unchanged.
- `new-worktree.sh` and `check-publish-boundary.sh` strip a leading `refs/remotes/` once, right after the kept default line, then a `case` refuses anything that is not `?*/?*` with `GSD_PUBLISH_BASE_REF must be <remote>/<branch> or refs/remotes/<remote>/<branch>, got '<value>'` and exit 1. The check runs before the fetch, so a refused value fetches and creates nothing. The boundary check verifies `refs/remotes/${BASE_REF}`, so its hint now reads `git fetch origin main`.
- Both scripts are copied byte for byte to `template/scratch/`. `template/scratch/ci-mac.sh` has the same block after its line 8, so lines 57, 152, 153 and 199 now receive `<remote>/<branch>`.
- New `ScratchGitFixture` in `src/template/mod.rs` tests: a bare `origin.git` with one commit on main, cloned to `repo`, with HOME and the global git config inside the temp dir and an env-cleared command.
- WR-04 issue with `## Attribution` (2fffdfd, 850dff6, author Dennis Kim with Claude Opus 5.5 co-author, missed safeguard): https://github.com/denniyahhco/universal-dev-env/issues/17, created 2026-12-12T16:35:24Z, before the RED commit `4f5e6c2` (committed 2026-12-12T16:37:16Z).

## Task Commits

1. **Task 1 (RED): AGENTS.local.md pointer row** - `9730041` (test)
2. **Task 1 (GREEN): point agents at AGENTS.local.md** - `0adec66` (feat)
3. **Task 2 (RED): refs/remotes base ref rows** - `4f5e6c2` (test, Refs: #17)
4. **Task 2 (GREEN): accept a refs/remotes base ref in the scratch scripts** - `78b3cf7` (fix, Refs: #17)

No REFACTOR commits were needed.

## TDD Evidence

RED evidence comes from the nextest JUnit report (`target/nextest/default/junit.xml`), checked with `gsd-tools check tdd-red-evidence`. The records are in `.gsd/tdd-evidence/04-12/`, which is git-ignored (`git check-ignore` exit 0). Every record names the qualified test name.

- **Task 1 RED** (`9730041`), record `task1-unit-red`: `RED_EVIDENCE_OK`. `template::tests::test_shipped_agents_template_points_at_local_rules` failed on the count assertion (left 0, right 1) for rust with empty vars. Semantic check: the render succeeded under Strict and the target failed because the template had no pointer line. There was no build, fixture or load fault.
- **Task 2 RED** (`4f5e6c2`), three records, all `RED_EVIDENCE_OK`:
  - `task2-boundary-red`: `test_publish_boundary_base_ref_rows` set up its fixture, and rows d and e passed first. It then failed on row a, whose hint was `git fetch refs remotes/origin/main`. That reproduces WR-04.
  - `task2-worktree-red`: `test_new_worktree_fetches_remote_tracking_base_ref` failed on row a with exit 128: "fatal: 'refs' does not appear to be a git repository". The script aborted under `set -e` at the fetch.
  - `task2-cimac-red`: `test_legacy_ci_mac_normalizes_base_ref` failed because the normalize block did not exist yet. Its reference block comes from the shipped `new-worktree.sh`, which this plan changes together with ci-mac.sh.
  - Each row test stops at its first failing row, so rows c of both behaviour tests were not observed failing separately before GREEN. They pass after GREEN.
- **Tracer gate:** auto chain is active. After `0adec66`, Task 1's verify command was re-run and passed (5/5) before Task 2 started.
- **GREEN:** after `78b3cf7`, Task 2's verify command passed: 5/5 tests, `bash -n` on three scripts, and both `cmp` runs exit 0.

## Files Created/Modified

- `templates/projects/agents/agents.md.jinja`, `template/.agents/AGENTS.md`: the AGENTS.local.md pointer line.
- `templates/projects/agents/scratch/new-worktree.sh`, `templates/projects/agents/scratch/check-publish-boundary.sh` and their `template/scratch/` mirrors: normalize and shape check. The boundary script's rev-parse no longer strips twice.
- `template/scratch/ci-mac.sh`: normalize and shape check after the default line.
- `src/template/mod.rs`: `test_shipped_agents_template_points_at_local_rules`, `ScratchGitFixture`, `test_publish_boundary_base_ref_rows`, `test_new_worktree_fetches_remote_tracking_base_ref`, `test_legacy_ci_mac_normalizes_base_ref`.

## Decisions Made

- The ci-mac test compares ci-mac.sh with the shipped normalize block line for line. It does not restate the block in Rust, so the three copies cannot drift.
- The behaviour tests run the scripts from `shipped_agents(...)`, so they never write into the source checkout. All fixture repositories and the worktrees `new-worktree.sh` creates live under a tempdir outside the repository.

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

- **Known limitation (not fixed, as planned):** the `?*/?*` shape check still accepts `refs/heads/main`. That value fails closed in both scripts (the fetch from a remote named `refs` aborts, and the boundary check blocks the push), but the message is the old misleading one. Adding a `refs/*` refusal arm would close it. Operator call.
- A hook warned about GSD index drift: ROADMAP.md does not list 04-01..04-03-PLAN.md. This predates this plan and was left alone.

## Repository Hygiene

- `git config --local --list` hash and `git worktree list` were the same before and after the test runs.
- `git status --short --ignored -- templates/` is clean.
- `git status` shows only the pre-existing unrelated changes.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

Ready for 04-13. Issue #17 can be closed once this branch lands.

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-12*

## Self-Check: PASSED

- Files: agents.md.jinja, template/.agents/AGENTS.md, src/template/mod.rs, template/scratch/ci-mac.sh FOUND
- Commits: 9730041, 0adec66, 4f5e6c2, 78b3cf7 FOUND (ancestors of HEAD)
