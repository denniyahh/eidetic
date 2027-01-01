# Eidetic — Functional & CLI Specification

This specification formalizes the data models, directory hierarchy, CLI interface, and verification contracts for the Eidetic engine (`eidetic`).

---

## 1. Directory Layout & 2x2 Matrix Structure

The central configuration store organizes templates and configurations into the four quadrants:

```text
eidetic/
├── docs/
│   ├── ARCHITECTURE.md                  # Design principles, 2x2 matrix, sync contracts
│   ├── SPECIFICATION.md                 # CLI commands, state schemas, and contracts
│   ├── GLOBAL_MACHINE_BASELINE.md       # Tier 1 detailed host specification
│   └── PORTABLE_PROJECT_BASELINE.md     # Tier 2 detailed repo specification
├── templates/
│   ├── universal/
│   │   ├── generic/                     # [UG] Machine-global, tool-agnostic
│   │   │   ├── allowed_signers.jinja    # Host SSH allowed signers mapping
│   │   │   ├── gitconfig.global.jinja   # Global ~/.gitconfig
│   │   │   └── security/
│   │   │       └── gitleaks.toml        # Global baseline gitleaks configuration
│   │   └── agents/                      # [UA] Machine-global, agent-tailored
│   │       ├── claude/
│   │       │   ├── settings.json.jinja  # PreToolUse guards & PostToolUse formatters
│   │       │   └── rules/               # Modular ~/.claude/rules/*.md
│   │       ├── codex/
│   │       │   └── hooks.json.jinja     # Codex hooks config
│   │       └── antigravity/
│   │           └── rules/               # Global antigravity agent directives
│   └── projects/
│       ├── generic/                     # [PG] Repo-local, tool-agnostic
│       │   ├── gitconfig.repo           # Tracked .gitconfig include (git flow + ssh sign)
│       │   ├── gitignore.repo           # High-assurance gitignore
│       │   ├── hooks/                   # scripts/hooks/ chained hook suite
│       │   │   ├── commit-msg           # Conventional commits validator
│       │   │   ├── pre-commit           # Protected branch guard + global chaining
│       │   │   └── pre-push             # Worktree environment scrubber & parity
│       │   └── container/
│       │       └── check-in-container.sh# Podman/Docker hermetic verification runner
│       └── agents/                      # [PA] Repo-local, agent-tailored
│           ├── agents.md.jinja          # .agents/AGENTS.md project instructions
│           ├── mise.toml.jinja          # Project workflow tasks (sync, wt, check)
│           ├── mempalace.yaml.jinja     # Local .planning/.mempalace-stage setup
│           └── scratch/                 # Project operational helper scripts
│               ├── sync-personal-env.sh # Worktree <-> personal workspace reconciler
│               ├── new-worktree.sh      # Capability-injected task worktree creator
│               └── check-publish-boundary.sh # Upstream open-source PR boundary guard
└── src/                                 # Rust Eidetic CLI engine (engine, doctor, sync)
```

---

## 2. CLI Command Interface

The `eidetic` CLI provides deterministic lifecycle operations across host and repositories:

### 2.1. Environment Auditing: `eidetic doctor`
Inspects host machine and target repository against the specification without mutating files.

```bash
eidetic doctor [--host] [--repo <path>] [--format text|json]
```

- **Host Assertions:**
  - Evaluates dual SSH key presence (`maintainer` vs `agent` signing keys).
  - Asserts `~/.config/git/allowed_signers` contains authorized signing fingerprints.
  - Asserts global Git config has `gpg.format = ssh`, `commit.gpgsign = true`.
  - Asserts canonical agent rules mesh (`~/.config/agents/AGENTS.md` symlinks).
  - Verifies presence of core toolchains (`cargo`, `zig`, `mise`, `gitleaks`, `podman`/`docker`).
- **Repo Assertions:**
  - Asserts local `.git/config` includes the root `.gitconfig`.
  - Asserts `core.hooksPath` points to `scripts/hooks`.
  - Verifies executable bit `100755` on tracked hooks in git index.
- **Exit Code Contract:**
  - `0`: All required assertions pass.
  - `1`: One or more drift warnings or missing non-critical items.
  - `2`: Critical security invariant failed (e.g. unencrypted private key, missing allowed signers, unsigned commits enabled).

### 2.2. Project Initialization: `eidetic project init`
Drops in the Tier 2 project baseline (`PG` + `PA`) into any new or existing repository.

```bash
eidetic project init [path] --type <rust|node|polyglot> [--mempalace] [--graphify]
```

- Generates tracked `.gitconfig`, `.gitignore`, and chained `scripts/hooks/`.
- Registers hooks with `git update-index --chmod=+x` ensuring portability across `core.fileMode=false`.
- Configures `mise.toml` with project tasks (`sync:env`, `start:wt`, `check`).
- Configures publish boundary guards preventing personal workflow leaks to upstream open-source repositories.
- A file init keeps over the shared template (a committed file it does not overwrite, or an
  existing uncommitted `.gitignore`, whether or not `gitignore.repo` exists) is recorded in
  `.eidetic/state.json` `project_overrides` as a project-only override (§3.2) only when its bytes
  differ from what init would have written (line endings ignored) or it has no shared
  template. A kept file equal to the render is not an override and stays publishable.
- Re-running init clears the mark of a recorded file that matches the render again (line
  endings ignored) and prints `<file>: matches the shared template again; no longer a
  project-only override`.

### 2.3. Bidirectional Sync: `eidetic sync`
Coordinates reconciliation between local files and the central configuration store.

