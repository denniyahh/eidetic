---
phase: "04"
slug: "templates-archetypes-manifest-decoupling"
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2026-12-11"
---

# Phase 04 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution. Source: 04-RESEARCH.md § Validation Architecture.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust test harness + cargo-nextest 0.9.152 |
| **Config file** | `.config/nextest.toml` |
| **Quick run command** | `cargo nextest run --bin ude <filter>` / `cargo nextest run --test e2e_lifecycle <filter>` |
| **Full suite command** | `cargo test && cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check` |
| **Estimated runtime** | ~265 seconds (unit ~128 s, e2e ~136 s, debug build) |

---

## Sampling Rate

- **After every task commit:** Run the touched behaviour's nextest filter (< 30 s warm)
- **After every plan wave:** Run the full suite command
- **Before `/gsd-verify-work`:** Full suite green, plus `mise run supply-chain` after adding `glob`
- **Max feedback latency:** 30 seconds per task

---

## Per-Task Verification Map

Filled by the planner per task. Requirement → test map (proposed names):

| Requirement | Behavior | Test Type | Automated Command | File Exists | Status |
|-------------|----------|-----------|-------------------|-------------|--------|
| TMPL-01 | No personal refs in templates/ + template/ (hidden files) | unit | `cargo nextest run --bin ude no_personal_references` | ❌ W0 | ⬜ pending |
| TMPL-01 | node init → npm test, no cargo/ci-mac | e2e | `cargo nextest run --test e2e_lifecycle init_node_check_task` | ❌ | ⬜ pending |
| TMPL-01 | agents.md repo prose only when vars set | unit | `cargo nextest run --bin ude agents_template_vars` | ❌ | ⬜ pending |
| TMPL-02 | unrecorded differing file → .ude-<ts>.bak; identical → none | e2e | `… init_backs_up_modified_unrecorded` | ❌ | ⬜ pending |
| TMPL-02 | pre-flight failure leaves tree untouched, exit 2 | e2e | extend `test_init_refuses_unreadable_gitignore` | ✅ extend | ⬜ pending |
| TMPL-02 | WR-02 / WR-03 / IN-01 re-init side effects | e2e | `… reinit_*` | ❌ | ⬜ pending |
| TMPL-02 | init-kept file not published by push; ordinary edit publishes | e2e | `… push_skips_init_kept_override` | ❌ | ⬜ pending |
| TMPL-02 | IN-04 init uses central_repo template root | e2e | `… init_uses_central_repo_template_root` | ❌ | ⬜ pending |
| TMPL-03 | Strict undefined rows; vars absent vs empty | unit | `cargo nextest run --bin ude strict_undefined` | ❌ | ⬜ pending |
| TMPL-03 | diagnostic names path/line/variable, never source | unit | `… render_failure_variable_name` | ❌ | ⬜ pending |
| TMPL-03 | scan render failure → exit 2, no raw text | unit+e2e | `… scan_propagates_render_failure` | ❌ | ⬜ pending |
| TMPL-03 | managed templates render under Strict per archetype | unit | `… managed_templates_render_strict` | ❌ | ⬜ pending |
| TMPL-04 | precedence, merge, validation exit 2, optional sections | unit+e2e | `… manifest_*` | ❌ | ⬜ pending |
| TMPL-04 | exclude filters scan; auto_pr routes push; type precedence | unit+e2e | `… scan_applies_exclude`, `… auto_pr_routes_push`, `… init_type_precedence` | ❌ | ⬜ pending |
| D-06 | push scan uses argument home | unit | `… push_scan_uses_argument_home` | ❌ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] TemplateContext test helpers gain the `vars` field (`alice_ctx()`, struct literals in src/sanitizer/mod.rs and src/sync/mod.rs tests)
- [ ] e2e helper writing project + global config under a temp `XDG_CONFIG_HOME` (set via `cmd.env`, never by printing env)
- [ ] e2e helper for a bare local remote with custom `templates/` (IN-04, auto_pr)

---

## Manual-Only Verifications

All phase behaviors have automated verification.

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 30s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
