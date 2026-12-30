# Phase 9: Snapshots and history - Discussion Log

> Audit trail only. Planning decisions are in `09-CONTEXT.md`.

**Date:** 2026-12-30
**Mode:** `--auto`
**Areas discussed:** Save and storage, Identity and profile pins, Named baselines, Atomic publication, Last complete by scope, Unstable observations, Historical listing and comparison, Acceptance evidence

## Save and storage

When should an observation enter history?

| Option | Selected |
| --- | --- |
| Explicit local save | [auto] |
| Automatically save every scan | |

This preserves the no-setup scan and keeps collected data outside sync publication.

## Identity and profile pins

What makes a historic observation reproducible?

| Option | Selected |
| --- | --- |
| Immutable capture ID with a profile pin | [auto] |
| Reuse the content digest as the snapshot ID | |

Equal item digests can carry different evidence, and later profile edits must leave the historical comparison reproducible.

## Named baselines

What can create or move a baseline?

| Option | Selected |
| --- | --- |
| Explicitly name a saved snapshot | [auto] |
| Automatically advance the baseline after a scan | |

Stable names preserve the operator’s selected point of comparison.

## Atomic publication

What should readers see after an interrupted save?

| Option | Selected |
| --- | --- |
| Publish a consistent committed view | [auto] |
| Publish snapshot, name and scope state independently | |

A half-published update could overwrite the last good reference or make history unreadable.

## Last complete by scope

What should a partial capture do to the previous observation?

| Option | Selected |
| --- | --- |
| Advance only complete comparable scopes | [auto] |
| Replace all scopes with the most recent scan | |

A recovered collector can compare against its earlier complete result without treating an interruption as a removal.

## Unstable observations

What gets retried when an input changes during collection?

| Option | Selected |
| --- | --- |
| Retry just the affected observation within its budget | [auto] |
| Restart the whole scan | |

Other collectors can finish and the failure stays visible without unbounded scan time.

## Historical listing and comparison

What determines what a historical diff can claim?

| Option | Selected |
| --- | --- |
| Compare retained evidence and captured provenance | [auto] |
| Re-read the host and current profile before comparing | |

A4 and A5 require durable evidence and a stable comparison after later scans and edits.

## Acceptance evidence

How should interruption and history invariants be verified?

| Option | Selected |
| --- | --- |
| Use disposable stores and deterministic fault controls | [auto] |
| Interrupt a real operator scan and inspect the result | |

Repeatable fixtures exercise recovery without retaining operator inventory or relying on timing luck.

## Deferred Ideas

- Handle [issue #20](https://github.com/denniyahh/eidetic/issues/20) on a separate sync fix. The issue records source tracing and a permission check, with a full push reproduction still pending. Snapshot history does not use the override publication path, so the issue need not precede Phase 9. Do not exercise the reported case through a real push.
- Continue reading legacy project names under the existing compatibility contract. Any sunset requires an explicit operator decision and its own compatibility scope.
- Phase 10 owns desired-state comparisons and profile editing. Phase 11 owns monitoring and gap reconciliation. Pruning and retention of real file contents require separate policy decisions.
