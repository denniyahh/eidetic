# Roadmap: Eidetic

## Overview

Deliver a local, reviewable record of developer environments and deterministic cloning previews. [Milestone strategy](MILESTONE-STRATEGY.md) · [PRD](../docs/PRD-v0.1.md)

## v0.1 Discovery and Version Control

Phases 5–13.

## Phases

- [x] **Phase 5: Taxonomy and component identity** — Give developers a stable vocabulary for comparing installations across targets. (completed 2026-12-13)
- [x] **Phase 6: Profiles and targets** — Let users declare shared intent and explicit differences before a machine exists. (completed 2026-12-22)
- [x] **Phase 7: Canonical representation and privacy** — Make equivalent content comparable and safe to retain. (completed 2026-12-23)
- [x] **Phase 8: System discovery** — Produce a useful inventory under current user permissions without setup. (completed 2026-12-25)
- [x] **Phase 9: Snapshots and history** — Save comparable observations that survive interruptions. (completed 2026-12-30)
- [x] **Phase 10: Semantic diffs and profile editing** — Let developers explain and deliberately adopt changes. (completed 2027-01-01)
- [ ] **Phase 11: Optional monitoring and reconciliation** — Recover persistent changes across monitoring gaps.
- [ ] **Phase 12: Platform resolution and clone previews** — Preview portable intent for a new computer, VM or container.
- [ ] **Phase 13: Multi-machine acceptance** — Demonstrate a reproducible, local, end-to-end user journey.

## Phase Details

### Phase 5: Taxonomy and component identity

**Goal**: Give developers a stable vocabulary for comparing installations across targets.
**Depends on**: Nothing (first Eidetic phase)
**Requirements**: TAX-01, TAX-02, TAX-03
**Success Criteria** (what must be TRUE):
1. Classify components using independent dimensions with explicit unknowns, including ownership, portability, sensitivity and utilization.
2. An upgrade retains identity while parallel installations remain distinct, even across scopes.
3. Represent dependencies and provider alternatives without assuming functional equivalence. Reject ambiguous identities and broken references.

PRD acceptance coverage — A1, A6, A8.
**Plans**: 3/3 plans complete

Plans:
**Wave 1**
- [x] 05-01-PLAN.md — Read-only CLI and independent classification dimensions

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 05-02-PLAN.md — Stable identity, parallel installations and collision handling

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 05-03-PLAN.md — Dependency validation and Fedora/macOS fixture comparisons

### Phase 6: Profiles and targets

**Goal**: Let users declare shared intent and explicit differences before a machine exists.
**Depends on**: Phase 5
**Requirements**: PROF-01, PROF-02
**Success Criteria** (what must be TRUE):
1. Standalone and linked profiles pin a revision. Resolve inheritance and omissions with per-value provenance and reject cycles.
2. Targets retain independent identities, profile assignments and history. Preview conflicting parent updates without advancing children.

PRD acceptance coverage — A6, A7.
**Plans**: 3/3 plans complete
**Wave 1**
- [x] 06-01-PLAN.md

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 06-02-PLAN.md

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 06-03-PLAN.md

### Phase 7: Canonical representation and privacy

**Goal**: Make equivalent content comparable and safe to retain.
**Depends on**: Phase 6
**Requirements**: DATA-01, DATA-02
**Success Criteria** (what must be TRUE):
1. Stable versioned digests ignore enumeration order and volatile metadata. Explain incompatible schema versions.
2. Keep records local, redact before retention, use references for sensitive inputs, and require explicit content retention and export choices.

PRD acceptance coverage — A1, A9.
**Plans**: 3/3 plans complete
**Wave 1**
- [x] 07-01-PLAN.md

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 07-02-PLAN.md

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 07-03-PLAN.md

### Phase 8: System discovery

**Goal**: Produce a useful inventory under current user permissions without setup.
**Depends on**: Phase 7
**Requirements**: SCAN-01, SCAN-02
**Success Criteria** (what must be TRUE):
1. Read-only Fedora collectors cover requested layers, applications, tools, runtimes, selected configuration, project manifests, directory presence and user services.
2. Expose selectable scopes, exclusions, provenance, unclassified observations and per-collector coverage. A failed collector leaves other results usable.