#### `eidetic sync status`
Compares local configuration files against upstream templates and reports drift.
- Categorizes each file: `In Sync`, `Locally Modified`, `Upstream Updated`, `Conflicted`, `Overridden (.local)`.
- A project-only override (§3.2) that differs from the shared template is reported as
  `Locally Modified (project-only override, not published)` or, when the file is absent,
  `Deleted locally (project-only override, deletion not published)`, never as ready to push.
  Two route lines follow it, the shared template first:
  `to take the shared template: eidetic sync resolve <file> --take-template` and
  `to publish your version over it: eidetic sync resolve <file> --publish` (for a deleted file,
  `to restore it from the shared template: ...` and
  `to delete the shared template as well: ...`).
- A project-only override that differs from the shared template still counts as drift:
  `eidetic sync status` exits 1 while it differs.

#### `eidetic sync pull`
Pulls updates from central configuration store into the target environment.
- Applies clean 3-way updates.
- If conflicts exist, leaves local file untouched and writes `.conflict` report for operator decision.
- Preserves all `.local` and `.override` layer customizations.
- Merges upstream template changes into a project-only override (§3.2) like any recorded
  file: an unedited override follows the template, and an edited one is merged or gets a
  `.conflict` sidecar. A pull that leaves a marked file equal to the shared render clears its
  mark and prints `<file>: matches the shared template again; no longer a project-only
  override`.
- In a fresh clone whose committed file is an older render, init records the current render
  as the ancestor, so that clone's pull reads the file as locally modified and changes
  nothing. `eidetic sync resolve <file> --take-template` is the route for that clone. It is also
  the way to restore a locally deleted managed file, which pull never restores; pull's
  advice for a deleted project-only override reads `deleted locally — a project-only
  override, deletion not published`, followed by the two route lines, the shared template
  first.

#### `eidetic sync push`
Pushes refined local templates, prompts, or scripts back to the central repository.
- **Gate 1:** Checks path against `publish-boundary` rules.
- **Gate 2:** Runs Secret Sanitizer (rejects API keys and private keys).
- **Gate 3:** Runs Path Parameterizer (converts absolute paths to `{{ user.home }}`).
- **Gate 4 (Optional):** Evaluates semantic drift via TypeSafe Jev if configured. A
  project-only override is never sent to TypeSafe and never stops the push: push prints
  `TypeSafe check not needed: .agents/AGENTS.md is a project-only override; push never
  publishes it`. When `.eidetic/state.json` cannot be read, nothing is sent either
  (`TypeSafe check skipped: could not read .eidetic/state.json: <error>`, or the state's old
  name when that is in use, §3.3).
- Pushes verified diff or creates upstream PR.
- Never publishes a project-only override (§3.2). Each one is skipped with
  `<file>: project-only override, not published`, followed by two route lines, the shared
  template first:

  ```text
    ! <file>: project-only override, not published
        to take the shared template: eidetic sync resolve <file> --take-template
        to publish your version over it: eidetic sync resolve <file> --publish
  ```

  For a file absent locally the routes read `to restore it from the shared template: eidetic sync
  resolve <file> --take-template` and `to delete the shared template as well: eidetic sync resolve
  <file> --publish`. The remaining files are published, and the push exits 1. This holds
  whether or not the shared template exists, so push never creates a template from a marked
  file.

#### `eidetic sync resolve`
Resolves an open conflict, or moves one managed file into or out of the project-only override
state (§3.2).

```bash
eidetic sync resolve <file> [--project-only | --publish | --take-template]
```

- Without a flag it resolves an open conflict with the file's current local state and removes
  the `.conflict` sidecar. It is offline.
- `--project-only` marks a tracked managed file as a project-only override: push never
  publishes it. For a file with no local change it says that the next `eidetic sync pull` clears
  the mark, and so does a re-run of `eidetic init` while the file matches the shared template.
- `--publish` removes the mark, so the next push publishes your local version over the shared
  template. In a clone holding an older render this replaces the team's newer template with
  the older one; `--take-template` is the route for that clone.
- `--take-template` replaces the file with the current shared render (the bytes pull would
  write), saving differing local bytes to `<file>.eidetic-<stamp>.bak` first, records the render
  as the ancestor and clears the mark. A locally deleted file is restored.
- The flags are mutually exclusive. `--project-only` and `--publish` are offline and
  idempotent: a repeated mark or unmark writes nothing. `--take-template` reads the shared
  templates as `eidetic sync status` does.
- `--project-only` and `--publish` leave an open conflict open and say so; `--take-template`
  refuses a file with an open conflict.
- All three exit 2, writing nothing, for an unsafe or unmanaged path or a project without
  a state file (§3.2, or its old name in §3.3). `--project-only` and `--take-template` also refuse a managed file with
  no state record (`<file> is not tracked; run eidetic init or eidetic sync pull first`), and
  `--take-template` refuses a file with no shared template, a symlinked file or parent
  directory, a template that fails to render and an unreachable template store.

### 2.4. System Inventory: `eidetic scan`
Lists what is installed and configured on a Fedora machine, as the current user and without setup. The report goes to stdout. The scan saves, sends and schedules nothing.

```bash
eidetic scan [--include <name[/scope]>]... [--exclude <name[/scope]>]... [--root <path>]... [--format text|json]
```

- `--include` scans only the named collectors, or one scope of a collector. Without it, all of them run.
- `--exclude` leaves out a collector or one of its scopes. It wins over `--include`.
- `--root` looks for projects below this directory and not below the current one.
- An unknown name is an error. A pair that does not run stays in the report as `excluded`.

#### Collectors
All collectors run at the same time. Each has its own time limit, and a failure affects only its own rows.

