# Requirements: Eidetic

## v0.1 Requirements

### Taxonomy and component identity

- [x] **TAX-01**: Classify components using independent dimensions with explicit unknowns, including ownership, portability, sensitivity and utilization.
- [x] **TAX-02**: An upgrade retains identity while parallel installations remain distinct, even across scopes.
- [x] **TAX-03**: Represent dependencies and provider alternatives without assuming functional equivalence. Reject ambiguous identities and broken references.

### Profiles and targets

- [x] **PROF-01**: Standalone and linked profiles pin a revision. Resolve inheritance and omissions with per-value provenance and reject cycles.
- [x] **PROF-02**: Targets retain independent identities, profile assignments and history. Preview conflicting parent updates without advancing children.

### Canonical representation and privacy

- [x] **DATA-01**: Stable versioned digests ignore enumeration order and volatile metadata. Explain incompatible schema versions.
- [x] **DATA-02**: Keep records local, redact before retention, use references for sensitive inputs, and require explicit content retention and export choices.

### System discovery

- [x] **SCAN-01**: Read-only Fedora collectors cover requested layers, applications, tools, runtimes, selected configuration, project manifests, directory presence and user services.
- [x] **SCAN-02**: Expose selectable scopes, exclusions, provenance, unclassified observations and per-collector coverage. A failed collector leaves other results usable.

### Snapshots and history

- [x] **HIST-01**: Save immutable snapshots and named baselines atomically with coverage and profile revision. Preserve the last good state through interrupted writes.
- [x] **HIST-02**: Compare retained scans after later edits and bound retries for unstable observations. Retain the last complete observation per scope.

### Semantic diffs and profile editing

- [x] **DIFF-01**: Compare targets, revisions and desired state. Distinguish intent, substitutions, unknowns, unmanaged additions and drift in JSON and human-readable reports.
- [x] **DIFF-02**: Select, promote, revert or omit individual settings with impact previews. Preserve historical observations and unrelated overrides.

### Optional monitoring and reconciliation

- [ ] **MON-01**: Pause and resume optional monitoring within measured resource budgets. Events trigger reobservation, with full reconciliation after uncertain gaps.
- [ ] **MON-02**: Report net differences and unknown intervals without inventing event times. Missing coverage cannot establish deletion.

### Platform resolution and clone previews

- [ ] **CLONE-01**: Create linked or independent profiles from selected declared components and dependencies. Review local additions and omit host-bound identity.
- [ ] **CLONE-02**: Pin resolver inputs, explain exact, substitute, partial, manual and unavailable outcomes and separate required gaps. Preview changes without applying them.

### Multi-machine acceptance

- [ ] **UAT-01**: Run the PRD journey on representative Fedora and macOS machines plus VM and Docker fixtures, including offline catch-up and profile conflicts.
- [ ] **UAT-02**: Record A1–A10 with target, revision and outcome. Confirm repeatable previews, JSON and Markdown agreement and operation with monitoring disabled.

## Future requirements

Provisioning, rollback, fleet rollout and opt-in optimization follow the [milestone strategy](MILESTONE-STRATEGY.md).

## Out of scope

No installation or remediation of target software, unattended publication, raw credential retention or mandatory background service. Preserve the Eidetic command and compatibility with existing project state.

## Traceability

| Requirement | Phase | Status |
|---|---|---|
| TAX-01 | Phase 5 | Complete |
| TAX-02 | Phase 5 | Complete |
| TAX-03 | Phase 5 | Complete |
| PROF-01 | Phase 6 | Complete |
| PROF-02 | Phase 6 | Complete |
| DATA-01 | Phase 7 | Complete |
| DATA-02 | Phase 7 | Complete |
| SCAN-01 | Phase 8 | Complete |
| SCAN-02 | Phase 8 | Complete |
| HIST-01 | Phase 9 | Complete |
| HIST-02 | Phase 9 | Complete |
| DIFF-01 | Phase 10 | Complete |
| DIFF-02 | Phase 10 | Complete |
| MON-01 | Phase 11 | Pending |
| MON-02 | Phase 11 | Pending |
| CLONE-01 | Phase 12 | Pending |
| CLONE-02 | Phase 12 | Pending |
| UAT-01 | Phase 13 | Pending |
| UAT-02 | Phase 13 | Pending |
