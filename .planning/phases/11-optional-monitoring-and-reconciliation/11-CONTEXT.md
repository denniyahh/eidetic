# Phase 11: Optional monitoring and reconciliation - Context

**Gathered:** 2027-01-02
**Status:** Ready for planning

<domain>
## Phase Boundary

Deliver MON-01 and MON-02 for Linux: opt-in monitoring that can be paused, inspected and stopped, and reconciliation that reports net changes and unobserved intervals after a gap. Issues #33, #45, #46 and #47 are in scope by operator decision.

No new collectors, system-wide service, host repair, notifications or network access. Every existing command keeps working with monitoring off.

</domain>

<decisions>
## Implementation Decisions

All choices below were selected by `--auto`. The operator approved D-02, D-10, D-15 and D-22 on 2027-01-02, so they need no further `checkpoint:decision`. The operator has not reviewed the others individually.

### How monitoring runs

- **D-01:** [auto] Use systemd user units that start a short `eidetic` process and exit: a timer for regular observations and path units for events. Keep no resident process. A daemon would need its own supervision, memory budget and overflow handling, and the draft design excludes a continuous daemon.
- **D-02:** Operator approved 2027-01-02. Add `eidetic monitor` with `enable`, `pause`, `resume`, `status`, `disable` and `run`, in text and versioned JSON. `run` performs one reconciliation by hand and works without any unit installed. Only `enable` writes unit files, after showing what it will install, and `disable` removes only files that Eidetic wrote. — **Reversibility:** costly — scripts and installed user units will depend on the command names and flags
- **D-03:** [auto] Treat an event only as a reason to look again. Each trigger runs a full scan of the enabled scopes and never narrows it to the path that fired. A measured scan took 0.5 to 0.8 seconds on one workstation, and a full scan cannot miss a change because an event was lost or merged.
- **D-04:** [auto] Record at `enable` the scan inputs the units will use: project roots, scope selection, target pin inputs and the host variables that a scan reads. Keep them in a private file outside the history store. A user unit gets a different `PATH` and working directory than a shell, which would change the observed population. Without an explicit `--root`, leave the projects scope out and say so, because a unit's working directory is the home directory.

### Resource budget

- **D-05:** [auto] Start from these provisional limits and confirm them by measurement: one timed observation per hour, at least 5 minutes between event-driven observations, 60 seconds of run time, low CPU and I/O priority, and no more than 0.5% of one CPU averaged over a day. Record CPU time, peak memory, bytes written and wall time on the Fedora host. Publish the measured values and the limits in the specification.
- **D-06:** [auto] When a run is skipped, times out or finds the store busy, leave the last good state intact and record a gap. Do not retry in a loop.

### Pause, resume and gaps

- **D-07:** [auto] `pause` stops the timer and path units and survives logout and reboot until `resume`. `resume` reconciles immediately and then starts the units. `status` shows whether monitoring is enabled, paused or not installed, the last successful observation, standing gaps, history usage and the limits.
- **D-08:** [auto] Compare each scope with its own last complete observation for the same target and population, not simply with the newest capture. Reuse the Phase 9 comparison and absence rules. This is what lets a recovered collector report a real removal with no false one before it.
- **D-09:** [auto] Report an unobserved interval by its two bounding observations. State that a change happened between them and never give an event time, order or author. Name a cause such as `paused` only when Eidetic recorded it, otherwise say unknown. State that an install and removal inside the interval leaves no evidence. Order observations by sequence, and mark the interval uncertain when the clock moved backwards.

- **D-22:** Operator approved 2027-01-02. When two observations are compared, treat a directory as the same one if only its device number differs and its role, inode and a known creation time are equal. A different inode, a different creation time or an unknown creation time never matches. Stored evidence does not change. A changed device number hid a real removal in a test. That reboots cause the change is inferred, so the manual host check must compare captures from before and after a reboot.

### History growth and retention (#33)