| Name | Scope | Evidence source | Time limit | What it reports |
| --- | --- | --- | --- | --- |
| `rpm-ostree` | system | rpm-ostree status | 20 s | Packages that the user asked to layer, install from a file, replace in the base image or remove from it, for the booted deployment. `rpm -q` adds the versions. |
| `flatpak` | system | flatpak list | 10 s | Applications in the system installation |
| `flatpak` | user | flatpak list | 10 s | Applications in the user installation |
| `homebrew` | system | homebrew install receipts | 10 s | Formulae and casks |
| `rustup` | user | rustup toolchain directories | 10 s | Toolchains. The `rustc` inside each one states its version. A linked toolchain is listed without one. |
| `mise` | user | mise install directories | 5 s | Tools and language runtimes |
| `python` | system | python3 --version | 5 s | The first `python3` on `PATH` outside home directories and the Homebrew prefix |
| `node` | system | node --version | 5 s | The first `node` on `PATH` outside home directories and the Homebrew prefix |
| `user-services` | user | systemctl list-unit-files | 15 s | Service, timer, path and socket units of the user manager, without transient units |
| `config` | user | path metadata | 5 s | Whether each configuration path below exists, and its kind |
| `directories` | user | path metadata | 5 s | Whether each directory below exists, and its kind |
| `projects` | project | manifest file names | 10 s | Manifest files below the roots |

A scan never runs `brew`, `mise`, `rustup` or their shims, because they can write to disk, install software or run configuration. The other tools are looked up on `PATH` outside the home directory and the Homebrew prefix. Programs below `/home`, `/var/home` and `/root` are always refused, also when `HOME` or `HOMEBREW_PREFIX` points elsewhere. The same holds for programs below `MISE_DATA_DIR`, `RUSTUP_HOME` and `XDG_DATA_HOME`. The tools run without a shell, with fixed arguments and only the environment values they need. A scan does not ask for a password. `flatpak` gets a temporary cache directory, which is removed after the call.

**Broken links:** when a directory is reached through a link to nothing, its target may be on a disk that is not mounted. Nothing behind it is reported as absent, and the row is `failed` or `partial` with `items-unreadable`. When the home directory itself is behind such a link, the reason is `home-unknown`.

**Links of Homebrew and mise:** a link to another visible directory of the same directory is an alias, such as `latest` or the old name of a renamed formula, and is skipped, also when that entry was removed. Any other link is not listed either, but it makes the row `partial` with `items-unreadable`. If it stands for a version, the versions of that item are unknown.

**Configuration paths:** `~/.bashrc`, `~/.bash_profile`, `~/.zshrc`, `~/.profile`, `~/.config/fish/config.fish`, `~/.gitconfig`, `~/.config/git/config`, `~/.config/mise/config.toml`, `~/.cargo/config.toml`, `~/.config/starship.toml`, `~/.tmux.conf`, `~/.config/nvim`, `~/.config/Code/User/settings.json`.

**Directories:** `~/.config`, `~/.local/bin`, `~/bin`, `~/.local/share/applications`, `~/.config/systemd/user`, `~/.local/share/chezmoi`, `~/.cargo`, `~/.rustup`, `~/.local/share/mise`.

**Manifests:** `Cargo.toml`, `package.json`, `pyproject.toml`, `go.mod`, `mise.toml`, `.tool-versions`, `rust-toolchain.toml`, `Gemfile`, `pom.xml`, `build.gradle`, `build.gradle.kts`, `CMakeLists.txt`, `Dockerfile`, `Containerfile`, `compose.yaml`, `docker-compose.yml`, `flake.nix`. The search does not enter `.git`, `node_modules`, `target`, `vendor` or `.venv`.

#### Limits
- **Time:** the limits in the table. `rpm-ostree` and `rpm` get at most 10 s per call, and each version command at most 5 s. The scan gives up on a collector 3 s after its limit, so it waits at most 23 s for all of them. The values of `--root` are checked before that, for at most 5 s. If they do not answer in time, the scan goes on, and `projects` tries them again within its own limit.
- **Output:** 4 MiB of stdout and 64 KiB of stderr per tool. More than that fails the collector, or leaves a version unknown.
- **Files:** Up to 1 MiB in a Homebrew receipt read and 2 MiB across at most two attempts for the same receipt in a scan. Both attempts share Homebrew's original time limit. When a read changes during collection, Homebrew retries within the remaining time and bytes. An unresolved change makes the scope partial and retains its previous complete observation. The scan itself opens no other file.
- **Entries:** 20,000 per directory, and 20,000 below all project roots together. When a directory has more, it is not defined which ones are kept, so the items and the digest can differ between scans.
- **Depth:** 4 levels below a project root. A manifest in the root itself is at level 1.
- **Names:** 255 bytes, and 1,024 bytes for a project path.

#### Coverage
Every collector and scope has a coverage row with one status:

| Status | Meaning |
| --- | --- |
| `complete` | The source was read in full, apart from the gaps listed below. Only here does a missing item mean that it is absent. |
| `partial` | The items are real, but some may be missing or lack a value. |
| `failed` | The source could not be read. No item is listed. |
| `unsupported` | The tool or its directory is not on this machine, or the scan does not use it. The reason is `provider-missing`. |
| `excluded` | It did not run because of `--include` or `--exclude`. |

A row that is not `complete` has at least one reason:

