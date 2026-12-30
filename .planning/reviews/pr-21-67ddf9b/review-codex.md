**Verdict: Approve with one non-blocking concern.** No concrete regression identified in the supplied diff at `67ddf9b`.

- **Timeout:** `src/semantic/mod.rs:651–685` bounds acceptance and reads. A stalled probe can consume one second of the five-second budget, but cannot indefinitely block the fixture.
- **Unexpected POSTs:** `tests/e2e_lifecycle.rs:11380–11386` correctly counts POSTs to any path before filtering. Wrong-path POSTs cannot silently satisfy a zero-call assertion.
- **Skipped calls:** `tests/e2e_lifecycle.rs:11417–11436` independently exercises empty connections, GET, HEAD and alternate-path POSTs, avoiding compensating miscounts.
- **Residual false-pass risk:** `tests/e2e_lifecycle.rs:11206–11213,11380–11386` ignores all non-POST requests, including an accidental application GET. Previously, every accepted connection counted. This weakens zero-call detection, but is consistent with the requested probe tolerance.

**Pre-existing risk:** The lifecycle fixture’s five-second per-connection read timeout remains susceptible to slow clients (`tests/e2e_lifecycle.rs:11371–11374`).

Diff-only review. Runtime behavior and surrounding assertions remain unverified.
