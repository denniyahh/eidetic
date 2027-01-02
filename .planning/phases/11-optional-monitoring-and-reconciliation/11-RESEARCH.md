# Phase 11: Optional monitoring and reconciliation - Research

**Researched:** 2027-01-02
**Domain:** systemd user units, inotify path watches, immutable capture store, per-scope reconciliation (Rust CLI, Linux)
**Confidence:** MEDIUM (HIGH for the in-repo findings and the measured cost, MEDIUM for systemd behavior, which was read and not run)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

All choices below were selected by `--auto`. The operator has not reviewed them individually. D-02, D-10 and D-15 need the operator's answer before the code that implements them is written. Plan each as a `checkpoint:decision`.

#### How monitoring runs

- **D-01:** [auto] Use systemd user units that start a short `eidetic` process and exit: a timer for regular observations and path units for events. Keep no resident process. A daemon would need its own supervision, memory budget and overflow handling, and the draft design excludes a continuous daemon.
- **D-02:** [auto] **Operator approval required.** Add `eidetic monitor` with `enable`, `pause`, `resume`, `status`, `disable` and `run`, in text and versioned JSON. `run` performs one reconciliation by hand and works without any unit installed. Only `enable` writes unit files, after showing what it will install, and `disable` removes only files that Eidetic wrote. — **Reversibility:** costly — scripts and installed user units will depend on the command names and flags
- **D-03:** [auto] Treat an event only as a reason to look again. Each trigger runs a full scan of the enabled scopes and never narrows it to the path that fired. A measured scan took 0.5 to 0.8 seconds on one workstation, and a full scan cannot miss a change because an event was lost or merged.
- **D-04:** [auto] Record at `enable` the scan inputs the units will use: project roots, scope selection, target pin inputs and the host variables that a scan reads. Keep them in a private file outside the history store. A user unit gets a different `PATH` and working directory than a shell, which would change the observed population. Without an explicit `--root`, leave the projects scope out and say so, because a unit's working directory is the home directory.

#### Resource budget

- **D-05:** [auto] Start from these provisional limits and confirm them by measurement: one timed observation per hour, at least 5 minutes between event-driven observations, 60 seconds of run time, low CPU and I/O priority, and no more than 0.5% of one CPU averaged over a day. Record CPU time, peak memory, bytes written and wall time on the Fedora host. Publish the measured values and the limits in the specification.
- **D-06:** [auto] When a run is skipped, times out or finds the store busy, leave the last good state intact and record a gap. Do not retry in a loop.

#### Pause, resume and gaps

- **D-07:** [auto] `pause` stops the timer and path units and survives logout and reboot until `resume`. `resume` reconciles immediately and then starts the units. `status` shows whether monitoring is enabled, paused or not installed, the last successful observation, standing gaps, history usage and the limits.
- **D-08:** [auto] Compare each scope with its own last complete observation for the same target and population, not simply with the newest capture. Reuse the Phase 9 comparison and absence rules. This is what lets a recovered collector report a real removal with no false one before it.
- **D-09:** [auto] Report an unobserved interval by its two bounding observations. State that a change happened between them and never give an event time, order or author. Name a cause such as `paused` only when Eidetic recorded it, otherwise say unknown. State that an install and removal inside the interval leaves no evidence. Order observations by sequence, and mark the interval uncertain when the clock moved backwards.

#### History growth and retention (#33)

- **D-10:** [auto] **Operator approval required.** Never prune automatically. Add `eidetic history prune`, which previews by default and deletes only after confirmation of that exact preview. Always keep named baselines, every capture that a last-complete reference uses, and the newest capture. Warn in `status` and after a save at 80% of any store limit. At the limit, monitoring reports that it cannot save and keeps existing history. — **Reversibility:** one-way — a pruned capture cannot be recovered, and mapping files that name its ID stop resolving
- **D-11:** [auto] Monitoring saves a new capture only when something differs from the latest one: items, coverage status or reasons, source population, versions or target pin. Equal item digests alone are not enough, because the digest leaves out coverage and population. For an unchanged observation, overwrite one small last-checked record, so that the next interval has a correct start.
- **D-12:** [auto] Keep `eidetic scan --save` as it is: every explicit save creates a distinct capture. That is a documented contract. Do not change the catalog or body format to save space.

#### Coverage reasons and gap reporting (#47)

- **D-13:** [auto] Report a gap when it appears, when its status or reasons change, and when it clears. Show a standing gap in `status` and do not repeat it as a change on each observation. Treat a renamed reason after an upgrade as a changed reason, not as a cleared gap.
- **D-14:** [auto] Use `access-denied` for a directory that cannot be opened, as the specification already says. Every reason a user can act on gets a fixed hint. Hints and reasons never contain a name, path, link target or system message.
- **D-15:** [auto] **Operator approval required.** Add two reason words, one for a link that leads elsewhere and one for a link to nothing. Existing captures stay readable. An older binary may refuse a capture that holds a new word, but only with a fixed diagnostic and without changing the store. Verify that behavior before shipping and document it. The alternative is one shared reason with a general hint and no stored change. — **Reversibility:** costly — the words are stored in saved captures, so they must stay readable after removal

#### Diff reports (#45, #46)

- **D-16:** [auto] The default text report of a saved comparison lists changed, added, removed, unknown and unaligned rows first, and gives equal rows as a count. State an intent gap that applies to every row once. An explicit `--reason` filter still lists the equal rows that it matches. JSON keeps every row, and text and JSON counts stay equal.
- **D-17:** [auto] Compare the full version sets on the factual row: different sets are changed and equal sets are equal, in any order. If screening rejects any member, withhold the whole set. Copying one value from a several-version observation stays refused. `eidetic diff` and `history compare` must agree on whether a versions field changed.

#### Privacy and self-observation

- **D-18:** [auto] Unattended runs write only counts, states and capture IDs to the journal. Item names stay in the local history, and the user reads them through a command. Nothing prompts for credentials.
- **D-19:** [auto] Install the units before the first monitored observation, so that Eidetic's own units are in that observation and not reported later as a change. Do not hide them from a scan. Do not watch the history or monitor state directories, because a save would then trigger the next run.

#### Acceptance evidence

- **D-20:** [auto] Test through the built command with synthetic homes, disposable stores and a fake `systemctl`. Cover A2, A3 and A4: changes while paused, a denied and restored collector, and an interrupted run. Require that reconciliation gives the same result as a fresh full scan and that the next unchanged run reports nothing. Use a failing control for each guard. Add property tests for convergence, no removal without complete coverage, skip-if-unchanged, gap transitions, prune protection and version-set agreement, in the required CI target. Run one manual check with real user units on the Fedora host without committing its output.
- **D-21:** [auto] Do not claim all of A2. A scan records only the presence and kind of a configuration path and has no editor-extension collector, so it cannot see an edited preference or a removed extension. Test the supported equivalents (a tool added, a runtime upgraded, a configuration path created or deleted, an application removed) and report the two missing cases as uncovered. Closing them needs a new collector and a decision on content fingerprints, which the Phase 8 privacy rule forbids today.