| Reason | Meaning |
| --- | --- |
| `provider-missing` | The tool or its directory does not exist, the tool is only in a place where the scan refuses it, or the system does not use it |
| `access-denied` | Permission was denied for the source or for one of its directories |
| `timed-out` | The time limit was reached |
| `provider-error` | The tool did not start or ended with an error |
| `provider-unreachable` | The user service manager did not answer |
| `output-limit` | The tool wrote more than the limit |
| `malformed-output` | The output did not have the expected form |
| `items-unreadable` | A directory, entry, receipt or package string could not be read, or `rpm-ostree` names a change that is not listed |
| `identifier-withheld` | An item was left out because its name is unsafe to print |
| `value-withheld` | A version, origin or state was left out because it is unsafe to print |
| `instance-withheld` | The names of unit instances were left out |
| `duplicate-identity` | Two items had the same identity and different facts, and one was kept |
| `limit-reached` | There were more entries than the limit |
| `count-mismatch` | `flatpak list` and the installation directory disagree |
| `version-unavailable` | A version could not be determined |
| `extra-installations` | More system Flatpak installations are configured. They are not scanned. |
| `root-too-broad` | A project root is the home directory or contains it. It is not searched. |
| `home-unknown` | The home directory is not known or does not exist |
| `unstable-observation` | The observation source changed during collection, so this scope cannot establish absence |
| `collector-error` | The collector itself failed |
| `excluded-by-request` | `--exclude` names it |
| `not-selected` | `--include` does not name it |

#### Output
Text and JSON show the same result. The second line of the text report says `Complete` or `Incomplete` and counts the rows per status. The partial and failed rows with their reasons come next, then the digest, all coverage rows, and one row for each item with its state:

```text
Eidetic scan (schema 1, provisional)
Complete: 1 complete, 0 partial, 0 unsupported, 11 excluded, 0 failed
Digest: <64 hexadecimal digits>

Coverage
  projects project complete, 1 items, source manifest file names
  ...

Items (1)
  projects project projects ~/example-project/Cargo.toml: manifest Cargo.toml
```

The JSON report is one line with these keys:

- `schema_revision`, `stability` and `contract`: the versions of the format.
- `captured_at`: the start of the scan in seconds since the Unix epoch.
- `incomplete`: true when a row is `partial` or `failed`. Unsupported and excluded rows do not count.
- `digest`: SHA-256 of the items. It does not cover the time or the coverage, so compare digests only between scans with the same coverage.
- `summary`: the totals `items` and `withheld`, and the number of rows for each status.
- `coverage`: one object per row with `collector`, `scope`, `source`, `status`, `reasons`, `items`, `withheld` and `exclude`, the flag that leaves it out.
- `items`: one object per item with `collector`, `scope`, `source`, `class`, `name`, `slot` and `state`. The slot tells apart items with the same name, for example by architecture and branch. An unclassified item also has `exclude`.

The scan report format is provisional. An item counts as requested by the user only when its provider says so.

#### Exit Code Contract
- `0`: A report was produced, even if some or all of its coverage failed.
- `2`: The input was invalid or there is no usable report. A wrong root prints `scan.invalid-root`.

Automation should use `--format json` and read `incomplete` and `coverage`. The exit code does not show whether the scan is complete.

#### Privacy
- The report has no file contents, environment values, unit command lines, absolute home paths, link targets, host name or error text from a tool.
- Paths below the home directory start with `~/`. Project paths elsewhere start with `<root-1>`, `<root-2>` and so on. Folder names below a root are shown.
- A unit instance is reported only as its template, such as `example@.service`, because its name can hold a path or an account. Desktop autostart entries keep their names.
- A name with unusual characters, or one that looks like a secret, is left out and counted as withheld.

#### What a scan does not cover
- **Edited preferences:** only the presence and kind of a configuration path are recorded, so a changed setting is not detected.
- **Other runtime managers:** interpreters managed by nvm, fnm, Volta, asdf, pyenv and uv are not reported.
- **Other systems:** system units and macOS are not covered.
- **Requested names that are no package:** a request can name something that a package provides. `rpm` does not know a version for such a name, so it is listed with an unknown version and the row stays `complete`.
- **rpm-ostree modules:** requested modules are not listed. If there are any, the row is `partial` with `items-unreadable`. The same holds for base packages replaced from a repository when no request explains them.
- **Extra Flatpak installations:** they are only flagged, with `extra-installations`.
- **Flatpak without a repository:** if an installation has applications on disk but no `repo` directory, `flatpak` is not run, because it could create one. The applications are not listed and the row is `partial` with `count-mismatch`.
- **Unit instances:** if `systemctl` lists a unit file for an instance, `user-services` is `partial` with both `identifier-withheld` and `instance-withheld`. A running instance without a unit file of its own is not listed.
- **Project search:** directories on another file system and everything below level 4 are skipped without a coverage reason. Links are not followed.
- **Root labels:** they depend on the roots passed, so compare only scans with the same roots. A root inside the home directory also takes a number, although its paths start with `~/`. The first visible label can therefore be `<root-2>`.

---

### 2.5. Local Snapshot History

On Linux, `eidetic scan --save` explicitly saves a screened capture to `eidetic/history` in the per-user state directory. Eidetic uses an absolute `XDG_STATE_HOME` or the default `~/.local/state`. Use a local Linux filesystem with file locking, atomic rename, and file and directory sync. An ordinary scan prints its report without opening or initializing history. History stays local and can contain screened names and relative labels. It excludes file contents, raw absolute paths, profile contents, and provider diagnostics.

`--profile-input FILE` and `--target ID` must appear together on a save. The declaration supplies the exact profile and revision assigned to the selected target at capture time. Later edits to the declaration do not change the stored pin. A save without the pair records `local-unassigned`. Invalid inputs produce `history.invalid-profile-options` or `history.invalid-profile-pin`.

```sh
eidetic scan --save --profile-input profiles.json --target workstation --baseline before-change
eidetic history list --format json
eidetic history baseline archive id:0123456789abcdefghijklmN
eidetic history compare baseline:before-change id:0123456789abcdefghijklmN --format json
```

Use the ID returned by a save or list in place of the example ID. IDs contain 24 ASCII letters or digits. Each save gets a distinct ID and a sequence number, even when its item digest matches an earlier save. The digest describes canonical items and does not include the profile pin, coverage, or source population.

#### Naming and reports