PRD acceptance coverage — A3, A9, A10.
**Plans**: 10/10 plans complete
- [x] 08-01-PLAN.md
- [x] 08-02-PLAN.md
- [x] 08-03-PLAN.md
- [x] 08-04-PLAN.md
- [x] 08-05-PLAN.md
- [x] 08-06-PLAN.md
- [x] 08-07-PLAN.md
- [x] 08-08-PLAN.md
- [x] 08-09-PLAN.md
- [x] 08-10-PLAN.md

### Phase 9: Snapshots and history

**Goal**: Save comparable observations that survive interruptions.
**Depends on**: Phase 8
**Requirements**: HIST-01, HIST-02
**Success Criteria** (what must be TRUE):
1. Save immutable snapshots and named baselines atomically with coverage and profile revision. Preserve the last good state through interrupted writes.
2. Compare retained scans after later edits and bound retries for unstable observations. Retain the last complete observation per scope.

PRD acceptance coverage — A4, A5.
**Plans**: 8/8 plans complete
- [x] 09-01-PLAN.md
- [x] 09-02-PLAN.md
- [x] 09-03-PLAN.md
- [x] 09-04-PLAN.md
- [x] 09-05-PLAN.md
- [x] 09-06-PLAN.md
- [x] 09-07-PLAN.md
- [x] 09-08-PLAN.md

### Phase 10: Semantic diffs and profile editing

**Goal**: Let developers explain and deliberately adopt changes.
**Depends on**: Phase 9
**Requirements**: DIFF-01, DIFF-02
**Success Criteria** (what must be TRUE):
1. Compare targets, revisions and desired state. Distinguish intent, substitutions, unknowns, unmanaged additions and drift in JSON and human-readable reports.
2. Select, promote, revert or omit individual settings with impact previews. Preserve historical observations and unrelated overrides.

PRD acceptance coverage — A3, A5, A6, A7, A9.
**Plans**: 8/8 plans complete

Plans:
**Wave 1**
- [x] 10-01-PLAN.md — Compare exact profile revisions and target assignments with origins

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 10-02-PLAN.md — Compare saved observations with coverage and population checks

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 10-03-PLAN.md — Explain historical intent through exact supplied mappings

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 10-04-PLAN.md — Filter screened reports and verify text and JSON agreement

**Wave 5** *(blocked on Wave 4 completion)*
- [x] 10-05-PLAN.md — Preview copy, revert, omit and promotion to a fresh revision

**Wave 6** *(blocked on Wave 5 completion)*
- [x] 10-06-PLAN.md — Select observed values and preview dependencies and linked conflicts

**Wave 7** *(blocked on Wave 6 completion)*
- [x] 10-07-PLAN.md — Confirm the exact proposal and save exclusively to a new file

**Wave 8** *(blocked on Wave 7 completion)*
- [x] 10-08-PLAN.md — Exercise the documented journey and require independent CI checks

### Phase 11: Optional monitoring and reconciliation

**Goal**: Recover persistent changes across monitoring gaps.
**Depends on**: Phase 10
**Requirements**: MON-01, MON-02
**Success Criteria** (what must be TRUE):
1. Pause and resume optional monitoring within measured resource budgets. Events trigger reobservation, with full reconciliation after uncertain gaps.
2. Report net differences and unknown intervals without inventing event times. Missing coverage cannot establish deletion.

PRD acceptance coverage — A2, A3, A4.

**Issues in scope** (operator decision, 2027-01-02):
- #33 — History capacity. Monitoring saves repeatedly, so decide how unchanged saves are skipped or deduplicated and how old captures are pruned. The issue holds measured growth.
- #45 — Lead `eidetic diff` output with changes for saved observations.
- #46 — Compare version sets in `eidetic diff` for tools with several versions.
- #47 — Explain partial coverage with specific reasons and hints, and report when a gap appears or clears.

**Plans**: 15 plans

