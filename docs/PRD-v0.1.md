# Eidetic — Product requirements

**v.1 candidate · Draft for review · 12 December 2026**

## Product promise

A developer can start with a machine they already use, discover what makes it useful, and turn selected parts into a reproducible environment. They can compare any two machines, explain what changed while monitoring was off, and see what would carry over to a new workstation, VM or container before applying anything.

Eidetic should answer three questions with evidence. What do I have? Which differences did I choose? What would it take to reproduce this environment elsewhere?

## First user journey

A developer uses a Fedora workstation, a Mac laptop and a Linux test VM. They want one shared development baseline, a different database setup on the laptop, and an older compiler in the VM. They also need a Docker build environment with just the tools for one project.

1. Scan the workstation without writing a manifest first. Review coverage, select the tools and settings worth carrying forward, and name the first profile `development`.
2. Scan the Mac and compare it to the workstation. Accept the Mac's native provider for a required capability. Keep the remote database choice specific to the laptop.
3. Link the VM to a baseline revision and pin its compiler. Create an independent container profile by selecting the project's build inputs and their dependencies. Preview everything omitted or unresolved.
4. Pause monitoring. Upgrade a runtime, edit a shell preference and remove an extension. Resume and review a single net change set. Promote the runtime to the baseline and keep the preference local.
5. Review the effect on every linked target. The VM retains its compiler pin. The independent container stays fixed. A conflict requires a choice before a linked target advances.

Success means the user can explain every difference using the history, profile and coverage reports. Recreating the environment should require manual input only where the destination genuinely needs it.

## Scope and delivery boundary

The existing Eidetic implementation provides project initialization, template rendering, local state migration, bidirectional sync, conflict handling and doctor checks. The command is `eidetic`; it was called `ude` before the rename. Its [implementation specification](SPECIFICATION.md) describes current behavior.

The proposed first Eidetic milestone delivers read-only system discovery, editable profiles, history, comparisons, optional monitoring and cloning previews. Saving a profile changes Eidetic's own records. Applying a plan to install software, modify services or restore user data is a later milestone. That work will require reviewed execution plans, recovery from partial application, and post-application verification.

The first release should work locally through a standalone CLI, without a hosted account or a specific agent harness. Support both compact, versioned JSON for automation and a human-readable, diffable report. Publishing an inventory always requires an explicit export decision.

## Domain model

| Entity | Meaning | Invariant |
| --- | --- | --- |
| Component | An identifiable tool, setting, service, project or other managed item | Version and digest can change without changing identity. Parallel installations remain distinguishable. |
| Capability | An outcome a component or provider can supply | Each required capability has a named acceptance check or an explicit verification gap. |
| Profile | A versioned declaration of desired capabilities, components and preferences | A profile revision can be inspected before any target exists. |
| Target | A particular workstation, VM, container or other destination | Each target has its own identity, profile assignment and observation history. |
| Snapshot | An immutable record of observed state and coverage | Every observation carries its source, scope and collection outcome. |
| Resolution | The chosen providers, versions, inputs and compromises for one profile and target | A saved resolution pins the inputs needed to repeat the decision. |
| Change set | A comparison between explicitly identified revisions or observations | Its direction, evidence and uncertainty remain inspectable. |

### Classification

The taxonomy spans the system foundation and hardware capabilities, packages, language runtimes, development tools and applications, configuration, shell environment, identity references, agent infrastructure, services, projects, developer data, preferences and ephemeral state. A class defines how to recognize, normalize and compare an item. Collectors declare which classes and scopes they cover.

Record scope, ownership, portability, mutability, sensitivity, reproduction strategy, importance, utilization and lifecycle separately. Users may prioritize a rarely used recovery tool or exclude a frequently used cache. Unknown utilization stays unknown. Usage tracking is opt-in and never authorizes removal. Keep volatile observations outside the reproducible content digest.

## Functional requirements

### R1 · Discover an existing system

Scan the local machine under the user's permissions. Provide a useful default scan, selectable scopes, exclusions and a coverage report. Each collector reports complete, partial, unsupported, excluded or failed coverage. A collector failure must leave other results usable. Show unclassified items within supported scopes and explain how to classify or exclude them.

The initial Fedora scope includes requested OS layers, Flatpak and Homebrew packages, runtimes, selected configuration, project manifests, directory presence and user services. Evaluate analogous macOS providers against the same taxonomy. Distinguish installed dependencies from user requests when evidence permits. Keep unknown ownership explicit. See the original [host probe research](host-probes.md).

### R2 · Preserve history and catch up

Save immutable snapshots locally, name baselines, list history, and compare any two retained scans. Normalize ordering, paths and class-specific values deterministically. Separate the digest of reproducible content from capture metadata. Version the taxonomy and normalization rules. Explain comparisons across incompatible revisions.

Treat events as hints to reobserve affected components. On restart, overflow or uncertain coverage, reconcile against the last complete observation for each scope. Fall back to a full scan when needed. Report net changes and the unobserved interval. An install followed by removal during downtime may leave no evidence. Never invent intermediate events, attribution or timestamps.

A failed or excluded collector cannot establish deletion. Retry unstable observations within a bounded interval or mark them uncertain. Publish snapshots atomically and retain the last good baseline through interruption.

### R3 · Make differences explainable

Support historical comparisons, observed-versus-desired drift, and side-by-side comparisons of profiles and targets. Include additions, removals, version changes, content changes and changes in coverage. For each difference expose the prior and current value where safe, source, applicable profile revision and reason. Distinguish explicit choices, provider substitutions, unmanaged additions, unexpected drift and insufficient evidence.

