---
phase: 05-taxonomy-and-component-identity
reviewed: 2026-12-13T14:09:39Z
depth: deep
head: d3a2b83
implementation: 3f8cae7
files_reviewed: 8
files_reviewed_list:
  - src/cli/mod.rs
  - src/main.rs
  - src/taxonomy/classification.rs
  - src/taxonomy/fixtures.rs
  - src/taxonomy/identity.rs
  - src/taxonomy/mod.rs
  - src/taxonomy/relationships.rs
  - tests/e2e_lifecycle.rs
findings:
  critical: 1
  warning: 1
  info: 0
  total: 2
  necessity: 0
status: issues_found
---

# Phase 05 code review

Traced the demo from CLI parsing through fixture construction, evidence validation, identity indexing, batch-local relationship validation, and both renderers. The binary runs from embedded fixtures and buffers validation failures before writing. The existing CLI exposes contradictory version evidence for five observations. A focused variant check also reproduced a text-only ambiguity for otherwise valid evidence.

## Narrative Findings (AI reviewer)

### CR-01: Observed versions are also reported as unknown

**Severity:** BLOCKER
**File:** `src/taxonomy/identity.rs:217`
**Issue:** `classify` names the comparison property `version` for packages, language runtimes, and development tools (`src/taxonomy/classification.rs:174`). The corresponding fixtures place their observed version in that property. `Sample::from` sets the separate version field to `Unknown` (`src/taxonomy/mod.rs:101`), which `checked_row` reports unchanged. The real CLI reports five rows with observed comparison versions and unknown top-level versions in JSON. Three are resolved installations. The Fedora overlay prints `compare.version=1.2.0` and `version=unknown` on the same text line. The macOS Homebrew and native preview tools do the same for `2.0.0` and `1.0.0`. A consumer reading the installation observation loses version evidence that the same row already carries.

**Fix:** Use one version evidence source for classes whose comparison property is version. Keep version outside the installation key. Add a CLI assertion that every row comparing versions reports the same version evidence in its observation, including known-absent and unknown states.

### WR-01: Text collapses distinct valid evidence states

**Severity:** WARNING
**File:** `src/taxonomy/mod.rs:77`
**Issue:** Observed strings render without a tag, and missing states use bare tokens. The validator accepts `unknown` and `known-absent` as observed values (`src/taxonomy/classification.rs:196`). The capability report similarly prints a check named `missing-check` exactly like a missing check (`src/taxonomy/relationships.rs:19`). In a temporary test using the current modules, changing only the fixture ownership from unknown to observed `unknown` produced identical text and different JSON. Changing only a missing capability check to a check named `missing-check` did the same. The production fixtures avoid these spellings as observed values.

**Fix:** Escape or qualify observed values that collide with a missing-state label. Add text and JSON controls that exercise both a reserved-looking observed value and its corresponding missing state.
