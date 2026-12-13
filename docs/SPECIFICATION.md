# Universal Development Environment — Functional & CLI Specification

This specification formalizes the data models, directory hierarchy, CLI interface, and verification contracts for the UDE engine (`ude`).

---

## 1. Directory Layout & 2x2 Matrix Structure

The central configuration store organizes templates and configurations into the four quadrants:

```text
universal-dev-env/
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
└── src/                                 # Rust UDE CLI engine (engine, doctor, sync)
```

---

## 2. CLI Command Interface

The `ude` CLI provides deterministic lifecycle operations across host and repositories:

### 2.1. Environment Auditing: `ude doctor`
Inspects host machine and target repository against the specification without mutating files.

```bash
ude doctor [--host] [--repo <path>] [--format text|json]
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

### 2.2. Project Initialization: `ude project init`
Drops in the Tier 2 project baseline (`PG` + `PA`) into any new or existing repository.

```bash
ude project init [path] --type <rust|node|polyglot> [--mempalace] [--graphify]
```

- Generates tracked `.gitconfig`, `.gitignore`, and chained `scripts/hooks/`.
- Registers hooks with `git update-index --chmod=+x` ensuring portability across `core.fileMode=false`.
- Configures `mise.toml` with project tasks (`sync:env`, `start:wt`, `check`).
- Configures publish boundary guards preventing personal workflow leaks to upstream open-source repositories.
- A file init keeps over the shared template (a committed file it does not overwrite, or an
  existing uncommitted `.gitignore`, whether or not `gitignore.repo` exists) is recorded in
  `.ude/state.json` `project_overrides` as a project-only override (§3.2) only when its bytes
  differ from what init would have written (line endings ignored) or it has no shared
  template. A kept file equal to the render is not an override and stays publishable.
- Re-running init clears the mark of a recorded file that matches the render again (line
  endings ignored) and prints `<file>: matches the shared template again; no longer a
  project-only override`.

### 2.3. Bidirectional Sync: `ude sync`
Coordinates reconciliation between local files and the central configuration store.

#### `ude sync status`
Compares local configuration files against upstream templates and reports drift.
- Categorizes each file: `In Sync`, `Locally Modified`, `Upstream Updated`, `Conflicted`, `Overridden (.local)`.
- A project-only override (§3.2) that differs from the shared template is reported as
  `Locally Modified (project-only override, not published)` or, when the file is absent,
  `Deleted locally (project-only override, deletion not published)`, never as ready to push.
  Two route lines follow it, the shared template first:
  `to take the shared template: ude sync resolve <file> --take-template` and
  `to publish your version over it: ude sync resolve <file> --publish` (for a deleted file,
  `to restore it from the shared template: ...` and
  `to delete the shared template as well: ...`).
- A project-only override that differs from the shared template still counts as drift:
  `ude sync status` exits 1 while it differs.

#### `ude sync pull`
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
  nothing. `ude sync resolve <file> --take-template` is the route for that clone. It is also
  the way to restore a locally deleted managed file, which pull never restores; pull's
  advice for a deleted project-only override reads `deleted locally — a project-only
  override, deletion not published`, followed by the two route lines, the shared template
  first.

#### `ude sync push`
Pushes refined local templates, prompts, or scripts back to the central repository.
- **Gate 1:** Checks path against `publish-boundary` rules.
- **Gate 2:** Runs Secret Sanitizer (rejects API keys and private keys).
- **Gate 3:** Runs Path Parameterizer (converts absolute paths to `{{ user.home }}`).
- **Gate 4 (Optional):** Evaluates semantic drift via TypeSafe Jev if configured. A
  project-only override is never sent to TypeSafe and never stops the push: push prints
  `TypeSafe check not needed: .agents/AGENTS.md is a project-only override; push never
  publishes it`. When `.ude/state.json` cannot be read, nothing is sent either
  (`TypeSafe check skipped: could not read .ude/state.json: <error>`).
- Pushes verified diff or creates upstream PR.
- Never publishes a project-only override (§3.2). Each one is skipped with
  `<file>: project-only override, not published`, followed by two route lines, the shared
  template first:

  ```text
    ! <file>: project-only override, not published
        to take the shared template: ude sync resolve <file> --take-template
        to publish your version over it: ude sync resolve <file> --publish
  ```

  For a file absent locally the routes read `to restore it from the shared template: ude sync
  resolve <file> --take-template` and `to delete the shared template as well: ude sync resolve
  <file> --publish`. The remaining files are published, and the push exits 1. This holds
  whether or not the shared template exists, so push never creates a template from a marked
  file.

#### `ude sync resolve`
Resolves an open conflict, or moves one managed file into or out of the project-only override
state (§3.2).

```bash
ude sync resolve <file> [--project-only | --publish | --take-template]
```

- Without a flag it resolves an open conflict with the file's current local state and removes
  the `.conflict` sidecar. It is offline.
- `--project-only` marks a tracked managed file as a project-only override: push never
  publishes it. For a file with no local change it says that the next `ude sync pull` clears
  the mark, and so does a re-run of `ude init` while the file matches the shared template.
- `--publish` removes the mark, so the next push publishes your local version over the shared
  template. In a clone holding an older render this replaces the team's newer template with
  the older one; `--take-template` is the route for that clone.
- `--take-template` replaces the file with the current shared render (the bytes pull would
  write), saving differing local bytes to `<file>.ude-<stamp>.bak` first, records the render
  as the ancestor and clears the mark. A locally deleted file is restored.
- The flags are mutually exclusive. `--project-only` and `--publish` are offline and
  idempotent: a repeated mark or unmark writes nothing. `--take-template` reads the shared
  templates as `ude sync status` does.
- `--project-only` and `--publish` leave an open conflict open and say so; `--take-template`
  refuses a file with an open conflict.
- All three exit 2, writing nothing, for an unsafe or unmanaged path or a project without
  `.ude/state.json`. `--project-only` and `--take-template` also refuse a managed file with
  no state record (`<file> is not tracked; run ude init or ude sync pull first`), and
  `--take-template` refuses a file with no shared template, a symlinked file or parent
  directory, a template that fails to render and an unreachable template store.

---

## 3. Configuration & State Schema

### 3.1. Manifest Schema (`.ude.toml` / `ude.manifest.json`)
Placed at root of projects or host `~/.config/ude/config.toml`:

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
    ".ude/overrides/**",
    "target/**",
    "node_modules/**"
]

[vars]
upstream_repo = "<org>/<repo>"
fork_repo = "<user>/<repo>"
integration_branch = "develop"
```

