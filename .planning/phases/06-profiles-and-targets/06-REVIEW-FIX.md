---
phase: "06"
status: fixed
fixed: 2
source_commit: a5ca21b95c027d38b1bb7db10d626bd2690139f2
---

# Phase 06 Review Fixes

## Fixed Issues

### CR-01: Positional arrays bypass the named-object declaration contract

The signed failing control at `58a2c96` isolated positional arrays at six record boundaries. Signed commit `a5ca21b` requires maps while retaining typed deserialization. The repaired fixture and strict field checks passed through the real CLI. Tracked in issue #5.

### WR-01: Document argument syntax for identifiers starting with a dash

The signed failing help control at `58a2c96` passed after the CLI and README documented equals-form values in `a5ca21b`. The same named profile, target, and preview selections succeed with that form.

## Verification

The internal re-review of `a5ca21b` reported zero open findings. All eight profile tests passed. The Linux host suite passed 826 tests with one existing skip. Formatting, strict Clippy, cargo-machete, and cargo-deny passed. The focused Phase 05 taxonomy regression gate passed 29 tests.