`eidetic scan --save --baseline NAME` publishes the capture and name in one update. Use `eidetic history baseline NAME id:SNAPSHOT_ID` to name an existing capture, including a partial capture. A name starts with an ASCII letter or digit and may contain up to 64 ASCII letters, digits, periods, underscores, or dashes. It must pass the history sanitizer. A collision returns `history.baseline-exists` and preserves the original name.

Text is the default format for scans, listings, and comparisons. Text save output prints the reference and sequence above the scan report. JSON has `schema_revision`, `saved` with `id`, `reference` and `sequence`, and `report` with the scan report. Listing an absent store returns an empty list without creating it or taking a lock. Lists show captures in sequence order and baselines in name order. In JSON, each capture has its ID, reference, sequence, capture time, target pin, digest, and coverage summary. The `baselines` array gives each name, its `baseline:NAME` reference and its capture ID.

`history compare` accepts either `id:SNAPSHOT_ID` or `baseline:NAME` on each side. It opens retained evidence and can run after the providers, original project roots, or profile declaration are gone. Text and JSON show the resolved capture IDs and pins, both sides' scope status and reasons, and item changes. JSON has `before`, `after`, `coverage`, and `changes`. An invalid selector, missing ID, or missing name returns `history.invalid-selector`, `history.unknown-id`, or `history.unknown-baseline`.

#### Complete scopes and differences

Each capture retains its actual per-scope coverage. The `last_complete` list gives the capture reference, target, collector, and scope of the newest complete observation for each proven source population. A complete empty scope can advance its reference. A partial, failed, or unproven observation preserves the earlier reference for that population. A healthy scope can advance even when another is incomplete. Source identity and topology matching use private metadata. Project references require compatible roots, their relationships, and their label mapping. For roots under home or nested within another selected root, new captures use screened relative labels and the identities of their containing directories. An unrelated edit to a containing directory between scans does not split that population. An older capture can retain timestamp-based evidence, and a capture without a label witness has unproven label coverage. Provider references require compatible source directories or selected executables. Equal item digests or root labels alone are insufficient.

Comparison reports a gap when observations cannot establish comparable coverage. Reasons include `missing-scope`, `different-target`, `unproven-population`, `different-population`, and `incomplete-coverage`. A missing item supports a removal only when the matching later scope is complete. When the scopes match and an item is absent from incomplete coverage, the comparison reports uncertainty. A known field can change while another field remains unavailable.

Collectors retry detected source or receipt changes within the original time, entry, command, and read limits where that evidence supports a retry. Each supported retry is bounded to one additional attempt, and receipts share their original byte allowance across retries and later visits during the scan. Unresolved instability reports `unstable-observation` with partial or failed coverage. See the scan limits above for the per-collector budgets.

#### Storage bounds and exits

The catalog is limited to 8 MiB, 10,000 captures, and 10,000 baseline names. Each snapshot body is limited to 64 MiB. Eidetic checks catalog and snapshot sizes, versions, ownership, and private modes before using them. Files and directories under the history store use modes `0600` and `0700`, respectively. The existing `eidetic` parent must belong to the current user, be a real directory, and disallow group and other writes. A save validates its roots before initializing history. A writer takes a stable lock and syncs staged data before replacing the catalog. The replacement publishes the snapshot and updated references together. Readers open a single checked generation and resolve both comparison selectors against it.

A successful command exits 0. A save with partial coverage can succeed, so read its coverage summary to tell which scopes are incomplete. History operation failures exit 2 and use fixed diagnostics such as `history.unsupported`, `history.invalid`, `history.incompatible`, `history.unavailable`, `history.limit`, or `history.busy`. A problem after catalog replacement can return `history.uncertain-commit id:SNAPSHOT_ID` when directory sync fails. After an uncertain save, check that exact capture ID with `eidetic history list` before retrying. After an uncertain standalone baseline command, use `eidetic history list` to check that the requested baseline name maps to that exact capture ID. The capture already existed before the naming operation. An output failure after saving can return `history.saved-output-error id:SNAPSHOT_ID`.

### 2.6. Semantic comparisons and selective edits

`eidetic diff BEFORE AFTER` compares exact declarations or saved evidence offline. The four forms are:

| Comparison | Before and after | Evidence |
| --- | --- | --- |
| Revisions | `revision:PROFILE/REVISION revision:PROFILE/REVISION` | `--input FILE` resolves both revisions and their origins. |
| Target assignments | `target:ID target:ID` | `--input FILE` resolves current assignments. On either side, `target:ID@PROFILE/REVISION` additionally requires the stated pin or returns `diff.pin-mismatch`. |
| Saved observations | `id:SNAPSHOT_ID baseline:NAME` | Each side accepts either saved selector. The checked history reader resolves both to capture IDs. `--input FILE` optionally supplies their declared intent. |
| Saved observation and desired intent | `baseline:NAME desired` or `id:SNAPSHOT_ID revision:PROFILE/REVISION` | `desired` uses the exact capture pin. An explicit revision after the saved selector adds a hypothetical explanation and requires `--input FILE`. |

Profile, revision, target and declaration-setting tokens use 1–64 ASCII letters, digits, periods, dashes or underscores. Use equals-form flags for dash-prefixed IDs, for example `--profile=-team`, `--revision=-r1`, `--new-revision=-r2`, `--target=-vm` or `--setting=-compiler`. In a positional selector the prefix is part of the argument, as in `revision:-team/-r1`. Use the history ID and baseline grammar above for saved selectors. Saved comparisons, observed copy and mapping-backed edits are available on Linux. Declaration-only comparisons and edits work without a history store.