Plans:
**Wave 1**
- [ ] 11-01-PLAN.md — Compare version sets in diff (#46) and list differences before equal rows (#45)

**Wave 2** *(blocked on Wave 1 completion)*
- [ ] 11-02-PLAN.md — Explain denied directories and links of Homebrew and mise, with hints in JSON (#47)

**Wave 3** *(blocked on Wave 2 completion)*
- [ ] 11-03-PLAN.md — Name the cause of a gap at every scan source (#47)

**Wave 4** *(blocked on Wave 3 completion)*
- [ ] 11-04-PLAN.md — Show a hint for every reason and verify what an older binary does with the new words (#47)

**Wave 5** *(blocked on Wave 4 completion)*
- [ ] 11-05-PLAN.md — Preview and confirm the removal of old captures and warn at 80% of a limit (#33)

**Wave 6** *(blocked on Wave 5 completion)*
- [ ] 11-06-PLAN.md — Compare observations across a changed device number

**Wave 7** *(blocked on Wave 6 completion)*
- [ ] 11-07-PLAN.md — Choose a reference per scope, compare an unsaved observation and share the private-file helpers

**Wave 8** *(blocked on Wave 7 completion)*
- [ ] 11-08-PLAN.md — Observe by hand with `eidetic monitor run` and report the net change per scope

**Wave 9** *(blocked on Wave 8 completion)*
- [ ] 11-09-PLAN.md — Recover from a gap with the exact net change, also for what was added during it

**Wave 10** *(blocked on Wave 9 completion)*
- [ ] 11-10-PLAN.md — Skip unchanged saves (#33) and report each gap once (#47)

**Wave 11** *(blocked on Wave 10 completion)*
- [ ] 11-11-PLAN.md — State unobserved intervals and recover from missed and interrupted runs

**Wave 12** *(blocked on Wave 11 completion)*
- [ ] 11-12-PLAN.md — Enable and disable the user units with recorded inputs and fixed limits

**Wave 13** *(blocked on Wave 12 completion)*
- [ ] 11-13-PLAN.md — Pause, resume and inspect monitoring

**Wave 14** *(blocked on Wave 13 completion)*
- [ ] 11-14-PLAN.md — Exercise the documented journey and require the evidence in CI

**Wave 15** *(blocked on Wave 14 completion)*
- [ ] 11-15-PLAN.md — Check the real units on the Fedora host and publish the measured budget *(has an operator checkpoint)*

### Phase 12: Platform resolution and clone previews

**Goal**: Preview portable intent for a new computer, VM or container.
**Depends on**: Phase 11
**Requirements**: CLONE-01, CLONE-02
**Success Criteria** (what must be TRUE):
1. Create linked or independent profiles from selected declared components and dependencies. Review local additions and omit host-bound identity.
2. Pin resolver inputs, explain exact, substitute, partial, manual and unavailable outcomes and separate required gaps. Preview changes without applying them.

PRD acceptance coverage — A7, A8, A10.
**Plans**: TBD

### Phase 13: Multi-machine acceptance

**Goal**: Demonstrate a reproducible, local, end-to-end user journey.
**Depends on**: Phase 12
**Requirements**: UAT-01, UAT-02
**Success Criteria** (what must be TRUE):
1. Run the PRD journey on representative Fedora and macOS machines plus VM and Docker fixtures, including offline catch-up and profile conflicts.
2. Record A1–A10 with target, revision and outcome. Confirm repeatable previews, JSON and Markdown agreement and operation with monitoring disabled.

PRD acceptance coverage — A1–A10.
**Plans**: TBD

## Progress

| Phase | Plans Complete | Status | Completed |
|---|---|---|---|
| 5. Taxonomy and component identity | 3/3 | Complete    | 2026-12-13 |
| 6. Profiles and targets | 3/3 | Complete    | 2026-12-22 |
| 7. Canonical representation and privacy | 3/3 | Complete    | 2026-12-23 |
| 8. System discovery | 10/10 | Complete    | 2026-12-25 |
| 9. Snapshots and history | 8/8 | Complete    | 2026-12-30 |
| 10. Semantic diffs and profile editing | 8/8 | Complete    | 2027-01-01 |
| 11. Optional monitoring and reconciliation | 0/0 | Not started | - |
| 12. Platform resolution and clone previews | 0/0 | Not started | - |
| 13. Multi-machine acceptance | 0/0 | Not started | - |
