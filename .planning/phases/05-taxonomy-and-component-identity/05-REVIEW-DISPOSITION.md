---
phase: 05
review: 05-REVIEW.md
titles: json
findings:
  - id: CR-01
    severity: critical
    disposition: fixed
    title: "Observed versions are also reported as unknown"
  - id: WR-01
    severity: warning
    disposition: fixed
    title: "Text collapses distinct valid evidence states"
open: 0
total: 2
recorded: 2026-12-13T14:16:56.027Z
---

# Phase 05: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-01 | critical | fixed | 05-REVIEW-FIX.md |
| WR-01 | warning | fixed | 05-REVIEW-FIX.md |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.

## External review disposition for denniyahh/eidetic#3

Claude Opus and agy Gemini 4 Neon High reviewed only `46914ac8e646e3bcf12bd6f2c4bbe2f0335f8a9b` against `0dff2ad`. The Git note belongs to that baseline. The primary checkout retains the consolidated report in `.devflow/reviews/phase-05-46914ac/SUMMARY.md`. Earlier #1 and #2 corrections landed in `d572059`. This local round applies the operator's scoped response to [#3](https://github.com/denniyahh/eidetic/issues/3).

| Original finding | Decision and control |
|---|---|
| Claude F1 | Every batch reports relationship coverage. An absent input produces uncollected coverage for fedora-after. A supplied empty graph is observed. Both used to disappear. Existing edges, gaps and candidate lists survive. No removal or snapshot-wide coverage follows. |
| Claude F5 and agy 3 | Reject a system principal and a known-absent user principal. Unknown evidence resolves no key. The former system test used an observed user. Valid whole scopes and two user principals now exercise distinct keys. |
| Claude F6 and agy 4 | For version comparisons, one known claim fills unknown evidence in both outputs. Explicit absence agrees only with absence or unknown. Reject disagreeing observations, presence against absence and both reserved reference labels. Version remains outside identity. |
| Claude F7 and agy 5 | Validate the sole canonical observed sensitivity, restricted, before normalization. Misspellings and case variants now fail closed. Unknown and known absence retain their states. Protected kinds still require references. |
| Claude F3/F4 and agy 2 | Invalid and duplicate declarations formerly lost to derived dangling errors. Check declarations first within the batch using fixed codes. Valid declarations still expose missing endpoints. No new diagnostic format. |
| Claude F10/F11 and agy 7 | The first Fedora viewer was the after row. Select the system viewer by batch. Exercise coverage, identity status and quoted observed unknown, known-absent and missing-check in parity checks. The environment control establishes only invariance to the tested marker. |
| Claude F2 and agy 1 | Keep every candidate unverified and select none. Preserve the unresolved missing slot and rejection of duplicate complete keys. |
| Claude F8/F9, agy 6 and residual risks from both reviewers | Defer graph cycle policy, distinct protected reference identities, platform and target consistency, source and provider separation, and live collection. The demo stays synthetic and read-only. |

## Fedora evidence

Tested signed code commit `2ee1169f87fdff02e67b3dae96efbf104bf6e554` on `feature/phase-05`. Local logs, JUnit and mutation outcomes are in `.gsd/tdd-evidence/05-issue3/`, including the successful reruns under `retry/`.

- Seven tests failed against unchanged production code. The parity check separately failed on the new coverage line and then on quoted observed evidence. All 29 focused nextest cases passed after repair.
- The executable retained all 24 rows and all ten previous edges. Its existing graph payloads matched the baseline after excluding the additive coverage field. Default and explicit text matched. Repeated JSON was identical. The empty working directory stayed empty.
- Strict locked workspace Clippy across all targets, format, cargo-machete, pinned Gitleaks history scan and `mise run supply-chain` passed. Cargo-deny warned about duplicate syn and yanked serde, serde_core and serde_derive versions. Its first attempt could not lock the advisory database in the sandbox.
- The Mac was under maintenance. With `AGENTS_LOCAL_HEAVY=1`, cargo-mutants selected the taxonomy diff against 46914ac and ran the focused nextest filter. The first build exhausted temporary storage. The disk-backed rerun caught 15 of 15 viable mutants, with 14 unviable and zero missed or timed out. This is the generated diff inventory. Declaration precedence and sensitivity also have direct failing controls.
- Nightly LLVM coverage passed 29 tests and measured 1,510/1,538 lines and 71/80 branches across the five taxonomy modules including inline tests.
- The initial sandbox workspace run returned 124 with quota and socket errors. With disk-backed temporary fixtures and local socket access, locked workspace nextest exited 0 with 818 passed and one ignored.
- The shared-branch artifact check exited 1 on both 46914ac and the fix. It flags the tracked planning tree and agent files, including new Quick records. This local branch remains unsuitable for direct publication. Native macOS, hosted CI and post-fix external review are unverified.

## Context-clear handoff

Resume in `/var/home/denniyahh/Github/eidetic/.worktrees/phase-05` on `feature/phase-05`. For denniyahh/eidetic#3, compare HEAD with the tested SHA above and read `05-VERIFICATION.md`. Only local synthetic Fedora evidence is available. The prior review and Git note end at 46914ac.

From `/var/home/denniyahh/Github/eidetic`, run `devflow wait --phase 5 --for 45` and `devflow history 5`. Exit 75 means the runner is still active. Inspect `devflow gate show 5 --stage validate` or `devflow gate list` for the actual next gate. Leave approval to the operator. Do not start another runner or publish the branch.
