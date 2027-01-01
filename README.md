# Eidetic

Eidetic helps developers understand, compare and reproduce development environments across workstations, virtual machines and containers.

**[Read the v.1 candidate PRD](docs/PRD-v0.1.md)** for the proposed system scanner, versioned profiles, history and cross-platform cloning workflow.

## Current implementation

Eidetic incorporates the Universal Development Environment (UDE) project. The command is `eidetic`, and it uses `.eidetic.toml` and `.eidetic/state.json`. A project set up when the command was called `ude` still works; see [names from before the rename](docs/SPECIFICATION.md#33-names-from-before-the-rename). Local saved snapshots and history are available on Linux. Cloning is planned.

- [Eidetic CLI and sync specification](docs/SPECIFICATION.md)
- [Environment history and profile examples](docs/ENVIRONMENT_HISTORY.md)
- [Original Eidetic design brief](docs/EIDETIC_ORIGINAL.md)
- [Original architecture options](SPECIFICATION.md) and [decision log](DECISIONS.md)

### System inventory

`eidetic scan` lists what is installed and configured on a Fedora machine: requested system packages, applications, tools, language runtimes, selected configuration, project manifests and user services. It needs no setup and saves nothing. It shows names and versions, but no file contents. The [specification](docs/SPECIFICATION.md#24-system-inventory-eidetic-scan) lists what it reads and what it does not cover.

```sh
eidetic scan
eidetic scan --include projects --root ~/example-project
eidetic scan --exclude user-services --exclude flatpak/user --format json
```

### Declared profiles and targets

Use a local JSON declaration to inspect exact profile revisions and target assignments:

```sh
eidetic profiles resolve --input intent.json --profile development --revision r2
eidetic profiles target --input intent.json --target laptop --format json
eidetic profiles preview --input intent.json --profile development --base-revision r1 --proposed-revision r2
```

```json
{
  "profiles": [
    {
      "profile_id": "development",
      "revision_id": "r1",
      "entries": [{"key": "compiler", "op": "set", "value": "clang-17"}]
    },
    {
      "profile_id": "development",
      "revision_id": "r2",
      "entries": [{"key": "compiler", "op": "set", "value": "clang-18"}]
    },
    {
      "profile_id": "vm-dev",
      "revision_id": "r1",
      "parent": {"profile_id": "development", "revision_id": "r1"},
      "entries": [{"key": "compiler", "op": "set", "value": "clang-17"}]
    }
  ],
  "targets": [
    {
      "target_id": "laptop",
      "kind": "workstation",
      "assignment": {"profile_id": "development", "revision_id": "r2"},
      "history": [
        {"record_id": "initial", "revision": {"profile_id": "development", "revision_id": "r2"}}
      ]
    },
    {
      "target_id": "dev-vm",
      "kind": "vm",
      "assignment": {"profile_id": "vm-dev", "revision_id": "r1"}
    }
  ]
}
```

A linked revision uses a `parent` reference with the same `profile_id` and `revision_id` fields. A local `set` overrides inherited intent. An `omit` entry carries only a `key` and `op`. Reports include the exact origin of each effective entry. Target kinds are `workstation`, `vm`, `container`, and `other`. A target may have a `label`. History defaults to an empty array and preserves declared order.

The provisional format accepts caller-managed, non-secret identifiers and values with 1 to 64 ASCII letters, digits, periods, dashes, or underscores. The regular input file is limited to 1 MiB. All three commands default to text and accept `--format json`. They read the supplied declaration without collecting observations or recording changes in Eidetic state.

Use the equals form for command-line identifiers that start with a dash, such as `--profile=-team`, `--revision=-r1`, or `--target=-vm`. The same syntax applies to `--base-revision=-r1` and `--proposed-revision=-r2`.

The example preview shows a compiler conflict for `vm-dev/r1` and lists `dev-vm` with its exact assignment path. A valid report exits 0, including when it contains conflicts that require review. A transitive target gets path evidence and a downstream review flag. Preview has no apply action. Equal valid parent pins return an empty child list. Proposals that would introduce a cycle fail with `profiles.preview-cycle`. The combined report limit is 10,000 child entries and target path steps. An oversized report fails with `profiles.preview-too-large` and empty stdout.

### Compare and selectively adopt a setting

Save the JSON above as `intent.json` in a disposable directory. These commands run offline with caller-supplied, non-secret settings.

```sh
eidetic diff revision:development/r1 revision:development/r2 --input intent.json
eidetic diff revision:development/r1 revision:development/r2 --input intent.json --format json
eidetic profiles edit --input intent.json --operation copy --from revision:development/r2 --key compiler --profile development --revision r1 --new-revision r3 --format json
```

The comparison reports one changed value. The edit previews `clang-18` in `development/r3`, lists the conflicting override on the `vm-dev/r1` path, and shows the unchanged assignments for `laptop` and `dev-vm`. Review the report and set the shell variable `token` to the `review_token` from that preview. Then run these commands with a fresh output filename.

```sh
eidetic profiles edit --input intent.json --operation copy --from revision:development/r2 --key compiler --profile development --revision r1 --new-revision r3 --format json --save intent-reviewed.json --confirm "$token"
eidetic profiles resolve --input intent-reviewed.json --profile development --revision r3 --format json
```

The reopened compiler is `clang-18` with origin `development/r3`. The successor file retains both original pins. A stale preview or occupied output filename returns exit 2. Review again after changing an input. The specification covers saved comparisons, exact mappings, and all four edit operations. [Semantic comparisons and selective edits](docs/SPECIFICATION.md#26-semantic-comparisons-and-selective-edits)

An auditable, iterable, and bidirectionally synchronizable AI development environment system. Configures host-wide developer baselines and bootstraps zero-drift, high-assurance repositories across Linux, macOS, and Windows.

---

## 1. Core Architecture: The 2x2 Matrix

Eidetic separates configuration state cleanly across two independent axes:
- **Scope Axis:** **Universal (Machine-Global)** vs. **Project-Specific (Repo-Local)**
- **Actor Axis:** **Agent-Generic (Human & Toolchain Baseline)** vs. **Agent-Specific (AI Agent Adaptations)**

```text
                        AGENT-GENERIC                          AGENT-SPECIFIC
             ┌───────────────────────────────────┬───────────────────────────────────┐
             │ [UG] Universal Generic            │ [UA] Universal Agent-Specific     │
             │ • Dual SSH signing infrastructure │ • ~/.claude/settings.json hooks   │
  UNIVERSAL  │ • ~/.config/git/allowed_signers   │ • ~/.codex/hooks.json formatters  │
  (Host-Wide)│ • Global commit attribution       │ • Canonical AGENTS.md mesh        │
             │ • Gitleaks pre-commit guard       │ • PreToolUse destructive guards   │
             ├───────────────────────────────────┼───────────────────────────────────┤
             │ [PG] Project Generic              │ [PA] Project Agent-Specific       │
             │ • Public-safe root .gitconfig     │ • .agents/AGENTS.md instructions  │
   PROJECT   │ • Chained scripts/hooks/          │ • mise tasks (sync, wt, check)    │
 (Repo-Local)│ • Worktree GIT_* env scrubbing    │ • .planning/.mempalace-stage      │
             │ • Container test parity runner    │ • check-publish-boundary guards   │
             └───────────────────────────────────┴───────────────────────────────────┘
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for detailed architecture and design contracts.

---

## 2. Bidirectional Sync & Drift Reconciliation

Eidetic connects local host environments and project checkouts with the central configuration repository:
- **Downstream Sync (`eidetic sync pull` / `eidetic project init`)**: Idempotently materializes and updates environment baselines.
- **Upstream Sync (`eidetic sync push`)**: Captures local rule/prompt/tool refinements back upstream with automated sanitization:
  - **Conflict Strategy**: Option A (3-way merge with explicit conflict rejection) by default; Option B (Layered `.local` / `.override` layers) for permanent unpushed local adaptations.
  - **Sanitization Gate**: Scrubbing of high-entropy secrets and automatic parameterization of user paths (`{{ user.home }}`).
  - **Semantic Intelligence**: Optional TypeSafe System One (Jev) semantic drift classification and credential screening.

### Exit codes

`eidetic doctor` uses the same exit codes in text and JSON. `eidetic sync status` reports managed-file drift through its exit code. `eidetic scan` exits 0 when it produced a report, even an incomplete one, and 2 when it did not. Read `incomplete` in its JSON report.

| Code | `eidetic doctor` | `eidetic sync status` |
| --- | --- | --- |
| 0 | Checks pass or report informational findings, such as missing optional tools. | Managed files need no action. Local overrides and unmanaged files are informational. |
| 1 | At least one warning needs attention. | At least one managed file has a change, deletion or conflict to review. |
| 2 | A check failed or a critical security invariant was violated. | Status could not complete because of an operational failure, such as invalid sync state. |

`eidetic sync status` previously exited 0 when it reported drift. Scripts that used its exit code now need to handle 1. Use an `if` condition to capture the real code when `set -e` is active.

<!-- eidetic-sync-status-example -->
```sh
set -e

if eidetic sync status; then
    printf '%s\n' 'Sync status is clean.'
else
    result=$?
    case "$result" in
        1) printf '%s\n' 'Sync drift needs attention.' ;;
        2) printf '%s\n' 'Sync status failed.' >&2; exit 2 ;;
        *) exit "$result" ;;
    esac
