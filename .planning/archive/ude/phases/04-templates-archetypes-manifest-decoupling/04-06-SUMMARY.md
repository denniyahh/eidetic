---
phase: 04-templates-archetypes-manifest-decoupling
plan: 06
subsystem: templates
tags: [templates, privacy, tmpl-01, d-01, d-02, legacy-template, regression-test]

requires:
  - phase: 04-templates-archetypes-manifest-decoupling
    provides: "04-05 decoupled templates/projects/agents/{mise.toml.jinja, agents.md.jinja, scratch/*.sh}; render_shipped / scrubbed_command test helpers"
provides:
  - "test_no_personal_references_in_template_corpus: the nine D-02 needles over template_corpus_files() (templates/ and template/, hidden files), 30-file floor, per-needle negative control"
  - "test_legacy_template_mirror_matches_shipped: LEGACY_MIRROR byte-identity, AGENTS.md = empty-vars render, bash -n on every template/scratch/*.sh"
  - "template/ legacy tree cleaned: four files mirrored from templates/, AGENTS.md is the empty-vars render"
  - "template/scratch/ci-mac.sh reads GSD_PUBLISH_BASE_REF (default origin/main), passed into the remote run script through the PREAMBLE heredoc"
affects: [04-07, 04-09, 04-10]

actuals:
  tokens: 5841
  tasks: 2
  commits: 3
plan_head_before: 3ca0b559f6a6d12f7c808375ec47d8688e9b0ccd
plan_head_after: 39fab036280b3a6e4494f74b79974f0a4cbbc146

tech-stack:
  added: []
  patterns:
    - "A legacy mirror is one constant of (legacy, shipped) path pairs plus one test, so retiring template/ deletes one test"
    - "A guard test that passes on arrival gets its RED from a failing control: reintroduce the drift, capture the nextest JUnit failure, restore from HEAD"

key-files:
  created: []
  modified:
    - src/sanitizer/entropy.rs
    - src/template/mod.rs
    - template/mise.toml.jinja
    - template/.agents/AGENTS.md
    - template/scratch/new-worktree.sh
    - template/scratch/sync-personal-env.sh
    - template/scratch/check-publish-boundary.sh
    - template/scratch/ci-mac.sh

key-decisions:
  - "The corpus negative control checks membership, not equality: the /var/home/ needle also contains /home/, so an in-memory /var/home/ line reports two needles"
  - "Mirrored files were written with cat into the existing files, so each keeps its mode (template/scratch/check-publish-boundary.sh stays 0600 while the shipped copy is 0700); the mirror test compares bytes only"
  - "Task 2's RED is a failing control: the test passes on arrival by design, so RED was taken with template/.agents/AGENTS.md temporarily restored to its pre-850dff6 text (fails on the AGENTS assertion at src/template/mod.rs:996), then restored with git checkout"

patterns-established:
  - "LEGACY_MIRROR constant in src/template/mod.rs: add a pair when a shipped file gains a legacy copy"

requirements-completed: [TMPL-01]

coverage:
  - id: D1
    description: "No file under templates/ or template/, hidden files included, holds any of the nine D-02 needles; a test with a 30-file floor and a per-needle negative control fails if one returns"
    requirement: TMPL-01
    verification:
      - kind: unit
        ref: "src/sanitizer/entropy.rs#sanitizer::entropy::tests::test_no_personal_references_in_template_corpus"
        status: pass
      - kind: other
        ref: "rg -q -uu -e 'denniyahh|d10475u5|/home/|/var/home/|ci-mac|check-workflow-budgets|upstream/next|FORK_NOTES|UPSTREAM-GSD-ISSUES' templates/ template/ (exit 1)"
        status: pass
      - kind: unit
        ref: "src/sanitizer/entropy.rs#sanitizer::entropy::tests::test_r11_templates_corpus_zero_hits"
        status: pass
    human_judgment: false
  - id: D2
    description: "The legacy template/ copies match the shipped files: four byte-identical files, AGENTS.md equal to the empty-vars render (a populated render is the negative control), every template/scratch/*.sh passes bash -n"
    requirement: TMPL-01
    verification:
      - kind: unit
        ref: "src/template/mod.rs#template::tests::test_legacy_template_mirror_matches_shipped"
        status: pass
    human_judgment: false
  - id: D3
    description: "template/scratch/ci-mac.sh takes its base ref from GSD_PUBLISH_BASE_REF (default origin/main) for the bundle refs, the echoed remote fetch and GSD_EMITTED_BASE / GSD_AFFECTED_BASE inside the remote run script"
    requirement: TMPL-01
    verification:
      - kind: other
        ref: "bash -n template/scratch/ci-mac.sh; rg -q GSD_PUBLISH_BASE_REF template/scratch/ci-mac.sh"
        status: pass
    human_judgment: true
    rationale: "The script needs an SSH-reachable Mac runner; only syntax, the variable wiring and the duplicate-refspec fetch (scratch git probe) were checked, not a remote run"

duration: 7min
completed: 2026-12-12
status: complete
---

# Phase 04 Plan 06: Legacy Template Cleanup and Corpus Guard Summary

**Both template trees are free of the nine D-02 personal references, held there by a corpus-scan unit test over `templates/` and `template/` and a mirror test that fails when a legacy copy drifts from its shipped source; the legacy Mac CI script now takes its base ref from `GSD_PUBLISH_BASE_REF`.**

## Performance

- **Duration:** 7 min
- **Started:** 2026-12-12T03:49:55Z
- **Completed:** 2026-12-12T03:56:30Z
- **Tasks:** 2
- **Files modified:** 8

## Accomplishments

