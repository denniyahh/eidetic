---
phase: 09-snapshots-and-history
fixed_at: 2026-12-31T03:19:48Z
review_path: 09-REVIEW.pass-1.md
iteration: 2
findings_in_scope: 6
fixed: 6
skipped: 0
status: all_fixed
implementation_head: ac874b22f8eb14f1f2d2004ac6bb019c103f5102
---

# Phase 09 Code Review Fix Report

The six fixes were signed in the assigned `feature/phase-09` worktree. The first review covered `f6f59da0e8cfa743c011f9f1ada3c0616a23caa3`. The second reviewed `57c2dd4a697774cc5662f4389f99a24627d9b005` and identified the related nested-root case.

## Fixed Issues

### CR-01: Published rpm-ostree captures can fail their own decoder

- **Commit:** 9672767
- **Issue:** #23
- **Applied fix:** The producer and decoder share the six request kinds. The decoder checks each slot against its screened origin. The CLI regression saves, compares, and names a capture containing every kind. Generated invalid slots and incorrect role pairs are rejected.

### CR-02: A moved project root can prove removal at its old label

- **Commit:** ffd4e1d
- **Issue:** #24
- **Applied fix:** A HOME-relative root carries bounded numeric witnesses of the directories that give it its label. The root directory itself is excluded, so changes to its contents can still support a complete-to-empty comparison. Old project proofs remain readable and are incomparable when their HOME-relative namespace witness is absent. The regressions rename a root and an ancestor, recreate the old label, and retain the positive removal control for stable nested roots.
- **Follow-up:** ac874b2 extends the same check to roots whose labels start at a selected outer root.

### CR-03: Executable reselection inside one directory advances complete history

- **Commit:** cf06664
- **Issue:** #25
- **Applied fix:** Each observation compares the selected program and its regular-file witness around the command. A retargeted symlink or replacement at the same executable path makes the observation unstable. Parent identity remains the basis of lineage across separate stable scans. The regression verifies that one invocation cannot replace the prior complete reference during a change and that a later stable upgrade can.

### WR-01: Catalog-size rejection leaves a body on every retry

- **Commit:** 5b71f1f
- **Issue:** #26
- **Applied fix:** The writer prepares the bounded catalog before installing a body. It still syncs the installed body before replacing the catalog. The generated cap test verifies that a rejected save leaves the prior catalog and existing bodies intact across retries.

### WR-02: Existing-capture naming needs different uncertainty recovery advice

- **Commit:** 57c2dd4
- **Issue:** #27
- **Applied fix:** The specification and docs test require the operator to check the requested baseline-to-capture mapping after uncertain naming and to check the capture ID after an uncertain save.

### CR-04: Nested project roots outside home retain an incorrect label proof after relocation

- **Commit:** ac874b2
- **Issue:** #24
- **Applied fix:** A nested root additionally witnesses its bounded numeric ancestor chain through the selected outer root that supplies its label. An older proof that lacks that witness remains readable and yields a comparison gap. The CLI test reproduces the depth-four move with a recreated manifest at the old label. It also verifies the genuine complete-to-empty removal and that both complete populations keep their references after the move.

## Verification

All focused selectors passed on the restored source. The first five failing controls each removed one guard and hit the intended assertion. The catalog control's output matcher had a quoting error. The raw nextest result shows the intended body-set assertion failing with one extra installed body. All changed files were restored byte for byte before starting the full suites.

Formatting, Linux workspace Clippy with warnings denied, Cargo Machete, offline Cargo deny, the redacted diff scan, and `git diff --check` passed. Cargo deny reported the existing duplicate Syn and yanked Serde warnings. Offline macOS and Windows all-target compile checks passed with warnings in unchanged modules.

The host full locked suite passed at intermediate head `57c2dd4a697774cc5662f4389f99a24627d9b005` with 1,113 passed, zero failed, and two intentional ignores across seven targets. The new depth-cap lifecycle test then failed on that implementation's false removal assertion.

At signed `ac874b22f8eb14f1f2d2004ac6bb019c103f5102`, the repaired fixture and two existing removal controls passed, alongside 14 focused unit and docs checks and seven Phase 08 properties. The final host full locked suite, `cargo test --workspace --locked -- --test-threads=1`, exited 0 with 1,114 passed, zero failed, and two intentionally ignored helper entries across seven targets. The run log and head are recorded in `.gsd/tdd-evidence/09-08/review-fix-final-suite.log` and `.gsd/tdd-evidence/09-08/review-fix-final-suite-head`. The final GSD code review returned clean at the same head. Hosted and non-Linux runtime checks remain unverified.
