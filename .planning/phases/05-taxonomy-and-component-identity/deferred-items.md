# Phase 05 deferred items

- Wave 1's local shared-branch hygiene check rejected tracked planning artifacts and `GEMINI.md`. The same check produced identical diagnostics at pre-wave `0dff2ad` and the Wave 1 code tip. The workflow checks pushes and pull requests targeting `main` or `develop`.
- The pinned dependency check passed while reporting yanked entries for `serde`, `serde_core`, and `serde_derive` 1.0.229 and duplicate `syn` versions. The Wave 1 lockfile matches its baseline.
- At Wave 1 code tip `b6b5876`, `test_push_timeout_hanging_hook` failed its existing elapsed-time assertion in the concurrent host suite and passed in the serial continuation. The exact-commit inventory and both outcomes are recorded in `05-01-SUMMARY.md`.