A scan never silently updates desired state. Let users filter differences, adopt selected changes, leave drift unresolved or exclude future observation by policy. Preserve the original observation and its contemporaneous profile assignment.

### R4 · Edit profiles and clone selectively

Support standalone profiles and linked profiles with a pinned parent revision. Show every effective value and where it came from. Let users copy a component, remove an override, explicitly omit a component or promote a change to the shared baseline. Preview dependent components and affected targets before saving. Reject inheritance cycles and surface conflicting edits. Keep earlier revisions available for comparison and reversal.

A clone defaults to the declared profile and offers reviewed additions from a recent scan. An independent clone freezes the selected intent. A linked clone can preview and adopt parent updates. Give the destination its own identity and history. Never copy host-bound identity, credentials or private data implicitly.

### R5 · Resolve across platforms

Generate a preview from a profile revision, target facts, provider catalog and resolver version. Record selected providers, dependency edges, versions and available content digests. Report exact matches, proposed equivalents, partial adaptations, manual steps and unavailable components. Show deliberate omissions separately. Surface unmet required capabilities before optional differences. A substitution remains provisional until its behavioral check passes.

Replaying identical inputs must produce the same plan. Changes in provider availability must be visible before replacing a pinned choice. A digest identifies content. Recovering the content requires a retained artifact or a reproducible source.

### R6 · Protect local control

Keep history local by default. Minimize collected fields, store sensitive dependencies as references, and exclude raw credentials and private keys from snapshots, logs and exports. Avoid interactive credential prompts during background work. Retaining selected file content requires explicit consent and a retention policy. Preview exported fields and allow redaction before sharing.

Support on-demand scans even when unattended monitoring is disabled. Monitoring must be easy to pause, inspect and stop. The first monitoring design must set resource budgets and document which changes it can miss. Respect immutable hosts and user privilege boundaries.

## Acceptance criteria

| ID | Scenario | Observable result |
| --- | --- | --- |
| A1 | Repeat a scan with shuffled collector order and different timestamps | Same reproducible digest and empty component diff. |
| A2 | Stop monitoring, add a tool, upgrade a runtime, edit a preference and remove an extension | Reconciliation finds all four persistent changes. A new full scan agrees. The next unchanged scan reports no further changes. |
| A3 | Deny one collector access, then restore it | Coverage becomes partial with zero false removals. A real removal appears after successful collection. |
| A4 | Interrupt a scan or change a file during collection | The prior snapshot stays readable. Partial or unstable evidence is labeled. |
| A5 | Compare two past scans after editing a profile and taking another scan | The historical comparison and its profile references remain reproducible. |
| A6 | Observe the same older compiler on the laptop and the pinned VM | Only the laptop shows unexpected drift. Both show the origin of the requested version. |
| A7 | Promote a change while a linked profile has a conflicting override | Preview explains the conflict. No destination advances silently. An independent clone stays fixed. |
| A8 | Preview the same workstation profile on macOS, a VM and a Docker build target | Each plan explains provider choices, deliberate omissions and unmet requirements. Repeating with pinned inputs produces the same plan. |
| A9 | Scan a fixture containing a sensitive setting, then export it | Raw sensitive values are absent from retained history and both report formats. Human and JSON reports agree on change counts and coverage. |
| A10 | Run on a new developer machine with monitoring disabled | The user can discover, compare, save a profile and preview a clone without a prewritten manifest or a running service. |

## Proposed roadmap

| Phase | Deliverable | Evidence |
| --- | --- | --- |
| 05 | Taxonomy, identity and component relationships | Fixtures distinguish upgrades, parallel installs and provider alternatives. |
| 06 | Profiles, targets, inheritance and explicit overrides | Effective values have origins. Cycles and conflicting edits are reported. |
| 07 | Canonical representation, content storage and privacy boundaries | Stable digests, schema compatibility and safe export tests. |
| 08 | Extensible system discovery | First useful Fedora inventory and a collector coverage report. |
| 09 | Immutable snapshots and history | Interruption recovery and repeatable historical comparisons. |
| 10 | Semantic diffs, drift review and profile editing | Selective adoption and explanations for intentional differences. |
| 11 | Optional monitoring and reconciliation | Pause, missed events and restart converge with a full scan. |
| 12 | Platform resolution and cloning previews | Deterministic previews for physical machines, VMs and containers. |
| 13 | Multi-machine acceptance | Demonstrate the complete journey on representative Fedora and macOS hosts plus VM and container fixtures. |

## Decisions to validate before implementation

- Select the minimum collector set and define scan time, storage and monitoring overhead budgets on representative hosts.
- Decide which content may be retained, how long history survives and how deletion interacts with shared content.
- Compare the original [storage proposal](data-model-proposal.md) and [architecture alternatives](../SPECIFICATION.md) against the acceptance criteria. SQLite and Markdown remain candidates.
- Decide how scheduled reconciliation and optional native event monitoring coexist with Eidetic's original on-demand scope.
- Define provider equivalence checks and minimum supported platform versions. Windows runtime verification remains an explicit follow-up.
- Decide when to stop reading the [names from before the rename](SPECIFICATION.md#33-names-from-before-the-rename). Preserve existing projects throughout the transition.

## Related material

- [Environment history and profile examples](ENVIRONMENT_HISTORY.md)
- [Original Eidetic design brief](EIDETIC_ORIGINAL.md)
- [Original operator decisions](../DECISIONS.md)
- [Eidetic implementation architecture](ARCHITECTURE.md)