fi
```

---

## 3. Repository Structure

```text
eidetic/
├── README.md                           # Project mission and roadmap
├── copier.yaml                         # Copier project template configuration
├── docs/
│   ├── ARCHITECTURE.md                 # 2x2 matrix, sync engine, and design contract
│   ├── SPECIFICATION.md                # CLI commands, schemas, and test invariants
│   ├── GLOBAL_MACHINE_BASELINE.md      # Tier 1: Host specification
│   └── PORTABLE_PROJECT_BASELINE.md    # Tier 2: Repository baseline
├── templates/                          # Canonical 2x2 configuration matrix
│   ├── universal/                      # [UG] and [UA] host-level configurations
│   └── projects/                       # [PG] and [PA] repo-level templates
└── template/                           # Copier baseline template tree
```

---

## 4. Project Roadmap

- [x] **Phase 1: 2x2 Matrix & Sync Contract Specification** — Define the four quadrants, bidirectional reconciliation lifecycle, sanitization gate, and TypeSafe judgment integration.
- [x] **Phase 2: Canonical Template Matrix Reorganization** — Align `templates/` into the four-quadrant structure with Minijinja parameterization.
- [x] **Phase 3: Rust CLI Engine (`eidetic`) Scaffolding** — Implement core engine crate with manifest parsing, path resolution, and template renderer.
- [x] **Phase 4: Non-Destructive Auditor (`eidetic doctor`)** — Implement host and project integrity scanner asserting signing keys, hooks, and agent rules mesh.
- [x] **Phase 5: Bidirectional Reconciler (`eidetic sync`)** — Implement 3-way diffing, `.local` overlay handling, secret sanitization, and upstream push with high-assurance negative controls.

## 5. Development: Supply-Chain Scanning

Scanner versions are pinned in `mise.toml`; the dependency policy is `deny.toml`. On a new clone:

```bash
mise trust && mise install && mise run install-hooks
```

- `scripts/hooks/pre-commit` scans staged changes for secrets (gitleaks). It fails if mise or the pinned gitleaks is missing.
- `scripts/hooks/pre-push` runs the full `cargo deny check` (advisories, bans, licenses, sources); any failure blocks the push. An advisory that cannot be fixed yet goes under `[advisories] ignore` in `deny.toml` with a reason. When the advisory database cannot be fetched (offline, outage), the hook checks the cached copy and warns that it may be stale; with no cached copy the push is refused.
- `mise run supply-chain` runs the same check by hand.
- `.github/workflows/supply-chain.yml` runs both scans on every push and pull request, and weekly from the default branch.

## 6. Development: Branching (git flow)

- `develop` is the default branch; work reaches it through pull requests (merge commit or squash). `main` only receives releases, by squash pull request. Feature branches are `feature/<name>`, releases `release/<version>`, hotfixes `hotfix/<version>`, tags `v<version>`.
- Planning state and agent configuration (`.planning/`, `.claude/`, `GEMINI.md`, …) never go on `main`, `develop` or `feature/*`. They live on personal branches: `workspace/<handle>`, `personal/<handle>`, or a planning-bearing `gsd/*` phase branch. `scripts/check-personal-artifacts.sh` enforces this in `scripts/hooks/pre-push` and in `.github/workflows/hygiene.yml`.
- Keep a workspace branch current with `git merge origin/develop`.
- `.gitconfig` holds the shared git-flow names and signing policy. Copy it into your local config once; do not `include` it:

```bash
git config --local gpg.format ssh
git config --local commit.gpgsign true
git config --local tag.gpgsign true
git config --local gitflow.branch.master main
git config --local gitflow.branch.develop develop
git config --local gitflow.prefix.feature feature/
git config --local gitflow.prefix.release release/
git config --local gitflow.prefix.hotfix hotfix/
git config --local gitflow.prefix.support support/
git config --local gitflow.prefix.versiontag v
```