An exact historical pin identifies a revision, and the caller supplies its contents with `--input`. The report labels a matching revision `supplied-declaration`. A reused ID alone cannot authenticate past contents. An unassigned capture, absent declaration or missing historical revision yields `historical-intent-unavailable` and leaves retained facts available. A hypothetical revision is labeled separately and does not change the capture, its pin or its historical explanation.

#### Report evidence and filters

Text is the default. `--format json` returns `schema_revision: 1`, resolved before and after references, screened values, rows, coverage, gaps, verdict counts and reason counts. Text and JSON use the same screened result and counts. Declaration rows carry `equal`, `value-changed`, `provenance-changed` or `unknown`, with safe origin and provenance for present, inherited, overridden and omitted settings. Saved reports keep factual verdicts (`equal`, `changed`, `added`, `removed`, `unknown`, `unaligned`) apart from intent verdicts (`intentional`, `drift`, `omitted`, `provisional-substitution`, `unmanaged-addition`, `unknown`). The `intent` object carries explanation sources, reason codes and dependency evidence. For example, `matches-declared-value` supports intentional intent, `contradicts-declared-value` supports drift, and `alternative-correspondence` requires an explicit matching edge. `mapping-ambiguous` and `observation-unavailable` describe unknown explanations.

An addition or removal inferred from absence needs comparable populations and complete relevant coverage on the absent side. Across targets, the report can retain known values while marking alignment gaps such as `different-target`, `different-population`, `unproven-population` and `incomplete-coverage`. Screened or ambiguous fields may be withheld. When checking desired intent, fixed paths need a recorded absence and missing project paths stay unknown. Use `--setting` with a declaration key or quote the complete `observed:…` setting string emitted in a saved report. That string includes the observed target, collector, scope, class, name, slot and field, with declared target identity where applicable. `--reason CODE` matches an exact factual reason or either side's explanation reason. Filtering recomputes row and reason counts while preserving relevant gaps and coverage. Use non-secret inputs and names. Screening withholds unsafe values and identities from reports and adoption, and fixed diagnostics avoid echoing rejected text. Retained and published files still contain reviewed evidence or declarations and should be kept private.

#### Mapping evidence

Supply optional `--mapping mapping.json` on a saved comparison or a Linux edit. Mapping revision 1 accepts a regular JSON object up to 1 MiB, with up to 4,096 edges across `fields`, `alternatives`, `unmanaged` and `dependencies`. Each array is optional and defaults to empty. Use named members with no duplicates or unknown fields. Observation edges bind a checked, bare capture ID, its exact retained target object and the revision being explained. An observed identity names one exact field and includes `slot` explicitly, using `null` when there is no slot. A `fields` edge binds a declaration key to that identity. An `alternatives` edge supplies explicit correspondence between two distinct identities. An `unmanaged` edge supplies management status, with `true` required to explain an unmanaged addition. A dependency `from` endpoint requires the `to` endpoint. Both name exact revision and key pairs in the supplied declaration. Missing, stale or competing edges give no basis to infer intent from a similar name.

A mapping can refer to several captures. A screened-out opaque ID must appear in the checked local catalog before the mapping can be used for editing. A missing provider can justify a substitution or rule out a competing provider only if its identity belongs to a completely observed population. Excluded, partial and unsupported scopes leave the choice unresolved.

Dependencies must be acyclic. If dependency evaluation for a side exceeds 10,000 work units, its dependency evidence is unknown and the factual comparison remains available. Editing rejects cyclic and over-budget mappings.

For this complete example, use a saved capture of a `workstation` assigned to `base/r1`. Supply `intent.json` with `compiler` set to `1.25.1` and `runtime` set to `enabled` in `base/r1`. The capture contains the Mise `go` observation and the Homebrew `example-tool@1.2` observation. Replace each `CAPTURE_ID` with the 24-character `saved.id` from `eidetic scan --save --profile-input intent.json --target workstation --format json`, then compare with `eidetic diff "id:$capture_id" desired --input intent.json --mapping mapping.json --format json` after setting `capture_id` to that ID.

```json
{
  "schema_revision": 1,
  "fields": [{
    "capture_id": "CAPTURE_ID",
    "target": {"kind": "declared", "target_id": "workstation", "profile_id": "base", "revision_id": "r1"},
    "revision": {"profile_id": "base", "revision_id": "r1"},
    "key": "compiler",
    "observed": {"target": "this-machine", "collector": "rustup", "scope": "user", "class": "language-runtimes", "name": "go", "slot": null, "field": "versions"}
  }],
  "alternatives": [{
    "capture_id": "CAPTURE_ID",
    "target": {"kind": "declared", "target_id": "workstation", "profile_id": "base", "revision_id": "r1"},
    "revision": {"profile_id": "base", "revision_id": "r1"},
    "key": "compiler",
    "expected": {"target": "this-machine", "collector": "rustup", "scope": "user", "class": "language-runtimes", "name": "go", "slot": null, "field": "versions"},
    "alternative": {"target": "this-machine", "collector": "mise", "scope": "user", "class": "language-runtimes", "name": "go", "slot": null, "field": "versions"}
  }],
  "unmanaged": [{
    "capture_id": "CAPTURE_ID",
    "target": {"kind": "declared", "target_id": "workstation", "profile_id": "base", "revision_id": "r1"},
    "revision": {"profile_id": "base", "revision_id": "r1"},
    "observed": {"target": "this-machine", "collector": "homebrew", "scope": "system", "class": "development-tools", "name": "example-tool@1.2", "slot": null, "field": "versions"},
    "unmanaged": true
  }],
  "dependencies": [{
    "from": {"revision": {"profile_id": "base", "revision_id": "r1"}, "key": "compiler"},
    "to": {"revision": {"profile_id": "base", "revision_id": "r1"}, "key": "runtime"}
  }]
}
```

#### Edit, review and publish

