---
phase: "11"
slug: "optional-monitoring-and-reconciliation"
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2027-01-02"
---

# Phase 11 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust test harness, proptest 1.11.0, cargo-nextest 0.9.155 |
| **Config file** | `.config/nextest.toml`, `.github/workflows/full-suite.yml`, `.github/workflows/property-tests.yml` |
| **Quick run command** | `cargo nextest run --locked -E 'test(/monitor|prune|reconcile/)'` |
| **Full suite command** | `cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo nextest run --locked` |
| **Estimated runtime** | Not measured. Cargo may also wait in the host build queue for up to 45 minutes |

---

## Sampling Rate

- **After every task commit:** the quick command and the changed test target
- **After every plan wave:** the full suite
- **Before `/gsd-verify-work`:** the full suite must be green, then the manual host check
- **Max feedback latency:** one task, excluding queue time

---

## Per-Task Verification Map

Task IDs are added when the plans exist. Until then, the map follows the test map in 11-RESEARCH.md.

| Requirement | Behavior | Test Type | File Exists | Status |
|-------------|----------|-----------|-------------|--------|
| MON-01 | The six commands against a fake `systemctl`; only own files are removed; a paused run does nothing | e2e | ❌ W0 | ⬜ pending |
| MON-01 | Unit text is fixed and holds no user input | unit | ❌ W0 | ⬜ pending |
| MON-02, A2 | Supported changes while paused give one net set, and the next run reports nothing | e2e | ❌ W0 | ⬜ pending |
| MON-02, A3 | Denied, then restored collector: one gap, one clear, one removal | e2e | ❌ W0 | ⬜ pending |
| MON-02, A4 | Interruption at each step of a run | unit | ❌ W0 | ⬜ pending |
| MON-02 | Convergence, no removal without complete coverage, skip if unchanged, gap transitions, device number match | property | ❌ W0 | ⬜ pending |
| #33 | Protected captures survive a prune, and the catalog is valid after an interruption | property, unit | ❌ W0 | ⬜ pending |
| #45 | Changes first, equal counts in text and JSON | e2e | ✅ extend | ⬜ pending |
| #46 | Six cases from the issue; `diff` and `history compare` agree | e2e, property | ✅ extend | ⬜ pending |
| #47 | Reason and hint per cause, and no names | unit, docs | ✅ extend | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/phase11_properties.rs`
- [ ] A Phase 11 selection job after the `phase10-tests` pattern, with its guard test
- [ ] A fake `systemctl` that records calls and keeps enabled and active state
- [ ] A synthetic home with one collector that can be denied and restored
- [ ] Prune boundaries in `PublicationBoundary`

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Real units run, pause and resume within the budget | MON-01 | CI has no user session or host inventory | Enable with a release build, trigger the timer and an event, pause, resume, disable. Record CPU, memory and bytes written, without item names |
| Comparison across a reboot (D-22) | MON-02 | Needs a real reboot, which the operator must do | Capture before and after a normal reboot. Record which scopes stay comparable |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
