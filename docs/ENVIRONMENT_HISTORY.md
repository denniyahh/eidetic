# Environment discovery and history

Draft proposal for the next Eidetic milestone

## User outcome

A developer can point Eidetic at their own machine, discover the development environment with minimal setup, and compare any two saved scans. If monitoring stops for a week, the next scan shows what changed over that week and where the comparison is incomplete. A developer can select changes to carry forward into a portable environment definition.

The long-term goal is to reproduce that definition on another machine. A target may use a different provider for a capability. The reproduction plan should explain which requirements can be satisfied exactly, which need substitution or manual action, and which are unavailable. A provider mapping needs a behavioral check before Eidetic can claim equivalence.

## Proposed first workflow

1. **Scan.** Discover the supported component classes across the local system, user environment and configured projects. Start with read-only collectors under the current user's permissions. Show coverage by class and let the user exclude scopes. Keep observations local by default.
2. **Save.** Record an immutable snapshot with a stable identifier. Allow names such as `before-upgrade` to refer to snapshots. Keep history separate from the per-project sync ledger, whose ancestor records support merging.
3. **Compare.** Show additions, removals and modifications between two observations. Separately compare the latest observation with a named baseline or desired manifest to show drift. A scan never silently changes the user's desired state.
4. **Review.** Let users adopt selected changes, ignore a class by policy, or leave drift unresolved. Preserve the original observations. A baseline records a known state. Restoring that state is a separate operation that needs available content, providers and user authorization.

## Named configurations for machines, VMs and containers

Users can maintain a separate, versioned description of what belongs on each target. A configuration can stand alone or inherit a pinned revision of a shared baseline. A target has its own identity and scan history. Multiple targets can use the same configuration, and a configuration can exist before its target does.

For example, a developer might share a Rust toolchain and formatter across these targets.

| Target | Explicit choices | What Eidetic should explain |
| --- | --- | --- |
| Main workstation | Desktop editor and local database | Which settings a new clone would inherit |
| Laptop | Same editor, remote database | Why the local database is absent |
| Test VM | Older Rust toolchain for compatibility tests | Which version is pinned and where |
| Docker build container | Compiler and formatter only | Which workstation components were deliberately omitted and which inputs the build still needs |

### Compare and edit

Show the effective configuration side by side, including the source of each value. Let the user filter to differences, inspect a component, copy a selected setting to another configuration, revert an override to its inherited value, or promote a setting to the shared baseline. Preview the affected targets before saving a new revision. Keep the previous revision available for comparison and reversal.

Compare each scan with the effective configuration assigned at scan time. Keep intentional overrides, platform substitutions, unexpected drift and missing evidence distinguishable. For example, an older compiler on the test VM can be intentional while that same version on the laptop is drift. A later edit to the laptop configuration should leave historical comparisons reproducible.

### Clone an environment

1. Select a source configuration and revision. Show differences from the source machine's latest scan so the user can include selected local changes. Default to the declared configuration.
2. Choose an independent copy or a linked configuration. An independent copy preserves the resolved intent at that revision. A linked configuration can preview and adopt later baseline revisions while retaining local overrides. Flag conflicts when both sides changed the same setting.
3. Select the destination and preview its configuration. Explain inherited values, explicit omissions, provider substitutions, unsupported requirements and manual steps. Give the destination its own identity. Keep machine-bound identities and private data out of the copy.
4. Save the destination configuration independently of provisioning. The first milestone delivers this preview and a comparison against any available destination scan. A later provisioning step can apply the reviewed plan and rescan to verify the result.

## What makes a comparison trustworthy

| Concern | Proposed rule |
| --- | --- |
| Identity | Give each component a stable identity within a scope. Keep version and content digest as attributes so upgrades appear as changes. Distinguish simultaneous installations and keep target-independent capabilities separate from provider instances. |
| Determinism | Sort records and normalize values according to the component class. Store capture time, scan duration and transient usage observations separately from the reproducible content digest. Identical comparable state should produce an empty diff. |
| Coverage | Record collector and taxonomy versions, scope, exclusions and completion status. Distinguish absent, inaccessible, unsupported, excluded and failed observations. Require complete comparable coverage before reporting removal. |
| Evolution | Version the schema and normalization rules. Migrate comparable records for a diff or explain the incompatibility. A newly supported class appears as newly observed until a comparable baseline exists. |
| Privacy | Collect only fields needed by each class. Keep secret values and raw private material out of history. Make content retention and export explicit. A digest alone cannot reconstruct a file. |
| Consistency | Publish a snapshot atomically with its coverage report. If a component changes during collection, retry within a bound or mark it unstable. Keep the last complete baseline available after interrupted or partial scans. |

## Catching up after monitoring stops

Use one comparison engine for full scans and incremental updates. While monitoring is enabled, events identify which components need another observation. On restart, reconcile against the last complete observation for each affected scope. Run a full scan whenever coverage of the gap is uncertain.

For example, a developer pauses monitoring, upgrades Rust, edits shell preferences and removes an editor extension. On restart Eidetic can report all three changes if it can still inspect those classes. If the extension collector fails, show its coverage gap. Once it recovers, compare with the last successful extension inventory to decide whether the extension was removed.

Snapshots establish the net difference between observations. An installation and removal entirely inside the gap can leave no observable difference. Record the gap and avoid assigning exact event times or authors without independent evidence.

## First milestone acceptance tests

- Scan an unchanged fixture twice with different enumeration orders and timestamps. Require identical content digests and an empty component diff.
- Pause monitoring, change one version, add a component, remove another and edit a managed preference. Require the same final inventory and net diff as a fresh full scan. Repeat the scan and require an empty diff.
- Deny access to one collector, then restore access. Require an explicit coverage warning and zero false removals. Confirm the next successful scan detects real removals against the last complete observation.
- Compare two older snapshots after a third scan. Verify their diff is stable and the selected baseline has stayed fixed.
- Compare representative Fedora Kinoite and macOS inventories. Show provider differences, shared capabilities and unsupported classes separately from same-machine drift.
- Compare a laptop and a test VM with the same observed compiler version but different requested versions. Report drift only on the target whose requirement is unmet.
- Clone a workstation configuration into a VM and a container. Verify that an unreviewed local edit stays on the workstation, exclusions are explained, and editing the container leaves the other configurations intact.
- Change a shared baseline. Verify that an independent copy stays fixed, a linked target previews the update, and conflicting overrides remain visible until resolved.

## Decisions for discussion

1. Which component classes should the first scan cover? Start with runtimes, development tools, selected configuration and project manifests on Fedora Kinoite and macOS.
2. Which components should be reproducible from stored content? Start with metadata and digests, plus explicit opt-in for retaining selected configuration content. Define retention and deletion before enabling unattended capture.
3. How should monitoring run? The current project scope excludes a continuous daemon. Start with on-demand scans and restart reconciliation. Decide whether scheduled scans or an optional native event listener should follow, and what detection latency users need.
