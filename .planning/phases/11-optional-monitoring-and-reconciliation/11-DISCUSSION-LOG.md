# Phase 11: Optional monitoring and reconciliation - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2027-01-02
**Phase:** 11-Optional monitoring and reconciliation
**Mode:** `--auto`. The operator did not review these choices individually.
**Areas discussed:** How monitoring runs, Resource budget, Pause, resume and gaps, History growth and retention, Coverage reasons and gap reporting, Diff reports, Privacy and self-observation, Acceptance evidence

---

## How monitoring runs (D-01 to D-04)

What starts an observation, and what does an event do?

| Option | Description | Selected |
|--------|-------------|----------|
| systemd user timer and path units, full scan per trigger | No resident process, and a lost event cannot hide a change | [auto] ✓ |
| Resident daemon with its own file watcher | Faster detection, but needs supervision, memory and overflow handling |  |
| Timer only | Simplest, but does not meet "events trigger reobservation" |  |

**Notes:** The command name and unit installation need operator approval.

---

## Resource budget (D-05, D-06)

Which limits apply until they are measured?

| Option | Description | Selected |
|--------|-------------|----------|
| Hourly, 5 minutes between events, 60 s, 0.5% of one CPU | Provisional, confirmed on the Fedora host | [auto] ✓ |
| Every 15 minutes | Faster detection, more work and more captures |  |

**Notes:** Basis: 0.5 to 0.8 s wall time per scan, measured in issue #33. CPU time and memory are not measured yet.

---

## Pause, resume and gaps (D-07 to D-09)

What does resume compare against, and how is a gap described?

| Option | Description | Selected |
|--------|-------------|----------|
| Last complete observation per scope, bounded interval, no event times | Follows R2 and the Phase 9 absence rules | [auto] ✓ |
| Newest capture only | A failed collector would hide a later removal |  |

---

## History growth and retention (D-10 to D-12, #33)

How is growth limited?

| Option | Description | Selected |
|--------|-------------|----------|
| Skip unchanged monitoring saves, prune only on request with preview | No data is deleted without confirmation | [auto] ✓ |
| Automatic age or count limit | Needs no attention, but deletes history unattended |  |
| Deduplicate bodies in the store | Also covers explicit saves, but changes the store format |  |

**Notes:** Pruning deletes data and needs operator approval.

---

## Coverage reasons and gap reporting (D-13 to D-15, #47)

How is a gap explained and reported?

| Option | Description | Selected |
|--------|-------------|----------|
| Distinct reason words with hints, reported on change only | Tells the user what to check | [auto] ✓ |
| One reason with a general hint | No stored change, but the user must still search for the cause |  |

**Notes:** New stored words need operator approval.

---

## Diff reports (D-16, D-17, #45, #46)

What does the default report show, and how do version sets compare?

| Option | Description | Selected |
|--------|-------------|----------|
| Differences first, equal rows as a count, full sets compared | Option 1 of #45 with no new flag | [auto] ✓ |
| Keep all rows and add a summary flag | The default stays over 10,000 lines on a real machine |  |

---

## Privacy and self-observation (D-18, D-19)

What may an unattended run write outside the history?

| Option | Description | Selected |
|--------|-------------|----------|
| Counts, states and capture IDs | The journal holds no inventory names | [auto] ✓ |
| The full change report | Readable in the journal, but copies names outside the private store |  |

---

## Acceptance evidence (D-20, D-21)

How is A2 handled when the scan cannot see preferences or extensions?

| Option | Description | Selected |
|--------|-------------|----------|
| Test the supported equivalents and report the rest as uncovered | Honest within the phase boundary | [auto] ✓ |
| Add content fingerprints and an extension collector | New capability, and conflicts with the Phase 8 privacy rule |  |

**Notes:** Needs an operator answer before Phase 13.

---

## Claude's Discretion

Module layout, unit names, watched directories, state file format, flag spelling and test helpers.

## Deferred Ideas

Edited preferences and editor extensions, user services across reboots (#32), automatic retention, notifications, system units, macOS monitoring and provider-specific link layouts.