- **D-10:** Operator approved 2027-01-02. Never prune automatically. Add `eidetic history prune`, which previews by default and deletes only after confirmation of that exact preview. Always keep named baselines, every capture that a last-complete reference uses, and the newest capture. Warn in `status` and after a save at 80% of any store limit. At the limit, monitoring reports that it cannot save and keeps existing history. — **Reversibility:** one-way — a pruned capture cannot be recovered, and mapping files that name its ID stop resolving
- **D-11:** [auto] Monitoring saves a new capture only when something differs from the latest one: items, coverage status or reasons, source population, versions or target pin. Equal item digests alone are not enough, because the digest leaves out coverage and population. For an unchanged observation, overwrite one small last-checked record, so that the next interval has a correct start.
- **D-12:** [auto] Keep `eidetic scan --save` as it is: every explicit save creates a distinct capture. That is a documented contract. Do not change the catalog or body format to save space.

### Coverage reasons and gap reporting (#47)

- **D-13:** [auto] Report a gap when it appears, when its status or reasons change, and when it clears. Show a standing gap in `status` and do not repeat it as a change on each observation. Treat a renamed reason after an upgrade as a changed reason, not as a cleared gap.
- **D-14:** [auto] Use `access-denied` for a directory that cannot be opened, as the specification already says. Every reason a user can act on gets a fixed hint. Hints and reasons never contain a name, path, link target or system message.
- **D-15:** Operator approved 2027-01-02. Add two reason words, one for a link that leads elsewhere and one for a link to nothing. Existing captures stay readable. An older binary may refuse a capture that holds a new word, but only with a fixed diagnostic and without changing the store. Verify that behavior before shipping and document it. — **Reversibility:** costly — the words are stored in saved captures, so they must stay readable after removal

### Diff reports (#45, #46)

- **D-16:** [auto] The default text report of a saved comparison lists changed, added, removed, unknown and unaligned rows first, and gives equal rows as a count. State an intent gap that applies to every row once. An explicit `--reason` filter still lists the equal rows that it matches. JSON keeps every row, and text and JSON counts stay equal.
- **D-17:** [auto] Compare the full version sets on the factual row: different sets are changed and equal sets are equal, in any order. If screening rejects any member, withhold the whole set. Copying one value from a several-version observation stays refused. `eidetic diff` and `history compare` must agree on whether a versions field changed.

### Privacy and self-observation

- **D-18:** [auto] Unattended runs write only counts, states and capture IDs to the journal. Item names stay in the local history, and the user reads them through a command. Nothing prompts for credentials.
- **D-19:** [auto] Install the units before the first monitored observation, so that Eidetic's own units are in that observation and not reported later as a change. Do not hide them from a scan. Do not watch the history or monitor state directories, because a save would then trigger the next run.

### Acceptance evidence

- **D-20:** [auto] Test through the built command with synthetic homes, disposable stores and a fake `systemctl`. Cover A2, A3 and A4: changes while paused, a denied and restored collector, and an interrupted run. Require that reconciliation gives the same result as a fresh full scan and that the next unchanged run reports nothing. Use a failing control for each guard. Add property tests for convergence, no removal without complete coverage, skip-if-unchanged, gap transitions, prune protection and version-set agreement, in the required CI target. Run one manual check with real user units on the Fedora host without committing its output.
- **D-21:** [auto] Do not claim all of A2. A scan records only the presence and kind of a configuration path and has no editor-extension collector, so it cannot see an edited preference or a removed extension. Test the supported equivalents (a tool added, a runtime upgraded, a configuration path created or deleted, an application removed) and report the two missing cases as uncovered. Closing them needs a new collector and a decision on content fingerprints, which the Phase 8 privacy rule forbids today.

### Claude's Discretion

Module layout, unit names, the exact watched directories, the state file format, flag spelling and test helpers. Choose watched directories from the sources that collectors already read, and document that path units are not recursive and which changes wait for the timer.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Scope and acceptance
- `.planning/ROADMAP.md` — Phase 11 goal, success criteria and issues in scope
- `.planning/REQUIREMENTS.md` — MON-01 and MON-02
- `docs/PRD-v0.1.md` — R2, R3 and R6, and acceptance cases A2, A3, A4 and A10
- `docs/ENVIRONMENT_HISTORY.md` — "Catching up after monitoring stops" and the trust rules for comparisons