These previews use the declaration in the README. `copy` uses one safe, explicit value from a revision. `promote` uses a descendant's local value and requires the destination to be its strict ancestor. `revert` drops a local entry so inheritance applies again. `omit` writes an explicit tombstone that suppresses inherited intent. On Linux, `copy --from id:SNAPSHOT_ID` and `copy --from baseline:NAME` use one uniquely mapped safe scalar from the exact saved capture. A provisional alternative or ambiguous field cannot be copied as explicit intent.

```sh
eidetic profiles edit --input intent.json --operation copy --from revision:development/r2 --key compiler --profile development --revision r1 --new-revision r3
eidetic profiles edit --input intent.json --operation promote --from revision:vm-dev/r1 --key compiler --profile development --revision r1 --new-revision r3
eidetic profiles edit --input intent.json --operation revert --key compiler --profile vm-dev --revision r1 --new-revision r2
eidetic profiles edit --input intent.json --operation omit --key compiler --profile vm-dev --revision r1 --new-revision r2
```

The preview shows the exact source, destination, fresh successor, parent, selected local and effective values and origins, and existing assignments. It lists conflict paths and hypothetical impact on direct targets, linked descendants and their targets. A conflict has no candidate on that path. Independent copies keep their own pins. With valid dependency edges, requirements or dependents can be `known`. Missing directions are `unknown`. Declarations and the resulting file are limited to 1 MiB. The shared 10,000-unit edit budget covers evaluation work, including entry scans, dependency evidence and path steps. Invalid ancestry, unsafe adoption or exceeded bounds return an error with no candidate output.

Preview is the default and writes nothing. Review the text or `--format json` preview and copy its `review_token` into `token`. Repeat the same proposal with both publication flags, then reopen the fresh file. The full copy example in the README resolves the compiler back to `clang-18` in `development/r3`.

```sh
eidetic profiles edit --input intent.json --operation copy --from revision:development/r2 --key compiler --profile development --revision r1 --new-revision r3 --save intent-reviewed.json --confirm "$token"
eidetic profiles resolve --input intent-reviewed.json --profile development --revision r3 --format json
```

Save stages the exact successor bytes privately in the destination directory and rechecks the token, inputs and staged bytes before exclusive installation. This is a recheck of observed inputs, without locking external declarations, mappings or retained history through installation. Use a fresh filename in an existing real directory. Every parent component must be a real directory. If a system alias such as /home is a symlink, use the resolved path or change into the destination directory and supply a relative filename. An occupied destination, including a link or the input file, is refused. The saved declaration adds one revision and preserves unrelated local entries, parents, old revisions, source, assignments and declared assignment histories. Retained observations and host settings are unaffected. The published JSON has `status: published` and `recheck: after-staging-before-installation`.

Both commands exit 0 for a report, including a preview with conflicts or unknowns. A successful save also exits 0. Invalid selectors, argument pairs, unavailable input, unsafe values, stale reviews and occupied destinations exit 2. Examples include `diff.invalid-selector`, `profiles.edit.stale-review` and `profiles.edit.destination-occupied`. If save returns `profiles.edit.published-directory-sync-error`, `profiles.edit.published-output-error` or `profiles.edit.published-output-flush-error` with exit 2, installation already occurred. Inspect and reopen the destination before considering a retry.


---

## 3. Configuration & State Schema

### 3.1. Manifest Schema (`.eidetic.toml`)
Placed at root of projects or host `~/.config/eidetic/config.toml`:

```toml
[environment]
version = "1.0.0"
profile = "fedora-kinoite"

[matrix.universal]
generic = true
agents = ["claude", "codex", "antigravity"]

[matrix.project]
type = "rust"
features = ["mempalace", "graphify", "worktrees", "container-parity"]

[sync]
central_repo = "https://github.com/<org>/<template-repo>"
branch = "main"
strategy = "three-way"
allow_overrides = true
auto_pr = false
exclude = [
    "*.local.*",
    ".eidetic/overrides/**",
    ".ude/overrides/**",
    "target/**",
    "node_modules/**"
]

[vars]
upstream_repo = "<org>/<repo>"
fork_repo = "<user>/<repo>"
integration_branch = "develop"
```

**Layers and precedence.** `eidetic init` and every `eidetic sync` action load the effective
configuration from four layers, highest first: CLI flags (`--remote`, `--branch`), the
project `.eidetic.toml`, the global `~/.config/eidetic/config.toml` (`<XDG config dir>/eidetic/config.toml`),
then the built-in defaults. Tables merge key by key; a higher layer replaces a scalar or an
array wholesale, so arrays such as `exclude` are never concatenated.

**Locations.** The project file is read from the project root (the current directory for
`eidetic sync`, the `--path` directory for `eidetic init`) with no upward search. A missing file at
either layer is fine and contributes nothing. Both files are read through symlinks; a
dangling symlink is an error.

**Optional sections.** Every section and every key is optional; an omitted one takes its
built-in default. An omitted `sync.exclude` means the five default patterns above, while
`exclude = []` means no exclusions. `matrix.project.type` is one of `rust`, `node`,
`polyglot` or `generic`.

**Validation.** Malformed TOML, a wrong-typed value, an unknown key in any table, a
`strategy` other than `three-way`, or a non-string `[vars]` value stops the command with
exit 2 before any write or remote access. The diagnostic is `<file>:<line>: <message>`; it
names the key at fault but never prints the offending value. An invalid file never falls
back to the defaults.

