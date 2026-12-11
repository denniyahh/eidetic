# Phase 4: Templates, Archetypes & Manifest Decoupling - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-11
**Phase:** 04-templates-archetypes-manifest-decoupling
**Areas discussed:** Personal references & template variables, Re-initialization safety, Strict rendering & diagnostics, .ude.toml loading & precedence, Template root for init (IN-04)
**Mode:** --auto. Every area was auto-selected and Claude picked the recommended option. The user answered no questions.

---

## Personal references & template variables

| Option | Description | Selected |
|--------|-------------|----------|
| Namespaced `[vars]` → `vars.<name>`, fork prose gated on vars, unshipped-script prose removed | Clean for every user; keeps fork workflow available via config | ✓ |
| Flatten vars into `extra` (top-level keys) | Collides with built-in context keys | |
| Delete all fork-specific prose | Loses the operator's fork workflow outright | |

**Choice:** [auto] recommended (D-01..D-06). Clean check covers `templates/` and `template/`.

## Re-initialization safety

| Option | Description | Selected |
|--------|-------------|----------|
| Recorded files stay sync-owned; timestamped `.bak` only for unrecorded, uncommitted, differing files; pre-flight before writes | Matches roadmap SC2 and keeps Phase 1's re-init rule | ✓ |
| Refuse overwrite unless `--force` (remediation 4.2 text) | Conflicts with roadmap SC2 backup semantics | |
| Back up and overwrite recorded files too | Breaks Phase 1 ancestor ownership; pull already merges | |

**Choice:** [auto] recommended (D-07..D-13). Also closes Phase 1 deferrals WR-02, WR-03, IN-01 and the init-kept publish hole.

## Strict rendering & diagnostics

| Option | Description | Selected |
|--------|-------------|----------|
| `UndefinedBehavior::Strict` everywhere; variable name shown only if identifier-shaped and passes the secret scan | Fails fast without breaking Phase 2's no-echo rule | ✓ |
| SemiStrict | Leaves some undefined uses silent | |
| Show minijinja's full error detail | Echoes template source (Phase 2 forbids) | |

**Choice:** [auto] recommended (D-14..D-16). Removes the raw-text fallback at `src/sync/mod.rs:1362`.

## .ude.toml loading & precedence

| Option | Description | Selected |
|--------|-------------|----------|
| CLI > project > global > defaults; per-key table merge, arrays replace; strict validation, exit 2 | Deterministic and catches typos | ✓ |
| Whole-file replacement per layer | Global settings vanish when any project file exists | |
| Lenient parse (ignore unknown keys) | Typos silently fall back to defaults (remediation defect #21) | |

**Choice:** [auto] recommended (D-17..D-23). Exit 2 instead of remediation's exit 1, per the Phase 3 contract.

## Template root for init (IN-04)

| Option | Description | Selected |
|--------|-------------|----------|
| Use the remote cache when `central_repo` is set; reproduce IN-04 first | Init and sync agree; avoids building for an unverified finding | ✓ |
| Leave init on local templates | Leaves the Phase 1 deferral open | |

**Choice:** [auto] recommended (D-24).

## Claude's Discretion

Var key names, the backup timestamp helper, the glob crate, where the config loader lives. Checkpoints were skipped (single pass).

## Deferred Ideas

Retiring `template/`, a `--no-pr` flag, `allow_overrides` behaviour, `.ude/` rules in a kept `.gitignore`, crate author metadata. 13 of 16 todo matches were reviewed and not folded (keyword-only matches); see CONTEXT.md.