### Contracts this phase extends
- `docs/SPECIFICATION.md` — Sections 2.4 (scan, coverage reasons, known limits), 2.5 (history store, bounds, exit codes) and 2.6 (diff reports and filters)
- `AGENTS.md` — Host constraints, privilege boundaries and workspace ownership
- `DECISIONS.md` — The pending entries on monitoring boundaries and cadence, which this phase should settle

### Earlier decisions
- `.planning/phases/08-system-discovery/08-CONTEXT.md` — Collector privacy, coverage and host safety
- `.planning/phases/09-snapshots-and-history/09-CONTEXT.md` — Immutable captures, last-complete references and retries
- `.planning/phases/10-semantic-diffs-and-profile-editing/10-CONTEXT.md` — Diff evidence rules and the approved public interface

### Issues
- https://github.com/denniyahh/eidetic/issues/33 — Measured history growth
- https://github.com/denniyahh/eidetic/issues/45 — Diff output size
- https://github.com/denniyahh/eidetic/issues/46 — Version sets, with six cases a fix must cover
- https://github.com/denniyahh/eidetic/issues/47 — Coverage reasons and gap changes, as narrowed by the operator
- https://github.com/denniyahh/eidetic/issues/32 — User services can lose comparability when the runtime directory is replaced. Not in scope, but it affects reconciliation after a reboot
- https://github.com/denniyahh/eidetic/issues/38 — `history.busy` in parallel Cargo tests, cause unknown
- https://github.com/denniyahh/eidetic/issues/40 — Reason filters and side-specific rows, next to the D-16 change

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `src/scan/history/mod.rs` `save` takes the writer lock before it scans and then publishes. Reconciliation can share this path.
- `src/scan/history/store.rs` derives `last_complete` from the captures and rejects a catalog where the two differ. Pruning must keep every referenced capture and the highest sequence.
- `src/scan/history/compare.rs` holds the gap and change kinds. It compares two captures, while D-08 needs a reference per scope.
- `src/scan/coverage.rs` holds the reason words and `hint`, which today advises only on `root-too-broad`.
- `src/profiles/evidence.rs` `retained_value_gap` withholds every version list that does not have exactly one entry. `unique_scalar` and `select_scalar` guard copying separately.
- `src/profiles/diff/report.rs` renders the diff text.
- `src/profiles/save.rs` shows the preview, token and confirm pattern that pruning can follow.

### Established Patterns
- Errors are fixed dotted codes and never echo input, paths or system text.
- History is Linux only, and other systems get a fixed unsupported code.
- The binary is synchronous, with no async runtime and no logging crate. External tools run through `src/process.rs`.
- Tests check the specification tables and limits against the code, so both change together.

### Integration Points
- `src/cli/mod.rs` and `src/main.rs` for the new command. Give it its own module with a `run` function.
- `HOST_VARS` in `src/scan/mod.rs` lists the variables that D-04 must carry into the units.
- `.github/workflows/property-tests.yml` for the required property selections.

</code_context>

<specifics>
## Specific Ideas

- Pause, add a tool, upgrade a runtime, create a configuration path and remove an application. Resume and expect one net change set, then an unchanged run that reports nothing.
- Deny one collector, run twice, restore it, then remove an item. Expect one gap report, one cleared report and one removal.
- Install and remove a tool inside one pause. Expect no change and a stated unobserved interval.
- Use the reproduction in issue #46 as the version-set acceptance case.

</specifics>

<deferred>
## Deferred Ideas

- Detecting edited preferences and editor extensions, which A2 names. This needs a new collector and a privacy decision. Phase 13 records A2, so it should be settled before then.
- Comparing user services across sessions and reboots (#32).
- Automatic retention rules, desktop notifications, system units and macOS monitoring.
- Support for provider-specific link layouts, removed from #47 by the operator.

</deferred>

---

*Phase: 11-Optional monitoring and reconciliation*
*Context gathered: 2027-01-02*
