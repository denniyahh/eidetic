---
phase: "05"
status: all_fixed
review: 05-REVIEW.md
implementation: d5720590c93ef4ee56ef7c6236027d04d1fa00da
---

# Phase 05 review fixes

## Fixed

### CR-01: Observed versions are also reported as unknown

Commit `d572059` makes version-based comparisons supply the same evidence to the installation report. Version remains outside the key. The independent re-review confirmed the five affected CLI rows agree in both formats.

### WR-01: Text collapses distinct valid evidence states

Commit `d572059` quotes observed labels that would otherwise look like missing evidence. The regression control distinguishes both forms in text and JSON. The current embedded fixtures retain their existing labels.

## Checks

Both original assertions failed at `1d55f56` before the fix. The fixed commit passed all 24 taxonomy cases, strict Clippy, and formatting. The independent re-review reported no remaining production findings.
