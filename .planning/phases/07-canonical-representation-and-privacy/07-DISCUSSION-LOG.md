# Phase 7: Canonical representation and privacy - Discussion Log

Audit trail for the `--auto` discussion on 2026-12-23. The context file is the planning input.

## Comparable content

Which changes affect the reproducible digest?

| Option | Approach | Selection |
|---|---|---|
| Canonical projection | Use a deterministic projection of privacy-safe reproducible fields. Sort unordered records by stable keys and retain the order of sequences where it carries meaning. Keep capture timestamps, usage and collector diagnostics in the observation envelope. | [auto] |
| Hash complete observations | Include capture metadata in the same digest. |  |

It makes equivalent captures comparable and keeps coverage evidence available.

## Schema compatibility

How should comparison handle unknown versions?

| Option | Approach | Selection |
|---|---|---|
| Explain incompatible versions | Version the representation and normalization rules. Compare only under a supported, common contract and identify the incompatible version when comparison is unavailable. | [auto] |
| Coerce versions during comparison | Attempt a best-effort conversion when versions differ. |  |

It prevents version differences from being reported as content drift.

## Sensitive fields

What can cross the retention boundary?

| Option | Approach | Selection |
|---|---|---|
| Allowlisted fields and safe references | Build a safe projection before serialization, fingerprinting or rendering. Known sensitive values become absent values or safe typed references. Unknown or unscreenable content is omitted with a safe reason. Reference identifiers must contain approved metadata and must never derive from the sensitive value. | [auto] |
| Scan arbitrary payloads | Allow arbitrary values through unless a scanner flags them. |  |

It keeps raw values and their fingerprints out of comparison, retention and diagnostics.

## Content retention

When may file content be retained?

| Option | Approach | Selection |
|---|---|---|
| Explicit selection and policy | Default to metadata and safe references. Require per-artifact selection and an explicit retention policy for eligible content. Apply the same screening boundary before any retained bytes or content digest are created. Exercise this gate with synthetic artifacts. | [auto] |
| Retain all screened content | Automatically retain content accepted by screening. |  |

It permits intentional retention without recording file contents by default.

## Export

How does a user review what will be shared?

| Option | Approach | Selection |
|---|---|---|
| Preview a safe field selection | Require explicit export intent and field selection. Derive preview, JSON and human-readable output from the same safe record and apply further redaction before rendering. Consent to retain content does not authorize exporting it. | [auto] |
| Reuse the retained record verbatim | Export all locally retained fields in the requested format. |  |

It keeps both formats consistent and gives the user control of disclosure.

## Verification

How should the behavior be demonstrated before live scanning?

| Option | Approach | Selection |
|---|---|---|
| Synthetic fixtures and property tests | Use the existing fixture-first pattern. Check permutation and timestamp invariance, significant content changes and incompatible versions. Exercise a synthetic sensitive marker through both output formats, diagnostics, digest input and the content retention gate. Include controls that fail if a boundary is bypassed. | [auto] |
| Run against current host configuration | Collect live files to demonstrate the behavior. |  |

It covers A1 and A9 at fixture scope without reading host data.

## Deferred Ideas

- Phase 8 owns live discovery and collector selection.
- Phase 9 owns durable snapshot history, baselines and atomic interruption recovery.
- Confirm any policy for pruning real retained content, including shared artifact lifetime, before operating on user data.
