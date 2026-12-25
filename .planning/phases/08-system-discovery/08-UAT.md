---
status: complete
phase: 08-system-discovery
source: [08-VERIFICATION.md]
started: 2026-12-25T04:19:07.093Z
updated: 2026-12-25T11:49:38.806Z
---

## Current Test

[testing complete]

## Tests

### 1. Read the text report of ude scan on the Fedora host
expected: The first lines show whether the scan is complete. Layers, applications, tools, runtimes, configuration, projects and services you recognize are listed, and nothing private is shown that you would not want on screen.
result: pass
note: "passed on the operator's instruction to scan it instead of reading it. gitleaks 8.30.1 found no secret in the text or JSON report, and a planted token was caught in both. Searches found no user name, home path, email or IP address. Not checked by a person: whether every listed item is correct."

### 2. Run property-tests on GitHub after the operator approves the push
expected: A pull request into develop starts the workflow. Every Phase 8 step passes with a count above zero, and WINDOWS.md entry 4 is closed.
result: pass
note: "PR 14 at 8a2f110: all checks passed. The property-tests job took 88 s of its 10 minute limit, and every Phase 8 step had a nonzero count."

### 3. Resolve the nine unresolved prohibitions
expected: The operator confirms each row of the Prohibitions table, or names the one that needs enforcement.
result: pass
note: "The operator confirmed all nine rules in the session chat on 2026-12-25."

### 4. Decide on threat T-08-20
expected: The operator accepts that a scan runs bin/rustc --version of each real rustup toolchain in the home, or asks for the version to be left out.
result: pass
note: "accepted by the operator on 2026-12-25 and recorded in 08-SECURITY.md."

## Summary

total: 4
passed: 4
issues: 0
pending: 0
skipped: 0
blocked: 0

## Host check after the external review

- run: 2026-12-25T13:06:26Z by the driving agent, on the Fedora host
- code: `67fe2ef` (checkout `f5e0f2f`, which adds only review notes), release build
- command: `ude scan --root <this repository> --format json`, twice, read in memory only
- result: exit 0 and 0; stderr empty both times; digests equal
- rows: 10 complete, 1 partial (mise, items-unreadable), 1 unsupported (node, provider-missing), the same as before the review fixes
- saved: no inventory

## Gaps