- `test_no_personal_references_in_template_corpus` scans all corpus files (hidden ones included) with `personal_reference_hits` and lists each file:needle hit.
- The legacy `template/` tree is clean: `mise.toml.jinja` and three scratch scripts copied byte for byte from `templates/projects/agents/`, and `template/.agents/AGENTS.md` is the empty-vars render of `agents.md.jinja`, produced with the crate's own renderer.
- `template/scratch/ci-mac.sh` uses `BASE_REF="${GSD_PUBLISH_BASE_REF:-origin/main}"` for the bundle refs, the verify test, the echoed fetch (`+refs/remotes/$BASE_REF:refs/remotes/$BASE_REF` and `...:refs/remotes/origin/${BASE_REF#*/}`), the PREAMBLE and the two `GSD_*_BASE` values in RUNSCRIPT.
- `test_legacy_template_mirror_matches_shipped` locks the mirror in place.

## Task Commits

1. **Task 1 RED: corpus scan test** - `a25d453` (test)
2. **Task 1 GREEN: clean the legacy tree** - `850dff6` (feat)
3. **Task 2: legacy mirror guard** - `39fab03` (test)

## Files Created/Modified

- `src/sanitizer/entropy.rs` - `PERSONAL_REFERENCES`, `personal_reference_hits`, `test_no_personal_references_in_template_corpus`
- `src/template/mod.rs` - `LEGACY_MIRROR`, `test_legacy_template_mirror_matches_shipped`
- `template/mise.toml.jinja`, `template/scratch/{new-worktree,sync-personal-env,check-publish-boundary}.sh` - mirrored from `templates/projects/agents/`
- `template/.agents/AGENTS.md` - the empty-vars render of the shipped AGENTS template
- `template/scratch/ci-mac.sh` - base ref from `GSD_PUBLISH_BASE_REF`

## TDD Gate Compliance

- **RED (Task 1):** `.gsd/tdd-evidence/04-06/task1-corpus-red.json` (nextest JUnit, exit 100), classifier `RED_EVIDENCE_OK`. Semantic assessment: the target ran, the negative control and the 30-file floor passed, and it failed on the corpus assertion listing 16 file:needle hits, all under `template/`. Not a build, load or fixture fault. A first run failed in the negative control instead (`/var/home/` also matches `/home/`); that run was not used as RED, and the control was fixed to check membership.
- **RED (Task 2):** `.gsd/tdd-evidence/04-06/task2-mirror-red.json`, classifier `RED_EVIDENCE_OK`. This was a failing control: the plan expects the test to pass on arrival, so the pre-Task-1 `AGENTS.md` was restored for the run. The test failed on the AGENTS mirror assertion (src/template/mod.rs:996), and the four byte comparisons before it passed.
- **GREEN:** `850dff6` comes after RED `a25d453`. Both new tests and the three `test_shipped_*` tests pass.
- **REFACTOR:** none needed.

## Verification

- `cargo nextest run --no-tests=fail --bin ude test_no_personal_references_in_template_corpus test_r11_templates_corpus_zero_hits`: 2 passed. `bash -n template/scratch/ci-mac.sh`: exit 0.
- `cargo nextest run --no-tests=fail --bin ude test_legacy_template_mirror_matches_shipped test_shipped_`: 4 passed.
- D-02 rg check over `templates/ template/`: exit 1 (no hits).
- Full gate: `cargo fmt --check` ok; `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo test` 577 unit passed (1 ignored), 169 e2e_lifecycle passed.
- `git config --local --list` was the same before and after the test run, and `git status` showed only this plan's files plus the four pre-existing unrelated changes.
- Duplicate-refspec probe: in a scratch repo outside the checkout, `git fetch` from a bundle with `BASE_REF=origin/main` succeeds even though both refspecs map to `refs/remotes/origin/main` (same source, so git dedupes them).

## Decisions Made

See key-decisions in the frontmatter: the negative control checks membership, file modes are kept, and Task 2's RED is a failing control.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] The negative control assumed each needle reports alone**
- **Found during:** Task 1 (RED)
- **Issue:** `/var/home/` contains `/home/`, so an equality check against `vec![needle]` failed inside the control itself.
- **Fix:** Assert that the hits contain the needle.
- **Files modified:** src/sanitizer/entropy.rs
- **Verification:** RED rerun failed on the corpus assertion only.
- **Committed in:** a25d453

---

**Total deviations:** 1 auto-fixed (1 bug in the new test, fixed before RED was recorded)
**Impact on plan:** None. No scope change.

## Issues Encountered

- The PostToolUse formatter reformatted the temporary render test, so the first exact-string removal missed. It was removed with a pattern match, and `grep -c tmp_render src/template/mod.rs` printed 0 before any commit.
- A bash-command guard flagged ROADMAP.md index drift (04-01..04-03 are on disk but missing from ROADMAP's plan list). This existed before this plan and was not touched here.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Ready for 04-07. Its `*.ude-*.bak` gitignore line holds no needle and adds no file, so both corpus tests stay green whichever plan lands first.
- The legacy `template/` tree stays until its retirement, which is deferred. Retiring it means deleting `LEGACY_MIRROR` and its test, and lowering the corpus floors (`MIN_FILES` 30 here, 33 in R11).

---
*Phase: 04-templates-archetypes-manifest-decoupling*
*Completed: 2026-12-12*

## Self-Check: PASSED

- FOUND: src/sanitizer/entropy.rs, src/template/mod.rs, template/scratch/ci-mac.sh, template/.agents/AGENTS.md
- FOUND: a25d453, 850dff6, 39fab03 (ancestors of HEAD; evaluation-scope lists all three)
