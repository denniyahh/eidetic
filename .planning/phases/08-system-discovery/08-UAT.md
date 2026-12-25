---
status: testing
phase: 08-system-discovery
source: [08-VERIFICATION.md]
started: 2026-12-25T04:19:07.093Z
updated: 2026-12-25T04:19:07.093Z
---

## Current Test

number: 1
name: Read the text report of ude scan on the Fedora host
expected: |
  The first lines show whether the scan is complete. Layers, applications, tools, runtimes, configuration, projects and services you recognize are listed, and nothing private is shown that you would not want on screen.
awaiting: user response

## Tests

### 1. Read the text report of ude scan on the Fedora host
expected: The first lines show whether the scan is complete. Layers, applications, tools, runtimes, configuration, projects and services you recognize are listed, and nothing private is shown that you would not want on screen.
result: [pending]

### 2. Run property-tests on GitHub after the operator approves the push
expected: A pull request into develop starts the workflow. Every Phase 8 step passes with a count above zero, and WINDOWS.md entry 4 is closed.
result: [pending]

### 3. Resolve the nine unresolved prohibitions
expected: The operator confirms each row of the Prohibitions table, or names the one that needs enforcement.
result: [pending]

### 4. Decide on threat T-08-20
expected: The operator accepts that a scan runs bin/rustc --version of each real rustup toolchain in the home, or asks for the version to be left out.
result: [pending]

## Summary

total: 4
passed: 0
issues: 0
pending: 4
skipped: 0
blocked: 0

## Gaps
