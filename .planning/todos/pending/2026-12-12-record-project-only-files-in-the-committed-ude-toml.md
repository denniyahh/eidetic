---
created: 2026-12-12T18:20:00.000Z
title: Record project-only files in the committed .ude.toml
area: general
severity: minor
files:
  - src/sync/state.rs
  - src/manifest/mod.rs
  - src/init.rs
---

## Problem

Project-only override marks live in `.ude/state.json`, which is per machine and not committed
(Phase 04, D-25..D-27; deferred in 04-CONTEXT.md and recorded as accepted debt in 04-14-PLAN.md).
Two clones of the same project can therefore disagree about which files are project-only: a file
marked by hand with `ude sync resolve <file> --project-only` on one machine is unmarked on
another, where an edit to it would publish. Init's "differs from the template" rule covers the
common case but cannot express a team decision.

## Solution

Add a committed list of project-only paths to the project's `.ude.toml` and have init, status,
push and the TypeSafe approval treat a listed path as marked on every machine. Decide how the
list and the per-machine marks combine (the list should win), validate entries like
`sync.exclude` patterns (no value echoed in errors), and document it in docs/SPECIFICATION.md.
A new config key is a schema change: rate its reversibility at planning time.
