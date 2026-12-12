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
  `.ude/state.json` `project_overrides` as a project-only override (§3.2).

### 2.3. Bidirectional Sync: `ude sync`
Coordinates reconciliation between local files and the central configuration store.

#### `ude sync status`
Compares local configuration files against upstream templates and reports drift.
- Categorizes each file: `In Sync`, `Locally Modified`, `Upstream Updated`, `Conflicted`, `Overridden (.local)`.

#### `ude sync pull`
Pulls updates from central configuration store into the target environment.
- Applies clean 3-way updates.
- If conflicts exist, leaves local file untouched and writes `.conflict` report for operator decision.
- Preserves all `.local` and `.override` layer customizations.
- Still merges upstream template changes into a project-only override (§3.2), or writes a
  `.conflict` sidecar; it never replaces the override with the template.

#### `ude sync push`
Pushes refined local templates, prompts, or scripts back to the central repository.
- **Gate 1:** Checks path against `publish-boundary` rules.
- **Gate 2:** Runs Secret Sanitizer (rejects API keys and private keys).
- **Gate 3:** Runs Path Parameterizer (converts absolute paths to `{{ user.home }}`).
- **Gate 4 (Optional):** Evaluates semantic drift via TypeSafe Jev if configured.
- Pushes verified diff or creates upstream PR.
- Never publishes a project-only override (§3.2): each one is skipped with
  `<file>: kept by init as a project-only override, never published`, the remaining files
  are published, and the push exits 1. This holds whether or not the shared template exists,
  so push never creates a template from a kept file.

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
- `project_overrides` (version 3): files init kept over the shared template. Push never
  publishes them and exits 1 when it skips one; pull still merges into them (§2.3). Omitted
  from the file when empty.

**Versions.** A version 1 or version 2 file is migrated in memory on load with no user
action: version 2 records load unchanged with no overrides, and the file is not rewritten
until the next save, which writes version 3. A file with a version newer than this build is
refused with `State file <path> has version <n>, written by a newer ude (this build supports
up to 3); upgrade ude`, and version 0 is refused as unsupported; neither is ever reset. A ude
built before version 3 therefore refuses a version 3 file instead of dropping its override
markers.

**Known limitation.** A file kept by an init that ran before version 3 already has a state
record, and re-init never writes or re-records a recorded file, so it never gets the override
marker and push can still publish it. In a project initialized before version 3, only files
a later init keeps (files with no state record yet) are marked.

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
