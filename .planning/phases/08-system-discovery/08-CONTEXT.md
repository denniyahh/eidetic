# Phase 8: System discovery - Context

**Gathered:** 2026-12-24
**Status:** Ready for planning

<domain>
## Phase Boundary

Deliver a read-only, on-demand inventory of a Fedora developer machine under current user permissions, with no setup. Cover SCAN-01 and SCAN-02 and the discovery portions of A3, A9 and A10. Phase 9 owns saved snapshots and history. Phase 10 owns semantic diffs.

</domain>

<decisions>
## Implementation Decisions

All choices below were selected by `--auto`. The operator has not reviewed them individually.

### Command surface

- **D-01:** [auto] Add `ude scan` as a new top-level, read-only command with text and JSON output from one result. Print to stdout only and persist nothing. Existing commands and state formats stay unchanged. Doctor audits a baseline, and the PRD leaves the executable rename undecided. — **Reversibility:** costly — scripts may come to depend on the command name and flags

### Collector set

- **D-02:** [auto] Cover every SCAN-01 class: requested rpm-ostree layers, Flatpak applications in system and user scope, Homebrew tools, language runtimes, selected configuration, project manifests, directory presence, and systemd user services. Missing providers report unsupported coverage. System units and macOS collectors are outside this phase. This is the smallest set that meets the requirement.

### Filesystem reach

- **D-03:** [auto] Use a small documented allowlist for configuration and directory presence. Inspect project manifests only under the current directory or roots the user passes, with bounded depth and no symlink following. Do not walk the whole home directory. It bounds scan time and avoids collecting private paths.

### Configuration and privacy

- **D-04:** [auto] Record presence, kind and approved metadata. Never emit file contents, environment values, unit command lines, or digests of unscreened content. Build the Phase 07 safe projection before output, and represent home paths relative to a home token. It carries forward Phase 07 D-03 and D-04.

### Scopes and exclusions

- **D-05:** [auto] Offer repeatable command-line selection and exclusion using stable collector and scope names. Exclusion wins over selection. Unknown names are errors. An excluded scope stays in the report as excluded. Do not add a persistent scan policy file. A first scan must work without setup.

### Coverage

- **D-06:** [auto] Report complete, partial, unsupported, excluded or failed for each collector and scope, with a typed safe reason. Raw stderr never reaches the report. Parse errors and truncated output cannot be complete. An empty result is meaningful only with complete coverage. Missing evidence must not look like removal.

### Failure isolation

- **D-07:** [auto] Run each collector through a bounded, noninteractive process with its own timeout and output limit. Keep other results on failure. Exit successfully when a report is produced, even with failed coverage, and make the incomplete state prominent. Reserve nonzero exits for invalid input or no usable report. Coverage carries the outcome, so automation should read it from JSON. — **Reversibility:** costly — automation may depend on the exit behavior

### Host safety

- **D-08:** [auto] Use fixed argument lists, never a shell, privilege elevation, credential prompts or network access. Disable tool auto-update and auto-install behavior. Omit a probe if research cannot show it is read-only. Some package-manager and runtime shims can change the host when invoked.

### Provenance and unclassified items

- **D-09:** [auto] Attach collector, scope and evidence source to every observation. Mark an item as user-requested only when its provider says so. Show unclassified items in supported scopes with a safe label and how to exclude them. Do not guess ownership or merge similar names across providers. It preserves Phase 05 identity and uncertainty rules.

### Record model

- **D-10:** [auto] Extend the Phase 07 projection to accept validated dynamic identifiers, since its current keys are closed fixture enums. Keep v1 bytes and their known-answer tests unchanged. Introduce a new contract version if the live encoding cannot preserve them. Treat scan JSON as versioned and provisional until Phase 09 stores it. One privacy and comparison boundary should serve live and fixture data. — **Reversibility:** costly — Phase 09 snapshots will build on this encoding

### Verification

- **D-11:** [auto] Test parsers and the command with synthetic outputs and fake executables. Cover denied, missing, malformed, oversized and hung collectors, shuffled order, exclusions and a sensitive marker. Add property tests for order invariance, coverage and privacy. Run one manual Fedora scan without committing its output. CI stays deterministic and no private inventory enters the repository.

### Planner Discretion

Choose module layout, internal types, exact flag spelling, timeouts, output limits and the initial allowlist. Document the limits and measure scan time on the Fedora host.

</decisions>

<canonical_refs>
## Canonical References

Read these before planning or implementing.

- `.planning/ROADMAP.md` — Phase 8 scope and the Phase 9 handoff.
- `.planning/REQUIREMENTS.md` — SCAN-01 and SCAN-02.
- `.planning/PROJECT.md` — Local control and UDE compatibility.
- `docs/PRD-v0.1.md` — R1, R6, A3, A9 and A10.
- `docs/host-probes.md` — Candidate Fedora commands and fields. Recheck them during research.
- `docs/ENVIRONMENT_HISTORY.md` — Coverage, identity and determinism rules.
- `AGENTS.md` — Fedora Atomic, privilege and credential-prompt constraints.
- `.planning/phases/05-taxonomy-and-component-identity/05-CONTEXT.md` — Identity and unknown evidence.
- `.planning/phases/07-canonical-representation-and-privacy/07-CONTEXT.md` — Safe projection, retention and export.
- `.planning/phases/07-canonical-representation-and-privacy/07-LEARNINGS.md` — Coverage visibility and ordering controls.

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets

- `src/process.rs` runs noninteractive commands with timeouts and process-group cleanup. Its `stderr_excerpt` redacts URL userinfo only, so it is not a safe report diagnostic. Check whether output size needs a new bound.
- `src/records/model.rs` provides the safe projection, coverage-aware comparison and canonical encoding. Components, targets, providers and slots are closed fixture enums.
- `src/taxonomy/` provides identity, classification and explicit unknown evidence. Several identifiers are static fixture strings.
- `src/sanitizer/mod.rs` provides an additional byte-screening check.

### Integration Points

- Add the command in `src/cli/mod.rs` and dispatch it from `src/main.rs`.
- Keep discovery separate from `src/sync/state.rs`, which owns UDE sync state.
- `tests/phase07_properties.rs` and `.github/workflows/property-tests.yml` show the property-test entry point and its zero-test guard.

</code_context>

<specifics>
## Specific Ideas

Demonstrate A3 at discovery scope by denying one collector: its coverage changes while all other results remain. Restoring access should restore its results. Text and JSON must agree on item counts and coverage.

</specifics>

<deferred>
## Deferred Ideas

- Phase 9: saved snapshots, baselines and retries for unstable observations.
- Phase 10: semantic diffs and adopting changes into profiles.
- Phase 11: monitoring, scheduled scans and resource budgets.
- Later platform work: live macOS collectors. Record any scheduling gap before Phase 13 acceptance.
- System-level systemd units, a persistent scan policy and an `eidetic` executable.

</deferred>

---

*Phase: 8-System discovery*
*Context gathered: 2026-12-24*