### Claude's Discretion

Module layout, unit names, the exact watched directories, the state file format, flag spelling and test helpers. Choose watched directories from the sources that collectors already read, and document that path units are not recursive and which changes wait for the timer.

### Deferred Ideas (OUT OF SCOPE)

- Detecting edited preferences and editor extensions, which A2 names. This needs a new collector and a privacy decision. Phase 13 records A2, so it should be settled before then.
- Comparing user services across sessions and reboots (#32).
- Automatic retention rules, desktop notifications, system units and macOS monitoring.
- Support for provider-specific link layouts, removed from #47 by the operator.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| MON-01 | Pause and resume optional monitoring within measured resource budgets. Events trigger reobservation, with full reconciliation after uncertain gaps. | Unit layout and its limits (Pattern 1), pause design (Pattern 2), measured cost (Measured Cost), run protocol with a started marker (Pattern 5) |
| MON-02 | Report net differences and unknown intervals without inventing event times. Missing coverage cannot establish deletion. | Per-scope references (Pattern 4), existing absence rule in `compare.rs`, gap transitions (Pattern 6), and the device-number finding, which today turns a reboot into a gap for every scope (Pitfall 1, Open Question 1) |
</phase_requirements>

## Summary

The phase needs no new crates. systemd does the scheduling, the Phase 8 scan does the observing, and the Phase 9 store and comparison rules do most of the reconciling. What is new is a small monitor module (configuration, run state, unit files), a reference choice per scope, and a prune operation. The four issues come first, because monitoring builds on their output and retention behavior.

Three findings should shape the plans:

1. **A reboot probably breaks comparison for every scope, not only user services.** Scope evidence stores the device number, and btrfs device numbers on this host change between boots or mounts. In a controlled test, changing only the device number turned a reported removal into `different-population` with no changes. Catching up after a power-off is a core case of MON-02, so this needs an operator ruling (Open Question 1).
2. **Pausing by disabling the units would make Eidetic report itself.** The user-services scope lists timer and path units with their enabled state. D-07 reconciles before it restarts the units, so the resume observation would see them disabled and the next one enabled. Use a pause marker with `ConditionPathExists=` and `systemctl --user stop`, and leave enablement alone.
3. **A path unit must not start the scan directly.** The five-minute spacing cannot come from `StartLimitIntervalSec=`, because hitting that limit puts the path unit in a failed state and it stops watching. Let the path unit start a five-minute settle timer that starts the scan.

One scan cost about 1.25 s of CPU here, half of it inside the user systemd manager, where the unit's own accounting does not see it. Hourly runs use about 0.035% of one CPU. The worst case of event-driven runs all day is about 0.45%, just under the 0.5% limit in D-05.

**Primary recommendation:** Finish #46, #45, #47 and #33 first, then build `eidetic monitor run` as a one-shot reconciliation that is fully tested without systemd, and add the units last. Settle D-02, D-10, D-15 and Open Question 1 before the code that depends on them.

## Architectural Responsibility Map

This is a local CLI, so the tiers are local components.

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Scheduling, catch-up, event wake-up | systemd user manager (timer and path units) | — | D-01: no resident Eidetic process |
| Spacing and merging of events | systemd (settle timer) | CLI (re-checks the pause marker) | A timer that is already running merges later events |
| Observation | CLI scan engine (`src/scan`) | — | D-03: every trigger is a full scan |
| Reference choice and net difference | CLI history module (`src/scan/history`) | — | It owns evidence, lineage and absence rules |
| Run state, gaps, last-checked record | CLI monitor module, private files beside the store | — | D-04 and D-11: outside the history store |
| Persistence and pruning | History store (`store.rs`) | — | One writer lock and one publication point |
| Unit install and removal | CLI monitor module calling `systemctl --user` | systemd | D-02: only `enable` writes unit files |
| CPU, memory and time limits | systemd (service cgroup) | CLI (existing collector timeouts) | The manager can kill a stuck run |
| Report rendering | CLI (`src/profiles/diff/report.rs`, `src/scan/report.rs`) | — | #45, #46 and #47 change only presentation and classification |

## Project Constraints

The repository has no `CLAUDE.md`. These come from `AGENTS.md` [VERIFIED: AGENTS.md:20-60]:

- Never suggest or run `dnf`. The host `/usr` is read-only.
- Inspect without root. Never prompt for or block on a password.
- `brew` commands are not read-only, so read `INSTALL_RECEIPT.json` files instead. No watch or run may call `brew`.
- Call `chezmoi status` only with `--skip-secrets`.
- Do not read unbounded system logs.
- Commit `.planning/` only on `workspace/denniyahh`. Implement in linked worktrees and keep work for `develop` free of workspace files.

`DECISIONS.md` has two entries this phase should settle, both PENDING: "Directory Monitoring Boundaries" and "Triggering / Execution Cadence" [VERIFIED: DECISIONS.md:12-13].

## Standard Stack

### Core

| Component | Version | Purpose | Why Standard |
|-----------|---------|---------|--------------|
| systemd user units | 262.2 (host) | Timer, path watch, resource limits | Already on the host, no daemon to supervise (D-01) |
| `serde`, `serde_json` | as locked in `Cargo.lock` | Monitor state and versioned JSON | Used by the store and every report |
| `tempfile` | as locked | Staged writes and atomic replace | The store's publication pattern |
| `sha2` | as locked | Prune preview token | Same as `src/profiles/save.rs` |
| `directories` | as locked | State directory | `Store::resolve` uses it |
| `clap` | as locked | New commands | Existing CLI |
| `src/process.rs` | in repo | Running `systemctl` | Existing bounded runner |

### Supporting

| Component | Version | Purpose | When to Use |
|-----------|---------|---------|-------------|
| `proptest` | as locked (dev) | Invariants in D-20 | `tests/phase11_properties.rs` |
| `cargo-nextest` | 0.9.155 | Full test run | Avoids `history.busy` under parallel `cargo test` (#38) |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Path unit and settle timer | `inotify` or `notify` crate in a daemon | Excluded by D-01 |
| Settle timer | `StartLimitIntervalSec=0`, an early exit in the binary and a pending flag that the hourly timer picks up | Fewer units, but a busy directory starts a process per event, and an event can wait an hour |
| Pause marker and stop | `systemctl --user disable --now` | Simpler and also survives a reboot, but creates false changes in user-services (Pitfall 2) |

**Installation:** none. No package is added.

## Package Legitimacy Audit

This phase installs no external packages, so the legitimacy gate does not apply.

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## Measured Cost

Measured on the Fedora host on 2027-01-02 with the installed debug build, the real home directory and a temporary `XDG_STATE_HOME`. The machine has 4 CPUs and had a load average near 48, so wall times are inflated [VERIFIED: five saves measured in this session].

| Quantity | Value |
|----------|-------|
| Wall time | 2.0 to 6.8 s (issue #33 recorded 0.5 to 0.8 s on a quieter machine) |
| CPU, Eidetic and its children | about 0.54 s |
| CPU added in the user systemd manager | 0.61 to 0.66 s |
| CPU added in `rpm-ostreed` | about 10 ms, or about 86 ms when it has to start |
| Peak memory | 31 MB RSS for the largest process, 26 to 52 MB PSS for the process tree |
| Written per save | 280 to 568 KB |
| Written per unsaved scan | 0 KB |
| Snapshot body | about 206 KB |
| Catalog growth per save | 4,944 bytes, and the whole catalog is rewritten each time |

The manager's share comes from `systemctl --user list-unit-files`. That command alone cost it 0.63 to 0.65 s, against 6 ms or less when idle.

| Load | CPU per day | Share of one CPU |
|------|-------------|------------------|
| 24 hourly runs | about 30 s | 0.035% |
| 24 hourly and 288 event runs (worst case at 5-minute spacing) | about 393 s | 0.455% |
| D-05 limit | 432 s | 0.5% |

What follows for the plan:

- The worst case has under 10% headroom. A slower host or a larger inventory would exceed the limit. Report the measured value as a host result, not a guarantee.
- `CPUQuota=` or cgroup accounting on the service misses the manager's half. The specification should state both numbers.
- Without skipping, hourly saves would fill the 8 MiB catalog after about 1,690 captures, or 70 days. The 80% warning (D-10) comes at about 1,360 captures of this size.
- Not measured: a release build, a quiet machine and a cold cache. D-05 asks for a confirming measurement, so plan it with the release build.

## Architecture Patterns

### System Architecture Diagram

```text
 enable/resume            hourly timer            watched path changes
      |                  (Persistent=yes)                 |
      |                        |                     path unit
      |                        |                          |
      |                        |                  settle timer, 5 min
      |                        |                  (later events merge)
      |                        +------------+-------------+
      |                                     v
      |                     service: paused marker? --yes--> skipped
      |                                     | no
      +------------------------->  eidetic monitor run  <---- by hand
                                            |
                              take history writer lock --busy--> record gap, exit
                                            |
                              write "started" marker
                                            |
                              full scan with the recorded inputs
                                            |
                       per scope: newest earlier complete capture with
                       the same target, versions and population
                          |                 |                  |
                       none found      scope complete     scope partial
                          |                 |                  |
                     start of record   net difference     gap, never a
                     or gap            added/removed/     removal
                                       modified
                          +-----------------+------------------+
                                            |
                       same as the last monitored observation?
                          | yes                          | no
                 update last-checked only        publish a new capture
                          +-----------------+------------------+
                                            |
                       write state: observation ID, standing gaps,
                       last-checked time; clear "started"
                                            |
                       journal: counts, states and capture IDs only
```

### Recommended Project Structure

```text
src/
├── monitor/
│   ├── mod.rs        # run(action): enable, pause, resume, status, disable, run
│   ├── state.rs      # private config and state files, atomic replace
│   ├── units.rs      # fixed unit text, install, removal, systemctl calls
│   └── report.rs     # text and versioned JSON
├── scan/history/
│   ├── reconcile.rs  # per-scope references and net differences
│   └── prune.rs      # preview, token, confirmed removal
tests/
└── phase11_properties.rs
```

Put the private files in `$XDG_STATE_HOME/eidetic/monitor/`, beside `history/`, with the store's `0600` and `0700` modes. The layout is discretionary.

### Pattern 1: Path unit, settle timer, one-shot service

**What:** Four units. The hourly timer and the settle timer both start the same one-shot service. The path unit starts the settle timer.

**Why:** systemd starts a unit that is already active only once, so events during the five minutes merge and the scan runs after them.

**Facts that fix the design** (man pages from systemd 262.2 on this host):

- Path units use inotify. When the triggered unit ends, the paths are checked again at once. If the service hits its start rate limit, the path unit fails too [CITED: systemd.path(5)]. The source sets `PATH_FAILURE_UNIT_START_LIMIT_HIT` and leaves the waiting state, so watching stops [CITED: github.com/systemd/systemd v262 src/core/path.c, `path_trigger_notify_impl`].
- `TriggerLimitIntervalSec=` and `TriggerLimitBurst=` default to 2 s and 200. Hitting that limit also fails the path unit until it is restarted [CITED: systemd.path(5)].
- While the triggered unit is active, the path unit does not watch. For `PathChanged=` the check afterwards never fires, because it requires `!from_trigger_notify` [CITED: path.c, `path_enter_running` and `path_spec_check_good`]. A change made before the scan starts is still seen by that scan. **A change made during the scan can wait for the next hourly run.** Document this.
- inotify does not watch below the named directory [CITED: inotify(7)].
- `Persistent=` works only with `OnCalendar=` and runs once at activation if a run was missed while the timer was inactive [CITED: systemd.timer(5)]. Calendar timers missed during suspend fire once after resume, while monotonic timers pause during suspend [CITED: systemd.timer(5)].
- `AccuracySec=` defaults to one minute [CITED: systemd.timer(5)].
- With `RemainAfterElapse=no`, an elapsed timer is unloaded and can be started again. With the default `yes`, a second start has no effect [CITED: systemd.timer(5)]. The settle timer needs `no`.
- A `Type=oneshot` service has no start timeout by default, and `RuntimeMaxSec=` has no effect on it. Set `TimeoutStartSec=60` [CITED: systemd.service(5)].
- Without lingering, the user manager stops when the last session ends, so monitoring stops too [CITED: loginctl(1)]. This host has lingering on [VERIFIED: loginctl, this session]. `status` should report it. `enable` must not change it.

The unit text under Code Examples passes `systemd-analyze --user verify` with a stand-in binary, and a control with an unknown key was reported [VERIFIED: run in this session]. No unit was installed or started, so the whole chain still needs the manual check in D-20.

### Pattern 2: Pause with a marker, without disabling

**What:** `pause` writes `monitor/paused` and runs `systemctl --user stop` on both timers and the path unit. `resume` reconciles, removes the marker, then starts the units. Every unit carries `ConditionPathExists=!%S/eidetic/monitor/paused`.

**Why it survives a reboot:** an enabled unit is started at login, its condition fails, and it stays inactive. A failed condition is not a unit failure [CITED: systemd.unit(5)].

**Why not disable:** `services.rs` runs `list-unit-files --type=service,timer,path,socket` [VERIFIED: src/scan/services.rs:130-137], and issue #32 shows that an enabled state changed to disabled is reported as a change. D-07 reconciles first and starts the units afterwards, so disabling would produce one false change at resume and another at the next run.

**Details:**

- `run --scheduled` must check the marker itself as well. A run by hand works while paused (D-02).
- Write the marker before stopping the units, and remove it only after the resume observation is recorded. An interrupted `resume` then stays paused.
- After a long pause, starting the persistent timer may trigger a second run at once, because its stamp file is old. That run finds nothing and is harmless.
- `pause` leaves a running scan to finish.
- `disable` removes the unit files, the marker and the timer stamp (`systemctl --user clean --what=state`) [CITED: systemd.timer(5)]. Keep the history.

### Pattern 3: Recorded inputs, fixed unit text

**What:** Unit files hold only the absolute binary path and fixed arguments. Everything from the user goes in the private configuration file.

**Why:** `ExecStart=` expands `%` specifiers and splits on spaces, so a path from the user would need escaping.

Record these variables [VERIFIED: src/scan/mod.rs:55-65]:

```rust
const HOST_VARS: [&str; 9] = [
    "PATH",
    "XDG_RUNTIME_DIR",
    "XDG_DATA_HOME",
    "HOMEBREW_PREFIX",
    "RUSTUP_HOME",
    "MISE_DATA_DIR",
    "FLATPAK_SYSTEM_DIR",
    "FLATPAK_USER_DIR",
    "FLATPAK_CONFIG_DIR",
];
```

- A user unit starts in the home directory and gets the manager's environment [CITED: systemd.exec(5)]. On this host `PATH` has 40 entries in the shell and 22 in the manager [VERIFIED: this session].
- Scans with the manager's environment gave the same digest and equal evidence here [VERIFIED: this session]. Another host may differ, so D-04 still applies.
- From the home directory without `--root`, projects came back `partial` with `root-too-broad`. With an explicit `--root` the digest matched. With `--exclude projects` the scope was `excluded` [VERIFIED: this session]. Use the exclusion when no root is recorded.
- The state directory has the same problem. `Store::resolve` uses the process's state directory [VERIFIED: src/scan/history/store.rs:217-221], and `%S` is the `XDG_STATE_HOME` of the manager [CITED: systemd.unit(5)]. If a shell sets a different value, the units would use another store. `enable` should compare the two and refuse with a fixed code.
- `XDG_RUNTIME_DIR` is recreated per session without lingering. Record it, but use the unit's own value when the two differ, or user-services cannot reach the manager.
- Recreate the `ScanEnv` from the file instead of changing the process environment.
- The binary path must stay valid after an upgrade. `status` should report a missing binary as a fault.

### Pattern 4: A reference per scope (D-08)

**What:** `compare::between` takes two captures, but each scope needs its own earlier one.

1. For the new observation, look at each scope in the catalog. The newest earlier capture with the same target ID, representation version, normalization version and population is the reference. `Capture.complete_scopes` already holds the evidence, so no body is read for this.
2. Group the scopes by reference and read each body once.
3. Call `between(reference, current)` per group and keep only the coverage and changes of the scopes in that group.
4. A scope with no reference is the start of its record, or a gap. Never list its items as added.

The absence rules already work. A removal needs a complete later side and is otherwise `Uncertain` with "incomplete-after". An addition needs a complete earlier side [VERIFIED: src/scan/history/compare.rs:185-201]. A partial current scope therefore cannot produce a removal.

**Avoid repeated reports.** A scope that stays partial keeps its old reference, so the same uncertain rows would appear on every run. Report a row only if it is not already in the comparison of that reference with the previous monitored observation.

**What "latest" means in D-11.** Use the last *monitored* observation, whose ID is in the monitor state, not the newest capture. A save by hand with other roots or `--include` would otherwise differ every time and force an extra monitoring save.

### Pattern 5: Run protocol and recovery

A killed or powered-off run cannot record its own gap, so the next run has to find it.

1. Take the history writer lock. `Writer::open` does this before the scan, which also fixes the order of observations [VERIFIED: src/scan/history/mod.rs:378-385].
2. If a `started` marker is still there, add an interval with the cause `interrupted`. This cause is allowed by D-09 because Eidetic recorded the start.
3. Write `started` with the trigger kind, then scan.
4. Compare with the last monitored observation. Publish only if they differ.
5. Replace the state file in one rename: observation ID, sequence, last-checked time, standing gaps, and no `started` marker.

**Interrupted between steps 4 and 5:** the capture exists, but the state still names the older one. On the next run, look at captures newer than the recorded sequence. If the newest equals the current observation, adopt its ID instead of saving again, and report the changes then, because they were never recorded as reported. Test this boundary.

**Busy, skipped and timed-out runs (D-06):** if the lock is busy, no marker is written and the gap goes in the state file. That write must not need the history lock, so give the monitor state its own lock. `history.busy` is a normal result here and not a failure.

**Equality for D-11.** Compare `StoredSnapshot` parts: projection without `captured_at`, `reasons` and `evidence`, plus the capture's target. The type already derives `Eq` [VERIFIED: src/scan/history/codec.rs:99-107]. Five back-to-back scans, one after 5.5 minutes, one with the manager's environment and one in a sandbox all gave equal coverage, evidence and items [VERIFIED: this session], so an unchanged host does skip the save.

### Pattern 6: Gap transitions (D-13)

Keep one record per scope in the state file: status, sorted reasons and the observation where the gap began. Compare it with the new coverage.

| Before | Now | Report |
|--------|-----|--------|
| no gap | gap | appeared |
| gap | same status and reasons | nothing, listed in `status` |
| gap | other status or reasons | changed |
| gap | complete | cleared, and then the net difference from the reference |

Store the reason words as text in this file. An upgrade that renames a reason (D-14, D-15) then shows as "changed", as D-13 requires, and an unknown word cannot make the state unreadable.

### Pattern 7: Prune without breaking the catalog (D-10)

The catalog rename is the only publication point. Order matters because **a cataloged capture without a body makes the whole store unusable**: `Catalog::validate` checks every body and returns `INVALID` [VERIFIED: src/scan/history/store.rs:124-160]. In a disposable store, removing one cataloged body made `list` and `save` both exit 2 with `history.invalid`. Extra bodies and `.stage-*` files did no harm, and nothing removes them today [VERIFIED: this session].

1. Take the lock with `Writer::open_existing`. `Writer::open_at` returns `LIMIT` at 10,000 captures, so prune could not run when it is needed most [VERIFIED: src/scan/history/store.rs:490-545].
2. Recompute the plan from the locked catalog and compare its token with the confirmed one. A mismatch exits with a fixed stale code.
3. Stage a catalog without the removed captures and with `last_complete = latest_complete()`, then rename it.
4. Sync the directory. **Delete bodies only if the sync succeeds.** Otherwise a crash could bring back the old catalog without its bodies.
5. Delete the bodies, then sync `bodies`.
6. While still holding the lock, remove leftover bodies and `.stage-*` files that the catalog does not name.

| Interrupted | Result |
|-------------|--------|
| before the rename | nothing changed, perhaps a `.stage-*` file |
| after the rename, before or during deletion | valid catalog, leftover bodies that the next prune removes |
| sync failed | the outcome is uncertain: report it and delete nothing |

**Keep:** the newest capture (the next sequence is the last one plus 1), every named baseline, every `last_complete` reference, and the IDs in the monitor state. Removing a capture that is not a last-complete reference cannot change `latest_complete()`, because each lineage keeps its newest capture.

**Readers take no lock.** One that loaded the old catalog can find a body gone and return `history.invalid`. Retry once with a fresh catalog, and return an unknown-ID code if the capture is no longer listed.

**Alternative for D-10:** only warn at 80% and refuse at the limit, with no prune command. This is less work and nothing is irreversible. But a full store then blocks every save, including `eidetic scan --save`, until the user moves the store away by hand. Skipping unchanged saves makes that much less likely.

### Pattern 8: Coverage reasons (#47, D-14, D-15)

`CoverageReason` has 22 variants, and `hint` covers only `RootTooBroad` [VERIFIED: src/scan/coverage.rs:17-76].

- **Denied directories:** `version_names` turns every error that is not a budget error into `ItemsUnreadable` [VERIFIED: src/scan/tools.rs:235-252]. `FileIssue::directory_reason` in `host.rs` already maps a denial to `AccessDenied`, so use it there. Check the sites in `packages.rs`, `presence.rs`, `services.rs` and `projects.rs` that also report `ItemsUnreadable`.
- **Links:** `directory_names` inserts `ItemsUnreadable` for any link that is not an alias [VERIFIED: src/scan/tools.rs:258-296]. Inside `is_alias`, a successful `canonicalize` that is not a listed sibling is a link elsewhere. `NotFound` that names no sibling is a link to nothing. Any other error stays `items-unreadable`.
- **Position of new variants:** `validate_coverage` in `codec.rs` requires saved reasons in declaration order, so adding variants is safe but reordering existing ones makes old captures invalid.
- **Hints:** they appear only in text today. Issue #47 asks for them in JSON too, so the scan report needs a hint field. `src/scan/history/report.rs` prints reasons without hints.
- These files are also compiled by path into integration tests, so keep them free of new crate-level imports.

**What an older binary does (D-15).** A reason word in the body of one disposable capture was replaced by an unknown one:

| Command in the installed binary | Result |
|------|--------|
| `history list` | exit 0 |
| `history compare`, `diff` or `history baseline` on that capture | exit 2, `history.invalid` |
| `history compare` on other captures | exit 0 |
| new `scan --save` | exit 0 |
| store bytes after the failures | unchanged |

[VERIFIED: this session, with a passing comparison before the edit as control]. This meets the condition in D-15. The code is `history.invalid` and not `history.incompatible`, because `decode_document` reports incompatible only when the header version differs [VERIFIED: src/scan/history/mod.rs:27-37]. Document that wording, since it reads like damage.

**Alternative for D-15:** keep `items-unreadable` for both links and add one general hint. Nothing stored changes and older binaries read everything, but the user cannot tell the two cases apart.

### Pattern 9: Version sets and report order (#46, #45)

- **#46:** `retained_value_gap` returns "ambiguous-observation" for any list without exactly one version [VERIFIED: src/profiles/evidence.rs:786-800]. Change it to withhold only when screening rejects a member, with the reason "value-withheld". Saved version lists are strictly ascending, so comparing them directly is a set comparison.
- Leave `scalar` alone. It accepts exactly one version, which is what keeps copying refused (D-17).
- `compare.rs` already compares full sets. Add a property that `diff` and `history compare` agree.
- **#45:** for two identical captures, `diff` printed 3.3 MB of text here [VERIFIED: this session]. Every equal row and one intent line per observation per side are printed. Print the changed groups first, equal rows as a count and a shared intent gap once. JSON stays as it is.

### What to watch

Choose from what the collectors read. Paths were checked for existence and recent changes on this host, not by running a path unit.

| Candidate | Why | Caveat |
|-----------|-----|--------|
| Homebrew `opt` | Changes on install, upgrade and removal | `Cellar` itself did not change on a recent upgrade, so watching only `Cellar` misses upgrades [VERIFIED: modification times, this session] |
| `.changed` in the system and user Flatpak installations | One file that Flatpak touches | It is a dotfile, and systemd.path(5) says hidden files are generally ignored. Verify by hand [ASSUMED] |
| `~/.config/systemd/user` | New and removed user units | Not recursive, so `*.wants` changes wait for the timer |
| mise `installs`, rustup `toolchains` | New tools | A new version of a known tool may wait for the timer |
| `/ostree/deploy` | New deployments | [ASSUMED] useful |

Do not watch `~/.config`, the home directory, or the history and monitor state directories (D-19).

### Anti-Patterns to Avoid

- **Using the start limit for spacing:** it stops the path unit.
- **Scanning only what the event names:** D-03 forbids it, and events are lost and merged.
- **Comparing with the newest capture:** one partial scan would hide a real removal or repeat old changes.
- **Deleting bodies before the catalog is replaced and synced:** it can lose the whole store.
- **Changing `Lineage` equality to fix device numbers:** existing catalogs would fail `last_complete != self.latest_complete()` and become `history.invalid`.
- **`PrivatePIDs=` on the service:** in a PID namespace, user-services returned `provider-unreachable` [VERIFIED: this session].

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Scheduling and catch-up | A loop or sleeping daemon | `OnCalendar=` with `Persistent=yes` | Suspend and power-off are handled |
| File events | An inotify reader | Path unit | No overflow handling or resident memory |
| Event merging | Timestamps and counters | Settle timer | A running timer absorbs later events |
| CPU, memory and time limits | Self-measurement | Service resource options | A stuck process cannot stop itself |
| Atomic state files | A new writer | The store's staged write, rename and sync | It already has fault tests |
| Preview and confirm | A new token scheme | `src/profiles/save.rs` | Stale previews are already refused |
| Absence rules | New removal logic | `compare::between` | It already demands complete coverage |
| Fault injection | Killing processes in tests | `PublicationBoundary` and `probe` in `store.rs` | It covers each interruption point deterministically |

**Key insight:** the risk in this phase is not scheduling. It is claiming a change or a removal that the evidence does not support, and the existing comparison code already guards that.

## Common Pitfalls

### Pitfall 1: Device numbers make a reboot look like another population

**What goes wrong:** after a reboot every scope may report `different-population`, so a removal made before the reboot is never reported and the next last-complete reference starts over.

**Why it happens:** `DirectoryIdentity` holds `device`, `inode` and `birth` [VERIFIED: src/scan/history/scope.rs:12-16], and `scope_comparisons` requires equal evidence: `(_, _, Some(a), Some(b)) if a != b => Some(Gap::DifferentPopulation)` [VERIFIED: src/scan/history/compare.rs:262]. btrfs gives each subvolume an anonymous device number.

**Evidence:**
- Git indexes of 30 repositories on this host record files whose inode is unchanged but whose device was 49, 53, 55, 56, 58 or 59. It is 54 today [VERIFIED: this session].
- Two synthetic captures with one real removal reported `removed`. After changing only the device number in the first, the result was `different-population` and no changes [VERIFIED: this session].
- That the numbers changed *because of* reboots is inferred. No comparison across a real reboot was made [ASSUMED].

**How to avoid:** see Open Question 1. The recommended fix is a population match, used only when comparing and choosing references, that ignores `device` when path role, inode and a known birth time are equal. Evidence, catalog and lineage stay as they are. Home directories here have a birth time [VERIFIED: stat, this session]. `/` is a composefs overlay without one, and `/run/user` is a tmpfs, so rpm-ostree and user-services would probably still become gaps after an image update or a new session. That part is #32, which is out of scope.

**Side effect:** each boot adds lineages, so last-complete references and the captures they protect from pruning grow with the number of boots.

**Warning signs:** `different-population` on every scope after a restart.

### Pitfall 2: Eidetic reports its own units

**What goes wrong:** `enable`, `pause`, `resume` or an upgrade shows up as a change in user-services.
**How to avoid:** install and enable before the first observation (D-19) and do not change enablement on pause (Pattern 2). `enable` may also create `~/.config/systemd/user`, which changes the population compared with earlier captures. The first monitored observation then starts a new record for that scope.
**Warning signs:** a resume after a pause with no changes reports something.

### Pitfall 3: Sandbox options that break a scan

**What goes wrong:** file system options in a user unit turn on `PrivateUsers=`, which needs unprivileged user namespaces [CITED: systemd.exec(5)]. Where a host disables those, the service cannot start with these options. `PrivatePIDs=` starts but loses user-services.
**How to avoid:** use the service text below. Equivalents built with `unshare`, `setpriv` and `bwrap` (user namespace, no new privileges, read-only root with private `/tmp`, no network) gave the same digest, and a save with only the state directory writable worked [VERIFIED: this session]. They were not run through systemd.
Flatpak collection needs a writable temporary directory. With an unwritable `TMPDIR` it returned `collector-error` [VERIFIED: this session]. Keep `PrivateTmp=yes` and do not carry `TMPDIR`.
`ReadWritePaths=` needs an existing directory, so `enable` creates the state directory first.

### Pitfall 4: Equal digest taken as unchanged

**What goes wrong:** a collector becomes partial, the items stay equal and the gap is never saved or reported.
**How to avoid:** compare coverage, reasons, evidence and target too (D-11).
**Warning signs:** a denied collector produces no "appeared" report.

### Pitfall 5: Clock changes

**What goes wrong:** an interval has an end before its start.
**How to avoid:** order by sequence and mark the interval uncertain if the time went backwards (D-09). systemd ignores a persistent stamp from the future with a warning [CITED: v262 src/core/timer.c].

### Pitfall 6: Names in the journal

**What goes wrong:** a unit's standard output goes to the journal, and the normal report contains item names.
**How to avoid:** `--scheduled` selects a separate output with counts, states and IDs. Assert in a test that a distinctive synthetic name is absent from it.

### Pitfall 7: Documentation and workflow tests

Tests compare code with the specification and the workflow, so these change together:

- `src/scan/tests/docs.rs` checks the reason table in Section 2.4, and `history_docs_cases.rs` checks bounds and commands in Section 2.5.
- `src/profiles/tests.rs` and `verification_cases.rs` read `property-tests.yml`.
- `tests/e2e_lifecycle.rs` near lines 3056-3105 and `tests/phase10_properties.rs` near line 783 assert today's withholding of several versions. #46 changes them on purpose.

## Code Examples

### Units

Syntax checked with `systemd-analyze --user verify`, never installed. Values are D-05's provisional limits. `MemoryHigh` and `MemoryMax` leave room above the measured peak. The directives are described in systemd.service(5), systemd.exec(5), systemd.resource-control(5), systemd.timer(5) and systemd.path(5).

```ini
# eidetic-monitor.service
[Unit]
Description=Eidetic observation
ConditionPathExists=!%S/eidetic/monitor/paused
StartLimitIntervalSec=0

[Service]
Type=oneshot
ExecStart=/absolute/path/to/eidetic monitor run --scheduled
TimeoutStartSec=60
Nice=19
CPUSchedulingPolicy=idle
IOSchedulingClass=idle
MemoryHigh=128M
MemoryMax=256M
TasksMax=128
NoNewPrivileges=yes
PrivateUsers=yes
ProtectSystem=strict
ProtectHome=read-only
ReadWritePaths=%S/eidetic
PrivateTmp=yes
PrivateNetwork=yes
UMask=0077
```

```ini
# eidetic-monitor.timer
[Unit]
Description=Eidetic hourly observation
ConditionPathExists=!%S/eidetic/monitor/paused

[Timer]
OnCalendar=hourly
Persistent=yes
RandomizedDelaySec=5min

[Install]
WantedBy=timers.target
```

```ini
# eidetic-monitor-settle.timer
[Unit]
Description=Eidetic observation after a change
ConditionPathExists=!%S/eidetic/monitor/paused

[Timer]
OnActiveSec=5min
AccuracySec=30s
RemainAfterElapse=no
Unit=eidetic-monitor.service
```

```ini
# eidetic-monitor.path
[Unit]
Description=Eidetic change watch
ConditionPathExists=!%S/eidetic/monitor/paused

[Path]
PathChanged=%h/.config/systemd/user
PathChanged=/var/lib/flatpak/.changed
Unit=eidetic-monitor-settle.timer

[Install]
WantedBy=paths.target
```

Generate the `PathChanged=` lines from a fixed list of candidates. `IOSchedulingClass=idle` probably has no effect on this host, because its NVMe disk uses no I/O scheduler [ASSUMED].

### Reference per scope

```rust
// Sketch based on src/scan/history/store.rs and compare.rs. same_population is new.
fn reference<'a>(
    earlier: &'a [Capture],
    current: &Capture,
    scope: &ProvenScope,
) -> Option<&'a Capture> {
    earlier.iter().rev().find(|capture| {
        capture.target.stable_id() == current.target.stable_id()
            && capture.representation_version == current.representation_version
            && capture.normalization_version == current.normalization_version
            && capture
                .complete_scopes
                .iter()
                .any(|old| old.at == scope.at && same_population(&old.evidence, &scope.evidence))
    })
}
```

`ProvenScope` is the element type of `Capture.complete_scopes` [VERIFIED: src/scan/history/mod.rs:89-100]. A scope that is partial now is not in `complete_scopes`, so take its evidence from the scan's proofs.

### Prune order

```rust
// Sketch. Names from src/scan/history/store.rs, except the two remove_* helpers.
let mut writer = Writer::open_existing()?;
let plan = plan_prune(&writer.catalog, &protected)?;
if plan.token() != confirmed { return Err("history.stale-preview".into()); } // code is new
writer.catalog.captures.retain(|capture| !plan.removes(&capture.id));
writer.catalog.last_complete = writer.catalog.latest_complete();
let staged = stage(temporary(&writer.store.root)?, &writer.catalog, MAX_CATALOG)?;
writer.store.replace(staged, None)?; // renames and syncs; on error delete nothing
remove_bodies(&writer.store, &plan)?;
remove_leftovers(&writer.store, &writer.catalog)?;
```

`replace` with no ID returns a plain `history.unavailable` when the sync fails. Prune needs its own "uncertain" code, because the rename may have happened.

## Plan Split

Yes, do the issues before monitoring, mostly in sequence because they share files.

| Order | Work | Main files | Shared with |
|-------|------|------------|-------------|
| 0 | `checkpoint:decision` for D-02, D-10, D-15 and Open Question 1 | — | — |
| 1 | #46 version sets | `src/profiles/evidence.rs`, `src/profiles/diff/report.rs`, `tests/e2e_lifecycle.rs`, `tests/phase10_properties.rs`, specification 2.6 | 2 |
| 2 | #45 report order | `src/profiles/diff/report.rs`, the same tests and section | 1 |
| 3 | #47 reasons and hints | `src/scan/coverage.rs`, `tools.rs`, `host.rs`, `report.rs`, `history/report.rs`, `src/scan/tests/docs.rs`, specification 2.4 | 1 and 2 only through the specification and `e2e_lifecycle.rs` |
| 4 | #33 unchanged check, limits and prune | `src/scan/history/store.rs`, `history/mod.rs`, `src/cli/mod.rs`, `src/main.rs`, specification 2.5 | 5, 6 |
| 5 | Per-scope reconciliation and, if approved, the population match | `src/scan/history/compare.rs`, `scope.rs`, new module | 4 |
| 6 | Monitor state and `run` | new module, `src/scan/mod.rs`, `src/cli/mod.rs` | 4, 7 |
| 7 | Units, `enable`, `pause`, `resume`, `status`, `disable` with a fake `systemctl` | new module, `src/cli/mod.rs` | 6 |
| 8 | Acceptance, CI job, documentation, `DECISIONS.md`, manual host check | tests, `property-tests.yml`, docs | all |

- #46 comes before #45, because it changes which rows count as changed.
- #47 could run beside #46 if the edits to `docs/SPECIFICATION.md` and `tests/e2e_lifecycle.rs` are left to one plan. Sequential waves are simpler, and Phase 10 used them for the same reason.
- Gap reporting, the last part of #47, needs the monitor state and belongs to step 6.
- Steps 1 to 5 are useful without monitoring. If D-02 is refused, they can still ship.
- D-10 blocks only the prune part of step 4. The unchanged check and warnings do not depend on it.

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| `cron` or a polling daemon | systemd timer with `Persistent=` | `Persistent=` since systemd 212 [CITED: systemd.timer(5)] | Catch-up needs no code |
| A timer that stays loaded after elapsing | `RemainAfterElapse=no` | since 229 [CITED: systemd.timer(5)] | The settle timer can be started again |
| One reference for a whole comparison | A reference per scope | this phase | A recovered collector reports real removals |

**Deprecated/outdated:** nothing relevant was found.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | The device numbers changed because of reboots | Pitfall 1 | If they change more rarely, the fix matters less. See Open Question 1 |
| A2 | The path unit, settle timer and service chain behaves as the manual and source describe | Pattern 1 | The event design would need the alternative. The manual check covers it |
| A3 | A path unit can watch Flatpak's `.changed` dotfile | What to watch | Flatpak changes wait for the hourly run |
| A4 | `/ostree/deploy` changes on a new deployment | What to watch | Image changes wait for the hourly run |
| A5 | rpm-ostree, user-services, and perhaps python and node, lose comparability after an image update or new session even with the device fix | Pitfall 1 | Affects how the limits are documented |
| A6 | Equal inode and birth time are enough to treat a directory as the same one when only the device differs. A btrfs snapshot probably keeps both, so a restored snapshot would match | Open Question 1 | A rollback would be reported as net changes, which seems right for the same path |
| A7 | I/O priority has no effect on this host | Code Examples | None: the setting is harmless |
| A8 | Release builds cost no more than the measured debug build | Measured Cost | The worst case could exceed 0.5% |

## Open Questions (RESOLVED)

The operator chose the recommended option for all four on 2027-01-02. See D-22, D-02, D-10 and D-15 in 11-CONTEXT.md.

1. **Should comparison tolerate a changed device number?**
   - What we know: changing only the device number suppresses a real removal. The numbers do change on this host. CONTEXT.md defers #32, which covers only user services.
   - What's unclear: whether the operator wants this in Phase 11, and how a real reboot behaves.
   - Recommendation: include a comparison-time match that ignores `device` when role, inode and a known birth time are equal, with property tests that a different inode or birth time never matches. The alternative is to ship as is: each reboot is reported as an unproven gap and removals across it stay unreported. That is honest, but it weakens MON-02 for power-off gaps. To confirm the cause first, take one capture before and one after a normal reboot.

2. **Is `eidetic monitor` with these six commands approved (D-02)?**
   - What we know: D-02 records it as [auto] and asks for operator approval.
   - What's unclear: the operator's answer.
   - Recommendation: approve it. The smaller alternative is only `monitor run` and documented example units that the user installs. It has less to maintain, but MON-01's pause and status would then depend on the user's own units.

3. **Is `eidetic history prune` approved (D-10)?**
   - What we know: D-10 records it as [auto] and asks for approval. Pruning can be made safe at each interruption point, but it cannot be undone.
   - What's unclear: the operator's answer.
   - Recommendation: approve it. The alternative is warnings and a refusal at the limit (Pattern 7).

4. **Are the two new reason words approved (D-15)?**
   - What we know: an older binary refuses only the affected capture, with `history.invalid`, and leaves the store unchanged.
   - What's unclear: the operator's answer, and the exact words.
   - Recommendation: approve two words, for example `link-elsewhere` and `link-target-missing`. The alternative is one shared reason with a general hint.

CONTEXT.md asks for D-02, D-10 and D-15 to be planned as `checkpoint:decision`. Question 1 should be one too.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| systemd user manager | Units, manual check | ✓ | 262.2-1.fc45 | `monitor run` by hand |
| Kernel with inotify | Path units | ✓ | 7.3.9 | Hourly timer |
| User namespaces | Service sandbox | ✓ | limit 126,906 | Drop the file system options |
| cgroup delegation of cpu, io, memory, pids | Resource limits | ✓ | — | `Nice=` and the timeout |
| rustc | Build | ✓ | 1.101.0 | — |
| cargo-nextest | Full suite | ✓ | 0.9.155 | `cargo test -- --test-threads=1` |
| systemd on CI runners | Unit tests | not checked | — | Fake `systemctl` (D-20) |

**Missing dependencies with no fallback:** none
**Missing dependencies with fallback:** none

inotify allows 285,511 watches and 1,024 instances per user here, far above what the path unit needs.

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Rust test harness, `proptest`, cargo-nextest 0.9.155 |
| Config file | `.github/workflows/full-suite.yml`, `.github/workflows/property-tests.yml` |
| Quick run command | `cargo nextest run --locked -E 'test(/monitor|prune|reconcile/)'` |
| Full suite command | `cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo nextest run --locked` |

Cargo goes through the host's build queue and may wait, so start it in the background. `tdd_mode` is on.

### Phase Requirements → Test Map

Test names are proposals.

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| MON-01 | enable, pause, resume, status and disable against a fake `systemctl`, and only own files removed | e2e | `cargo test --locked --test e2e_lifecycle -- --test-threads=1 test_monitor_cli_` | ❌ Wave 0 |
| MON-01 | A scheduled run while paused does nothing | e2e | same | ❌ Wave 0 |
| MON-01 | Pause and resume without other changes reports nothing (Pitfall 2) | e2e | same | ❌ Wave 0 |
| MON-01 | Unit text is fixed and holds no user input | unit | `cargo test --locked --bin eidetic monitor_units` | ❌ Wave 0 |
| MON-01 | Budget and real units | manual | Fedora host check (D-20), because CI has neither the host's inventory nor its session | — |
| MON-02, A2 | Changes while paused give one net set, and the next run reports nothing | e2e | `... test_monitor_reconcile_` | ❌ Wave 0 |
| MON-02, A3 | A denied, then restored collector: one gap, one clear, one removal | e2e | same | ❌ Wave 0 |
| MON-02, A4 | Interrupted at each step of Pattern 5 | unit with probes | `cargo test --locked --bin eidetic monitor_interrupt` | ❌ Wave 0 |
| MON-02 | Reconciliation equals a fresh scan; no removal without complete coverage; skip if unchanged; gap transitions | property | `cargo test --locked --test phase11_properties -- --test-threads=1` | ❌ Wave 0 |
| MON-02 | Install and removal inside a pause gives no change and a stated interval | e2e | `... test_monitor_reconcile_` | ❌ Wave 0 |
| #33 | Protected captures survive, and the catalog is valid after an interruption at each boundary | property and unit | `... property_prune_` | ❌ Wave 0 |
| #45 | Changes first, counts equal in text and JSON | e2e | `... test_diff_cli_` | ✅ extend |
| #46 | Six cases from the issue; `diff` and `history compare` agree | e2e and property | `... property_diff_` | ✅ extend |
| #47 | Reason per cause, hints in text and JSON, no names | unit and docs test | `cargo test --locked --bin eidetic scan::` | ✅ extend |

Each guard needs a failing control. Examples: make one scope partial in the "no removal" test and show that a naive comparison with the newest capture fails, and delete a body before the rename in the prune test and show `history.invalid`.

### Sampling Rate

- **Per task commit:** the quick command and the changed test target
- **Per wave merge:** the full suite
- **Phase gate:** full suite green, then the manual host check, before `/gsd-verify-work`

### Wave 0 Gaps

- [ ] `tests/phase11_properties.rs`. The wildcard `*_properties` target in `property-tests.yml` picks it up.
- [ ] A Phase 11 selection job after the `phase10-tests` pattern, with its guard test
- [ ] A fake `systemctl` that records calls and keeps enabled and active state
- [ ] A synthetic home with one collector that can be denied and restored
- [ ] Prune boundaries in `PublicationBoundary`

## Security Domain

### Applicable ASVS Categories

`security_enforcement` is on at level 1.

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | — |
| V3 Session Management | no | — |
| V4 Access Control | yes | Modes `0600` and `0700`, owner and link checks as in `store.rs` |
| V5 Input Validation | yes | `serde` with `deny_unknown_fields`, size limits and version checks on both state files |
| V6 Cryptography | limited | `sha2` for the preview token only. It detects stale previews and is not a secret |

### Known Threat Patterns for a user-level monitor

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Input injected into a unit file through a path or `%` | Elevation of privilege | Fixed unit text, inputs only in the private file |
| `disable` or `enable` touches a file the user wrote | Tampering | Compare the full contents with the known text. Refuse if they differ or if the path is a link |
| State file replaced or linked elsewhere | Tampering | Owner, mode and link checks, atomic replace |
| Item names in the journal | Information disclosure | Separate scheduled output (Pitfall 6) |
| Recorded `PATH` finds another tool | Tampering | Keep the existing provider checks. Show the recorded inputs at `enable` |
| Changes that trigger runs without end | Denial of service | Settle timer, `TimeoutStartSec=`, memory and task limits |
| Prune of something else than previewed | Tampering | Token recomputed under the lock |
| Network access | Information disclosure | `PrivateNetwork=yes` |

## Sources

### Primary (HIGH confidence)

- This repository at `5962d3a`, files and lines cited inline
- Measurements and disposable-store tests on the Fedora host, 2027-01-02
- GitHub issues #32, #33, #38, #40, #45, #46 and #47 of this repository

### Secondary (MEDIUM confidence)

- Man pages installed with systemd 262.2: systemd.path(5), systemd.timer(5), systemd.service(5), systemd.exec(5), systemd.unit(5), systemd.resource-control(5), systemctl(1), loginctl(1), and inotify(7)
- systemd v262 source, `src/core/path.c` and `src/core/timer.c` (github.com/systemd/systemd)

### Tertiary (LOW confidence)

- None used. Unverified points are in the Assumptions Log.

The `research-plan` and `research-store` tools were not used, because local manuals, source and measurements answered the questions. No knowledge graph exists for this repository.

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH - nothing new is added
- Architecture: MEDIUM - the store and comparison parts were read and tested, but the unit chain was not run
- Pitfalls: HIGH for the store, sandbox and self-observation, MEDIUM for the reboot cause

**Research date:** 2027-01-02
**Valid until:** 2027-02-01, or until systemd or `src/scan/history` changes
