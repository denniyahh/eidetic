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

Task IDs are plan and task numbers, with one row per task. The commands are in the `<automated>` element of each task.

| Task ID | Requirement | Behavior | Test Type | File Exists | Status |
|---------|-------------|----------|-----------|-------------|--------|
| 11-01 T1 | MON-02, #46 | Version sets are compared as sets on the factual row | e2e, unit | ✅ extend | ⬜ pending |
| 11-01 T2 | MON-02, #46 | Six cases from the issue; `diff` and `history compare` agree | e2e, property | ✅ extend | ⬜ pending |
| 11-01 T3 | MON-02, #45 | Changes first, equal counts in text and JSON | e2e | ✅ extend | ⬜ pending |
| 11-02 T1 | MON-02, #47 | A denied Homebrew or mise directory is `access-denied` with a hint, and no names | e2e, unit | ✅ extend | ⬜ pending |
| 11-02 T2 | MON-02, #47 | Two words for links that lead elsewhere and to nothing | unit, docs | ✅ extend | ⬜ pending |
| 11-03 T1 | MON-02, #47 | Cause of a configuration path or provider directory that cannot be examined | e2e, unit | ✅ extend | ⬜ pending |
| 11-03 T2 | MON-02, #47 | Cause in packages, services and projects, with unchanged statuses and items | unit | ✅ extend | ⬜ pending |
| 11-04 T1 | MON-02, #47 | A hint decision for every reason, shown by the scan and by `history compare` | e2e, docs | ✅ extend | ⬜ pending |
| 11-04 T2 | MON-02, D-15 | An unknown reason word refuses one capture and leaves the store unchanged | e2e | ✅ extend | ⬜ pending |
| 11-05 T1 | MON-01, #33 | Prune changes nothing before its exact preview is confirmed | e2e | ❌ W0 | ⬜ pending |
| 11-05 T2 | MON-01, #33 | Protected captures survive a prune, and the catalog is valid after an interruption | property, unit | ❌ W0 | ⬜ pending |
| 11-05 T3 | MON-01, #33 | A save warns at 80% of each store limit | unit, docs, e2e | ❌ W0 | ⬜ pending |
| 11-06 T1 | MON-02, D-22 | A real removal is reported across a changed device number | e2e | ✅ extend | ⬜ pending |
| 11-06 T2 | MON-02, D-22 | What may and may not match across a changed device number | property, unit | ❌ W0 | ⬜ pending |
| 11-07 T1 | MON-02 | Each scope is compared with its own last complete observation, before and after the save alike | unit | ❌ W0 | ⬜ pending |
| 11-07 T2 | MON-02, #33 | A prune plan keeps the references of the comparison | unit | ❌ W0 | ⬜ pending |
| 11-07 T3 | MON-01 | The moved private-file checks refuse what they refused before | unit, e2e | ✅ extend | ⬜ pending |
| 11-08 T1 | MON-01, MON-02 | Two observations by hand give the net change per scope | e2e | ❌ W0 | ⬜ pending |
| 11-08 T2 | MON-01, D-10 | Inputs, start of a record, 80% warning and report contract | e2e, unit, docs | ❌ W0 | ⬜ pending |
| 11-08 T3 | MON-01, #33 | An unsafe state is refused, and neither a manual save nor a prune hides a change | e2e | ❌ W0 | ⬜ pending |
| 11-09 T1 | MON-02, A3 | Denied, partly denied and restored collector: one removal, and a withdrawn addition | e2e, unit | ❌ W0 | ⬜ pending |
| 11-09 T2 | MON-02 | Manual saves, prune and a missing capture during a gap | e2e, unit | ❌ W0 | ⬜ pending |
| 11-09 T3 | MON-02 | Convergence with a full scan, with partial and failed scopes, and no removal without complete coverage | property | ❌ W0 | ⬜ pending |
| 11-10 T1 | MON-02, #33 | An unchanged run saves nothing, and any difference named in D-11 is saved | e2e, unit, property | ❌ W0 | ⬜ pending |
| 11-10 T2 | MON-02, A3, #47 | Each gap appears, changes and clears once, for every coverage status | e2e, unit, property | ❌ W0 | ⬜ pending |
| 11-11 T1 | MON-02, D-18, D-10 | Bounded interval with an unknown cause, and an unattended line without names and with the 80% warning | e2e, unit | ❌ W0 | ⬜ pending |
| 11-11 T2 | MON-01, D-06 | A busy or full store is recorded without a retry | e2e, unit | ❌ W0 | ⬜ pending |
| 11-11 T3 | MON-02, A4 | Interruption at each step of a run | unit, e2e | ❌ W0 | ⬜ pending |
| 11-12 T1 | MON-01 | Preview, confirmed installation and first observation; unit text is fixed and holds no user input | e2e, unit | ❌ W0 | ⬜ pending |
| 11-12 T2 | MON-01, D-04 | Unattended runs give the same observation as the shell that enabled them | e2e, property, unit | ❌ W0 | ⬜ pending |
| 11-12 T3 | MON-01 | Only files that Eidetic wrote are removed | e2e, unit | ❌ W0 | ⬜ pending |
| 11-13 T1 | MON-01, MON-02, A2 | One net change after a pause, and a cause only from a record, also for a short outage | e2e, unit | ❌ W0 | ⬜ pending |
| 11-13 T2 | MON-01, D-07 | Status shows state, gaps and limits and changes nothing | e2e, unit, docs | ❌ W0 | ⬜ pending |
| 11-13 T3 | MON-01, D-06 | A failed or interrupted pause or resume stays paused | e2e, unit | ❌ W0 | ⬜ pending |
| 11-14 T1 | MON-01, MON-02, A2 | The documented journey, with five supported changes as one net set | e2e, docs | ❌ W0 | ⬜ pending |
| 11-14 T2 | MON-02, A3, A4, A10 | Acceptance cases in one history, each guard with a failing control | e2e, property | ❌ W0 | ⬜ pending |
| 11-14 T3 | MON-01, MON-02 | The CI job runs every new test of the phase, fails on an empty, missing or red selection, and no selection matches an older test | unit | ✅ extend | ⬜ pending |
| 11-15 T1 | MON-01, D-05 | Cost of saving and unchanged runs with a recorded project folder, in a new and in a nearly full history | host measurement | ❌ W0 | ⬜ pending |
| 11-15 T2 | MON-01, D-05, D-20, D-22 | Real units of the build that ships, a pause and a restart. A change repeats the runs and steps that it affects | manual, host table, unit, e2e | ❌ W0 | ⬜ pending |
| 11-15 T3 | MON-01, D-05 | The published budget uses the highest measured cost of a run that saves, names the history size and belongs to the checked build | unit, e2e | ❌ W0 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/phase11_properties.rs`
- [ ] A Phase 11 selection job after the `phase10-tests` pattern, with its guard test
- [ ] A fake `systemctl` that records calls and keeps enabled and active state
- [ ] A synthetic home with one collector that can be denied as a whole, denied in one tool directory with its siblings visible, and restored
- [ ] Prune boundaries in `PublicationBoundary`

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Real units run, pause and resume within the budget | MON-01 | CI has no user session or host inventory | Enable with a release build, trigger the timer and an event, pause, resume, disable. Record CPU with the share of the user manager, memory and bytes written for runs that save and runs that do not, with the recorded project folder, the size of the history and without item names. After a change because of the results, repeat the affected runs and steps with the new build |
| Comparison across a reboot (D-22) | MON-02 | Needs a real reboot, which the operator must do | Capture before and after a normal reboot. Record which scopes stay comparable |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