**Keys.**
- `sync.exclude` entries are glob patterns matched case-sensitively against managed paths
  (project-relative, `/`-separated). `*`, `?` and `[...]` never match `/`; only `**`
  crosses directories, and a leading `**/` also matches at the project root. A bare
  directory name is not a prefix match: `scratch` excludes nothing, while `scratch/**`
  excludes every managed path under `scratch/`. `\` escapes the next character. The
  patterns are compiled into one set, so each managed path is matched once however many
  patterns there are. An excluded path is left out of `eidetic sync status`, `pull` and `push`.
  A pattern that does not compile stops the command with exit 2 and
  `<file>: sync.exclude[<index>]: invalid glob pattern (<reason>)`, naming the layer file at
  fault but never the pattern.
- `sync.auto_pr = true` makes a plain `eidetic sync push` open a pull request exactly as
  `--pr` does, including the exit-2 refusal when no remote is set (`--remote` or
  `sync.central_repo`). There is no flag to turn it off for a single push.
- `sync.allow_overrides` is reserved: it is parsed and type-checked but has no behaviour yet.
- `[vars]` holds string values only. Templates read user values only as `vars.<name>`.

### 3.2. Sync State (`.eidetic/state.json`)
Per-project ledger written by `eidetic init` and `eidetic sync`. Keys are project-relative paths.

- `version`: schema version. This build reads versions 1 to 3 and writes version 3.
- `project_type`, `files` (ancestor fingerprint and content per managed file),
  `tombstones` (managed files deleted while tracked) and `conflicts` (open conflicts).
- `project_overrides` (version 3): files that are this project's own and differ from the
  shared render. Set by init (§2.2) or by `eidetic sync resolve <file> --project-only` (§2.3).
  Cleared by a pull or re-init that finds the file equal to the render, by
  `eidetic sync resolve <file> --take-template`, when tracking of the file ends, or by
  `eidetic sync resolve <file> --publish`. Push never publishes them and exits 1 when it skips
  one; pull merges into them like any recorded file (§2.3). Omitted from the file when empty.

**Versions.** A version 1 or version 2 file is migrated in memory on load with no user
action: version 2 records load unchanged with no overrides, and the file is not rewritten
until the next save, which writes version 3. A file with a version newer than this build is
refused with `State file <path> has version <n>, written by a newer eidetic (this build supports
up to 3); upgrade eidetic`, and version 0 is refused as unsupported; neither is ever reset. An eidetic
built before version 3 therefore refuses a version 3 file instead of dropping its override
markers.

**Files kept before version 3.** A file kept by an init that ran before version 3 already
has a state record, so init does not mark it, and push can publish it.
`eidetic sync resolve <file> --project-only` is how to keep such a file out of the shared store.

### 3.3. Names from before the rename
The command was called `ude` until 2026-12-28. Eidetic writes only the new names and still
reads the old ones:

| Old name | New name | How the old name is used |
| --- | --- | --- |
| `.ude.toml` | `.eidetic.toml` | Read when the new file does not exist. |
| `~/.config/ude/config.toml` | `~/.config/eidetic/config.toml` | Read when the new file does not exist. |
| `.ude/state.json` | `.eidetic/state.json` | Read when the new file does not exist. The next save moves it to the new name. |
| `.ude/overrides/` | `.eidetic/overrides/` | An override in either directory counts. |
| `ude/templates` in the data and share directories | `eidetic/templates` | Searched after the new name in both places. |
| `ude:allow-entropy` | `eidetic:allow-entropy` | Either marker works. |
| `UDE_CONTAINER_IMAGE` | `EIDETIC_CONTAINER_IMAGE` | Read when the new variable is not set or is empty. |
| `<file>.ude-<stamp>.bak` | `<file>.eidetic-<stamp>.bak` | Ignored by the generated `.gitignore`. |
| `.ude/cache/local-push/` in a local template store | `.eidetic/cache/local-push/` | Not read. It holds only the lock of a local push. It can be deleted. |
| `ude-sync-*` branches of a pull request push | `eidetic-sync-*` | Not recognized. Update rules in the template repository that match the old prefix. |
| `~/.cache/ude` | `~/.cache/eidetic` | Not read. It holds only copies of the template repository, which are fetched again. It can be deleted. |

**Both names at once.** When a configuration file, the state file or the variable exists
under both names with different content, the command stops, names both and changes nothing.
Files are compared byte by byte. Keep the one you want under the new name. Identical files
are accepted.

**Both versions at once.** Do not run `ude` and `eidetic` on the same project or local
template store. They do not wait for each other's push lock, and `ude` does not find a state
that `eidetic` has moved.

**Ignore rules.** A `.gitignore` generated before the rename does not cover the new names.
Each save therefore creates `.eidetic/.gitignore`, unless it exists, which keeps the state
out of Git. Backups lie beside the files they copy and need `*.eidetic-*.bak` in the
project's `.gitignore`. `eidetic sync pull` adds it when the template store is up to date and
the file has no local edits; otherwise add it by hand. Moving the state prints a reminder,
and `eidetic doctor` warns while only the old names are covered.

There is no `ude` command alias. No removal date is set for the old names.

---

## 4. Verification & Negative Controls

Every component in Eidetic must adhere to the high-assurance verification harness:
1. **Sanitizer Negative Controls:**
   - Test suite feeds dummy private keys, AWS tokens, and GitHub PATs to `sync push` sanitizer; test MUST assert rejection with exit code > 0.
   - Test suite feeds hardcoded `/home/username` paths; test MUST assert rejection or automatic tokenization into `{{ user.home }}`.
2. **Hook Chaining Negative Controls:**
   - Pre-commit test fixture attempts direct commit to `main`; test MUST fail closed with protected branch error.
   - Commit-msg test fixture feeds invalid commit string ("fixed bug."); test MUST fail with Conventional Commit format error.
3. **Worktree Environment Scrubbing:**
   - Pre-push test fixture sets `GIT_DIR=/tmp/polluted`; test MUST verify `GIT_DIR` is unset before child test runner executes.