**Layers and precedence.** `ude init` and every `ude sync` action load the effective
configuration from four layers, highest first: CLI flags (`--remote`, `--branch`), the
project `.ude.toml`, the global `~/.config/ude/config.toml` (`<XDG config dir>/ude/config.toml`),
then the built-in defaults. Tables merge key by key; a higher layer replaces a scalar or an
array wholesale, so arrays such as `exclude` are never concatenated.

**Locations.** The project file is read from the project root (the current directory for
`ude sync`, the `--path` directory for `ude init`) with no upward search. A missing file at
either layer is fine and contributes nothing. Both files are read through symlinks; a
dangling symlink is an error.

**Optional sections.** Every section and every key is optional; an omitted one takes its
built-in default. An omitted `sync.exclude` means the four default patterns above, while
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
  patterns there are. An excluded path is left out of `ude sync status`, `pull` and `push`.
  A pattern that does not compile stops the command with exit 2 and
  `<file>: sync.exclude[<index>]: invalid glob pattern (<reason>)`, naming the layer file at
  fault but never the pattern.
- `sync.auto_pr = true` makes a plain `ude sync push` open a pull request exactly as
  `--pr` does, including the exit-2 refusal when no remote is set (`--remote` or
  `sync.central_repo`). There is no flag to turn it off for a single push.
- `sync.allow_overrides` is reserved: it is parsed and type-checked but has no behaviour yet.
- `[vars]` holds string values only. Templates read user values only as `vars.<name>`.

### 3.2. Sync State (`.ude/state.json`)
Per-project ledger written by `ude init` and `ude sync`. Keys are project-relative paths.

- `version`: schema version. This build reads versions 1 to 3 and writes version 3.
- `project_type`, `files` (ancestor fingerprint and content per managed file),
  `tombstones` (managed files deleted while tracked) and `conflicts` (open conflicts).
- `project_overrides` (version 3): files that are this project's own and differ from the
  shared render. Set by init (§2.2) or by `ude sync resolve <file> --project-only` (§2.3).
  Cleared by a pull or re-init that finds the file equal to the render, by
  `ude sync resolve <file> --take-template`, when tracking of the file ends, or by
  `ude sync resolve <file> --publish`. Push never publishes them and exits 1 when it skips
  one; pull merges into them like any recorded file (§2.3). Omitted from the file when empty.

**Versions.** A version 1 or version 2 file is migrated in memory on load with no user
action: version 2 records load unchanged with no overrides, and the file is not rewritten
until the next save, which writes version 3. A file with a version newer than this build is
refused with `State file <path> has version <n>, written by a newer ude (this build supports
up to 3); upgrade ude`, and version 0 is refused as unsupported; neither is ever reset. A ude
built before version 3 therefore refuses a version 3 file instead of dropping its override
markers.

**Files kept before version 3.** A file kept by an init that ran before version 3 already
has a state record, so init does not mark it, and push can publish it.
`ude sync resolve <file> --project-only` is how to keep such a file out of the shared store.

---

## 4. Verification & Negative Controls

Every component in UDE must adhere to the high-assurance verification harness:
1. **Sanitizer Negative Controls:**
   - Test suite feeds dummy private keys, AWS tokens, and GitHub PATs to `sync push` sanitizer; test MUST assert rejection with exit code > 0.
   - Test suite feeds hardcoded `/home/username` paths; test MUST assert rejection or automatic tokenization into `{{ user.home }}`.
2. **Hook Chaining Negative Controls:**
   - Pre-commit test fixture attempts direct commit to `main`; test MUST fail closed with protected branch error.
   - Commit-msg test fixture feeds invalid commit string ("fixed bug."); test MUST fail with Conventional Commit format error.
3. **Worktree Environment Scrubbing:**
   - Pre-push test fixture sets `GIT_DIR=/tmp/polluted`; test MUST verify `GIT_DIR` is unset before child test runner executes.
