# Phase 8: System discovery - Research

**Researched:** 2026-12-24
**Domain:** Read-only host inventory on Fedora Atomic, subprocess and filesystem collectors in Rust, privacy-safe record projection
**Confidence:** HIGH for collectors and the record model, which were run or prototyped. MEDIUM for allowlists and limits, which are proposals.

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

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

### Claude's Discretion

Choose module layout, internal types, exact flag spelling, timeouts, output limits and the initial allowlist. Document the limits and measure scan time on the Fedora host.

### Deferred Ideas (OUT OF SCOPE)

- Phase 9: saved snapshots, baselines and retries for unstable observations.
- Phase 10: semantic diffs and adopting changes into profiles.
- Phase 11: monitoring, scheduled scans and resource budgets.
- Later platform work: live macOS collectors. Record any scheduling gap before Phase 13 acceptance.
- System-level systemd units, a persistent scan policy and an `eidetic` executable.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| SCAN-01 | Read-only Fedora collectors cover requested layers, applications, tools, runtimes, selected configuration, project manifests, directory presence and user services. | [Collector contracts](#collector-contracts) gives one safe source per class, with argv, side effects, output shape and failure detection. |
| SCAN-02 | Expose selectable scopes, exclusions, provenance, unclassified observations and per-collector coverage. A failed collector leaves other results usable. | [Coverage rules](#pattern-3-coverage-is-decided-by-evidence), [selection names](#pattern-5-flat-collector-names), [record model](#pattern-1-a-schema-type-parameter-keeps-v1-bytes), Pitfalls 1, 5 and 6. |
</phase_requirements>

## Summary

Several obvious probes are unsafe or silently wrong. Every `brew` command tried wrote to disk, including `brew --version`. `brew bundle dump` also invoked other tools and failed. `mise ls` executed code from the global mise configuration. `rustup toolchain list` began an install when run in a directory with a `rust-toolchain.toml`. Under D-08 these are out. The same facts are available by reading Homebrew receipts and the rustup and mise install directories.

`flatpak list` is usable but reports an unreadable installation as success: exit 0, no rows, empty stderr. Trusting the exit code would produce a false removal, which A3 forbids. Pair it with a filesystem check. `rpm-ostree status` and `systemctl --user list-unit-files` are safe and fail visibly.

The closed enums in `src/records/model.rs` can take live identifiers through a schema type parameter that defaults to the fixture vocabulary. A scratch prototype passed all Phase 07 tests with their source unchanged, including the pinned v1 bytes. `src/process.rs` does not bound captured output, so a cap is new work.

**Primary recommendation:** Run a CLI only for rpm-ostree, rpm, Flatpak, systemd and direct version checks. Read files for everything else. Project all results through a generic Phase 07 model with a version 2 contract before rendering.

## Project Constraints

There is no `CLAUDE.md` in this repository. These come from `AGENTS.md` and the operator's global rules.

- Never suggest or run `dnf`. The host root is read-only.
- Never prompt for a password or credential. Root-only probes are out of scope.
- Commands that could wait on Bitwarden are forbidden. Do not run `chezmoi`.
- `.planning/` stays on `workspace/denniyahh`. Code goes to `develop` through a code-only branch. The `hygiene` workflow rejects personal paths.
- Invariants need property tests in the project's property-test location.
- Filtered `cargo test` passes when nothing matches. Use `cargo nextest run --no-tests=fail`. A local hook blocks the filtered form.
- Conventional Commits. No private inventory in the repository.

## Architectural Responsibility Map

This is a local CLI, so the tiers are process layers.

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Flags, selection, exit code | CLI (`src/cli`, `src/main.rs`) | — | Unknown names must fail before any collector runs |
| Running external tools | Process runner (`src/process.rs`) | Collector | Timeout, output cap and group kill belong in one place |
| Reading install trees and allowlists | Filesystem collectors | — | No child process and no tool side effects |
| Parsing and coverage | Collector | — | Only the collector knows what complete means for its source |
| Identifier validation and privacy | Record model (`src/records`) | Sanitizer | One boundary for live and fixture data (D-10) |
| Text and JSON | Report renderer | — | Both render one result, so counts agree |
| Saving scans | None in this phase | Phase 9 | D-01 persists nothing |

## Standard Stack

No new dependency is needed. Versions below are from `Cargo.toml` or `Cargo.lock`.

| Library | Version | Purpose | Use here |
|---------|---------|---------|----------|
| process-wrap | =10.0.1 | Process-group kill | Already behind `run_bounded` |
| serde / serde_json | 1.0 | Tool JSON and report output | Typed structs with only the approved fields |
| clap | 4.5 | `ude scan` flags | Parse errors already exit 2 |
| walkdir | 2.5.0 | Project manifest walk | Set `follow_links(false)`, `follow_root_links(false)` and `max_depth` |
| which | 7.0.3 | Find executables on PATH | Combine with the shim filter below |
| sha2 | 0.10 | Digest of the safe projection | Already used by `canonicalize` |
| tempfile | 3.17 | Private cache directory for Flatpak | Already a runtime dependency |
| proptest | 1.11.0 | Property tests | Existing dev dependency |

`follow_root_links` exists in walkdir 2.5.0 and defaults to `true`. [VERIFIED: walkdir-2.5.0/src/lib.rs, field at 241, default at 293, setter at 365]

| Instead of | Could use | Why not |
|------------|-----------|---------|
| Homebrew receipts | `brew list`, `brew info --json=v2 --installed` | Writes on every call. The info call took about 29 s and returned over 2 MB |
| mise directory listing | `mise ls --json` with `MISE_SAFE=1` | Safe mode blocks template `exec()` per the docs, but state writes remain |
| `std::thread::scope` | An async runtime | A dozen short jobs do not justify a new dependency |

**Installation:** none.

## Package Legitimacy Audit

Not applicable. This phase installs no external packages.

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## Collector Contracts

### How the evidence was gathered

Probes ran on the target host as the current user inside `bwrap` with the root filesystem read-only and no network. A second mode mounted a writable overlay over the home area, so attempted writes were captured and listed. A control file written inside that overlay was captured and never reached the real home. `curl` failed inside the sandbox, confirming no network.

One limit applies. `rpm-ostree` and `systemctl` talk to daemons outside the sandbox. The probe proves the client needs no writes or network. It does not trace the daemon.

Tool versions tested: rpm-ostree 2026.3, Flatpak 1.18.6, systemd 262, rustup 1.29.4, mise 2026.12.15.

### Summary table

| Collector | Scope | Source | Measured time |
|-----------|-------|--------|---------------|
| `rpm-ostree` | system | `rpm-ostree status --json --booted`, then `rpm -q` for versions | 0.15–0.46 s, plus 0.4–0.6 s |
| `flatpak` | system, user | `flatpak list` plus a directory check | 0.3–0.5 s each |
| `homebrew` | system | Read `INSTALL_RECEIPT.json` files | 0.3–0.8 s |
| `rustup` | user | Read the toolchains directory, then each `bin/rustc --version` | under 0.2 s per toolchain |
| `mise` | user | Read the installs directory | milliseconds expected |
| `python`, `node` | system | `<path> --version` on a non-shim executable | tens of ms expected |
| `user-services` | user | `systemctl --user list-unit-files` | 1.3–3.4 s |
| `config`, `directories` | user | `symlink_metadata` on a fixed list | milliseconds expected |
| `projects` | project | Bounded walk for known manifest names | About 0.3 s at depth 4 for a typical code folder |

Run collectors concurrently. The slowest measured one took 3.4 s, so a parallel scan should finish in roughly 4 s. That total is an estimate. D-11 requires measuring it.

### rpm-ostree

```text
rpm-ostree status --json --booted
rpm -q --qf '%{NAME}\t%{EPOCHNUM}:%{VERSION}-%{RELEASE}\t%{ARCH}\n' -- <requested names>
```

- **Shape:** top-level `deployments`, `transaction`, `cached-update`, `update-driver`. Use the entry with `booted: true`. Take only `requested-packages`, `requested-local-packages` and `requested-base-removals`. All are arrays. Items in the first two are strings. [VERIFIED: sandbox probe]
- **Size:** about 160 KB with `--booted` and twice that without it.
- **Side effects:** no home writes with the overlay. Works with an empty environment. [VERIFIED: sandbox probe]
- **Versions:** `requested-packages` holds names only. `requested-local-packages` holds full package strings such as `example-tool-1.2.3-1.x86_64`. Split the name from the right, or an upgrade will change identity and break TAX-02.
- **`rpm -q` exit code:** it exits 1 and prints `package X is not installed` on stdout for any unknown name. A requested entry may be a capability instead of a package name. Match rows by name and leave the version unknown for the rest.
- **Failures:** missing `/run/ostree-booted` or missing binary means `unsupported`. No system bus and a non-ostree system both gave exit 1 with empty stdout. [VERIFIED: sandbox probe]
- **Requested evidence:** membership in these arrays is the provider's statement that the user asked for it (D-09).

### Flatpak

```text
flatpak list --app --system --columns=application,version,branch,arch,origin
flatpak list --app --user   --columns=application,version,branch,arch,origin
```

- **Shape:** tab-separated, no header when piped, exactly one row per app. `--json` also exists in 1.18.6 and returns an array with keys `application_id`, `version`, `branch`, `arch`, `origin`, `installation`. The JSON key differs from the column name. Prefer the tab form because older releases may lack `--json`. [VERIFIED: sandbox probe for shapes, ASSUMED for older releases]
- **Silent failure:** an unreadable `/var/lib/flatpak` gave exit 0, zero bytes on stdout and stderr. An empty installation gave the same result. With one app's directory emptied, that app vanished from the list with no warning. [VERIFIED: sandbox probe, denial confirmed separately with `ls`]
- **Required cross-check:** read `<installation>/app` first. Permission error means `failed`. Then count `app/<id>/<arch>/<branch>/active` entries, skipping the `current` link, and compare with the row count. A mismatch means `partial`. The counts matched on the host.
- **Writes on a fresh home:** `--system` created `~/.cache/flatpak/system-cache`. `--user` created a whole repository under `~/.local/share/flatpak`. Setting `XDG_CACHE_HOME` to a private temporary directory removed the first. [VERIFIED: sandbox probe]
- **User scope rule:** if `~/.local/share/flatpak/repo` does not exist, do not run the command. Report complete and empty, because absence of the installation was observed directly. If it exists, a second run changed nothing.
- **Requested evidence:** none. `flatpak list --app` does not say who asked. Leave it unknown.
- **Extra installations:** `/etc/flatpak/installations.d` can define more. If it has entries, report system scope as `partial`.

### Homebrew

Do not run `brew`. Read `<prefix>/Cellar/<formula>/<version>/INSTALL_RECEIPT.json` and `<prefix>/Caskroom/<token>/.metadata/INSTALL_RECEIPT.json`.

| Command tried, with auto-update, analytics and hints disabled | Files written |
|---|---|
| `brew --version`, `brew list --versions` | Homebrew's `.git/index`, `~/.cache/Homebrew/tool-selection/*` |
| `brew info --json=v2 --installed`, `brew leaves` | The same, plus a compile cache |
| `brew bundle dump --file=-` | The same, plus cargo, Go telemetry and VS Code log files. Exit 1 because a mise shim failed |

[VERIFIED: sandbox overlay probe]. `docs/host-probes.md` recommends two of these commands and should be corrected.

- **Fields to read:** `installed_on_request` (boolean in every receipt seen), `installed_as_dependency` (often missing), `source.tap` (string). Receipts also hold paths and build details. Deserialize only the approved fields.
- **Requested evidence:** formulae with `installed_on_request: true` matched `brew list --installed-on-request` exactly. Treat a missing `installed_as_dependency` as unknown.
- **Links:** skip symlinks in `Cellar`. A renamed formula can appear as a link to its new name and would be counted twice.
- **Versions:** one formula can have several installed versions. Emit one record per formula with a sorted version list. Two records with one key abort the projection (Pitfall 5).
- **Failures:** missing prefix means `unsupported`. An unreadable directory means `failed`. A missing or malformed receipt keeps the item with requested status unknown and makes the scope `partial`. At least one cask on a real host had no receipt.
- **Bounds:** receipts were under 50 KB. Cap each read at 1 MiB and accept regular files only.

### rustup

Read `${RUSTUP_HOME:-~/.rustup}/toolchains`. Do not run `rustup`, `cargo` or `rustc` from `~/.cargo/bin`, which are proxies.

- `rustup toolchain list` in a directory whose `rust-toolchain.toml` named an absent version printed `info: syncing channel updates for 1.99.0-x86_64-unknown-linux-gnu` and created `tmp` and `update-hashes`. It also created `~/.rustup` on a fresh home. [VERIFIED: sandbox probe]
- Directory names are toolchain names such as `stable-x86_64-unknown-linux-gnu`. The name is the identity. `stable` hides its version, so run `<toolchain>/bin/rustc --version` directly. This wrote nothing and worked with a cleared environment. [VERIFIED: sandbox overlay probe]
- A symlinked entry is a custom toolchain created by `rustup toolchain link` [CITED: rust-lang.github.io/rustup/concepts/toolchains.html]. Report it with an unknown version. Do not run it or show its target.
- The active default is in `settings.toml`. Omit it from this phase.

### mise

Read `${MISE_DATA_DIR:-${XDG_DATA_HOME:-~/.local/share}/mise}/installs/<tool>/<version>`. Do not run `mise` or any shim.

- With a synthetic global config, `mise ls --installed --json` ran a template `exec()` in `[env]`, another in `[tools]`, and a sourced script. Each left a marker file. It also attempted a network request and wrote under `~/.local/state/mise`. [VERIFIED: sandbox probe]
- An untrusted project config in the working directory made it exit 1. [VERIFIED: sandbox probe]
- Shims install a missing configured version when `not_found_auto_install` is on [CITED: mise.jdx.dev/dev-tools/shims.html].
- Real directories are installed versions. Symlinks are aliases such as `24` or `latest` and must be skipped. This listing matched `mise ls` for every non-alias version.
- Directory names flatten the backend, for example `npm-example` for `npm:example`. Use the directory name as the identity.
- Classify known language runtimes (node, python, go, java, ruby, deno, bun) as `runtime` and other entries as `dev-tool`.

### System python and node

- Resolve `python3` and `node` on PATH. Reject relative entries, anything whose canonical path is under the home directory or Homebrew prefix, and any target not named like the tool. This removes mise, asdf, pyenv and Volta shims. Homebrew runtimes are already reported by their collector.
- Run `<path> --version` from `/` with a cleared environment. `/usr/bin/python3 --version` printed `Python X.Y.Z`. Node was only present as a mise shim on this host, so its direct output was not checked. [VERIFIED: python; ASSUMED: node prints `vX.Y.Z`]
- No accepted executable means `unsupported`.
- nvm, fnm, Volta, asdf, pyenv and uv-managed interpreters are not covered. State this in the help text.

### User services

```text
systemctl --user --no-ask-password --no-pager --output=json list-unit-files --type=service,timer,path,socket
```

- **Shape:** one JSON array of objects with `unit_file`, `state` and `preset`. `preset` can be null. States seen: `alias`, `disabled`, `enabled`, `generated`, `indirect`, `masked`, `static`, `transient`. Accept unknown states as a safe string. [VERIFIED: sandbox probe]
- **Environment:** needs `XDG_RUNTIME_DIR`. Without it, or without a user bus, it exits 1 with empty stdout. Report `failed` with `provider-unreachable`. [VERIFIED: sandbox probe]
- **Drop `transient` units.** Their names carry random or per-session values, which would break A1.
- **Unit names:** the allowed characters are ASCII letters, digits, `:`, `-`, `_`, `.` and `\`, plus `@` for templates, up to 255 characters [CITED: systemd.unit(5)]. An instance name can encode a private path or account. Report the template part and mark the instance as withheld, except for `@autostart`.
- **User-created units:** a matching file directly in `~/.config/systemd/user` is evidence of a local unit. Otherwise leave ownership unknown.
- Never read unit contents or call `systemctl show` or `cat` (D-04).

### Configuration and directories

Use fixed relative paths compiled into the program. Output uses the fixed label, so no private name can appear. Record presence and kind (file, directory, symlink, other). Never open the file, show a link target or report size and modification time.

Proposed initial lists [ASSUMED, operator may adjust]:

- **config:** `.bashrc`, `.bash_profile`, `.zshrc`, `.profile`, `.config/fish/config.fish`, `.gitconfig`, `.config/git/config`, `.config/mise/config.toml`, `.cargo/config.toml`, `.config/starship.toml`, `.tmux.conf`, `.config/nvim`, `.config/Code/User/settings.json`
- **directories:** `.config`, `.local/bin`, `bin`, `.local/share/applications`, `.config/systemd/user`, `.local/share/chezmoi`, `.cargo`, `.rustup`, `.local/share/mise`

Leave out `.ssh`, `.gnupg`, `.netrc`, cloud credentials and password stores. Not found is an observation under complete coverage. Permission denied makes the scope `partial`.

### Project manifests

- Match file names only: `Cargo.toml`, `package.json`, `pyproject.toml`, `go.mod`, `mise.toml`, `.tool-versions`, `rust-toolchain.toml`, `Gemfile`, `pom.xml`, `build.gradle`, `build.gradle.kts`, `CMakeLists.txt`, `Dockerfile`, `Containerfile`, `compose.yaml`, `docker-compose.yml`, `flake.nix`. Do not open them.
- Prune `.git`, `node_modules`, `target`, `vendor`, `.venv`. Use depth 4, no links and one filesystem.
- Stop at 20,000 entries and report `partial` with `limit-reached`. Any walk error also means `partial`.
- If the current directory is the home directory or an ancestor of it, do not walk. Report `partial` with `root-too-broad` and suggest `--root`. Compare canonical paths, because `/home` is a link to `/var/home` on Fedora Atomic.
- Show paths under home as `~/example-project/Cargo.toml`. Show others as `<root-1>/Cargo.toml`.

## Architecture Patterns

### System Architecture Diagram

```text
ude scan flags
     |
     v
validate names, roots ----- unknown name ----> stderr, exit 2
     |
     v
plan: every known collector/scope ---- excluded ----> coverage: excluded
     |
     v  (one thread each)
  +--+---------------------------+
  |                              |
process collectors         filesystem collectors
bounded runner             bounded reads and walks
time + output cap          time + size + entry cap
  |                              |
  +--------------+---------------+
                 v
   parse into candidates + coverage + typed reason
                 |
                 v
   validate identifiers, screen with Sanitizer
      | rejected: withheld label, scope becomes partial
                 v
   project_capture::<Live>  (drops raw data)
                 |
                 v
   canonicalize -> sorted records + digest
                 |
          one Report value
            /          \
         text          JSON  ----> stdout, exit 0
```

### Recommended Project Structure

```text
src/
├── process.rs           # add a typed, output-capped runner beside run_bounded
├── records/
│   ├── model.rs         # generic over Schema, fixture vocabulary stays the default
│   └── live.rs          # Live schema, SafeId, live keys, contract version 2
└── scan/
    ├── mod.rs           # run(args, env, writer): plan, threads, assembly
    ├── env.rs           # home, PATH, prefix, runtime dir, cwd read once
    ├── parse.rs         # pure functions from bytes to candidates
    ├── process_collectors.rs
    ├── fs_collectors.rs
    └── report.rs        # one Report, two renderers
tests/phase08_properties.rs
```

Pass `env` in as a value. Tests then point it at temporary directories without changing process-wide variables.

### Pattern 1: A schema type parameter keeps v1 bytes

**Current state.** The keys are closed enums and the whole module is compiled only for tests.

- `#[cfg(test)]` / `mod records;` [VERIFIED: src/main.rs:7-8]
- `pub(super) enum Component { Editor = 0, }` and `pub(super) enum Target { Laptop = 0, }` [VERIFIED: src/records/model.rs:20-28]
- `pub(super) enum Provider { Brew = 0, Flatpak = 1, }` and `pub(super) enum Slot { Primary = 0, Secondary = 1, }` [VERIFIED: src/records/model.rs:39-49]
- `representation_version: 1, normalization_version: 1,` [VERIFIED: src/records/model.rs:12-15]

**Approach.** Introduce a trait for the vocabulary and default every generic type to the fixture one.

```rust
// Prototyped in scratch against the live tests. Names are suggestions.
pub(super) trait Schema: Clone + std::fmt::Debug + Eq {
    const CONTRACT: Contract;
    type Key: Clone + std::fmt::Debug + Ord + Serialize;
    type Coverage: Clone + std::fmt::Debug + Ord + Serialize + From<Self::Key>;
    type Revision: Clone + std::fmt::Debug + Eq + Serialize;
    type Step: Clone + std::fmt::Debug + Eq + Serialize;
}

pub(super) struct RawCapture<S: Schema = Fixture> { /* same fields, S:: types */ }

#[derive(Eq, PartialEq, Serialize)]
#[serde(bound = "")] // without this serde demands S: Serialize
struct CheckedRecord<S: Schema> {
    key: S::Key,
    revision: Option<S::Revision>,
    steps: Vec<S::Step>,
}
```

**Result.** With `tests/phase07_properties.rs`, `src/records/tests/` and `report.rs` byte-identical to the repository, 5 of 5 property tests and 11 of 11 `records::fixtures` tests passed. A live schema with contract version 2 accepted `tool@1.2` and `libx++`, ignored order, reported a denied collector as uncertain with zero removals, and reported a real removal once coverage was complete. [VERIFIED: scratch prototype]

**Why version 2.** A live key has different fields from the v1 key, so v1 cannot represent it. The contract check must compare against `S::CONTRACT` instead of the global constant.

**Rejected alternative.** A `Named(String)` variant on each v1 enum would remove `Copy` from types the tests copy freely. A live item called `editor` would also serialize exactly like the fixture variant.

**Constraint.** `tests/phase07_properties.rs` includes `model.rs` and `report.rs` by path. Neither file may use `crate::` imports. Follow the same rule for `live.rs` and `scan/parse.rs`.

### Pattern 2: A capped, typed process result

`run_bounded` has a timeout and group kill. It has no output limit: the reader is `let _ = pipe.read_to_end(&mut buf);` into an unbounded `Vec` [VERIFIED: src/process.rs:248-256]. Its error is a `String`, and the timeout text mentions git and gh [VERIFIED: src/process.rs:203-206]. D-06 needs a typed reason.

Add a second entry point that shares the spawn code. Keep `run_bounded` unchanged for its existing callers.

```rust
// Reading limit + 1 bytes and dropping the pipe ends a runaway writer.
let mut buf = Vec::new();
let _ = pipe.take(limit + 1).read_to_end(&mut buf);
let truncated = buf.len() as u64 > limit;
```

An endless writer ended in about 20 ms this way. A child that wrote one byte too many still exited 0, so check `truncated` separately from the exit status. [VERIFIED: scratch prototype]

Proposed limits [ASSUMED]: stdout 4 MiB, stderr 64 KiB, 15 s for systemctl, 10 s for rpm-ostree, rpm and Flatpak, 5 s for `--version`. Clear the child environment and pass only `HOME`, `XDG_RUNTIME_DIR`, `LC_ALL=C.UTF-8` and per-tool values. Every process probe above worked with a cleared environment. Run from `/`.

### Pattern 3: Coverage is decided by evidence

The existing enum already has the needed states: `Complete, Excluded, Failed, Partial, Unsupported, Unavailable` [VERIFIED: src/records/model.rs:136-143]. D-06 lists the first five. `Unavailable` remains an internal fallback.

| Evidence | Status | Suggested reason |
|---|---|---|
| Source read fully and every item projected | complete | — |
| Named in an exclusion or not selected | excluded | `excluded-by-request` |
| Tool, prefix or OS feature absent | unsupported | `provider-missing` |
| Permission denied at the top level | failed | `access-denied` |
| Timeout, bad exit, spawn error, no bus | failed | `timed-out`, `provider-error`, `provider-unreachable` |
| Output over the cap, or invalid output | failed | `output-limit`, `malformed-output` |
| Some items unreadable, malformed or withheld | partial | `items-unreadable`, `identifier-withheld` |
| Walk or count limit reached, counts disagree | partial | `limit-reached`, `count-mismatch` |

Discard all items from truncated or unparseable output. A prefix of a list looks like a complete shorter list.

### Pattern 4: Validated identifiers

The Phase 05 check allows only `b"._-"` beyond letters and digits [VERIFIED: src/taxonomy/classification.rs:226-232]. Real names need more: Homebrew uses `@` and `+`, and systemd uses `@`, `:` and `\`. Reusing `safe_token` would reject valid items.

Create `SafeId` with a private field and one constructor:

1. ASCII only, 1 to 255 bytes, at least one letter or digit.
2. A per-provider character set. Printable ASCII only also blocks terminal escape codes.
3. `Sanitizer::scan_bytes` returns nothing.

On failure, use `IdentityEvidence::Unresolved`. `project_capture` then records the omission and turns `Complete` into `Partial` [VERIFIED: src/records/model.rs:272-281].

The sanitizer flagged none of the host's stable identifiers. It flagged two transient unit names, which are dropped anyway. It caught token-shaped samples but not a plain password-like word, so it is a second check behind field allowlists. [VERIFIED: scratch prototype, counts only]

### Pattern 5: Flat collector names

Give each source its own collector name instead of grouping runtimes. No combined status is then needed when rustup succeeds and mise fails.

```text
ude scan [--include NAME[/SCOPE]]... [--exclude NAME[/SCOPE]]... [--root PATH]... [--format text|json]
```

Keep the names in one table used for parsing, help, planning and coverage. The `--format` flag with `text` as default matches the profiles and taxonomy commands. Add `Scan` to the `Commands` enum [VERIFIED: src/cli/mod.rs:18-31 lists `Doctor`, `Init`, `Project`, `Sync`, `Taxonomy`, `Profiles`]. `EXIT_HARD_FAILURE: i32 = 2` [VERIFIED: src/main.rs:24] suits invalid input.

### Pattern 6: What identity contains

- **Key:** target, collector, scope, class, name and slot. Use a fixed target such as `this-machine`. Never use the hostname.
- **State:** versions, requested status, origin, unit state, presence kind. These can change without changing identity (Phase 05 D-02).
- **Slot:** architecture and branch for Flatpak. A constant elsewhere.
- **Class:** reuse the Phase 05 names, such as `packages`, `applications`, `language-runtimes`, `development-tools`, `configuration`, `services` and `projects` [VERIFIED: src/taxonomy/classification.rs:204-219]. A kind with no rule becomes `unclassified` [VERIFIED: same file, 224].

**Unclassified and unresolved differ.** Unclassified means a safe name with no matching class. It is a normal record with a hint such as `--exclude mise`. Unresolved means the name itself is unsafe or missing. It lowers coverage.

### Anti-Patterns to Avoid

- Treating exit 0 as complete coverage.
- Rendering from parser output instead of the projection.
- Reusing `stderr_excerpt` in the report. It redacts only URL user information.
- Running a tool from the project directory. Local configuration can change what it does.
- Fixed waits in tests. Use the runner's own timeout with a blocking fake.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Killing a hung tool and its children | A new spawn loop | The `src/process.rs` internals | Handles pipes held open by descendants |
| Canonical bytes and digest | A second serializer | `project_capture` and `canonicalize` | One privacy boundary (D-10) |
| Secret detection | New patterns | `Sanitizer::scan_bytes` | Existing rules plus entropy check |
| Directory recursion | Manual `read_dir` recursion | walkdir | Depth, links and error reporting |
| Argument validation | String matching in `main` | clap value parsers | Consistent errors and exit 2 |

**Key insight:** package managers are programs with caches, hooks and update logic. Their on-disk records are often the safer read-only interface.

## Common Pitfalls

### Pitfall 1: A denied Flatpak installation looks empty
**What goes wrong:** the scan reports complete coverage and no apps.
**Why it happens:** `flatpak list` exits 0 without a message.
**How to avoid:** the directory check and count comparison above.
**Warning signs:** zero rows with an existing `app` directory.

### Pitfall 2: Version managers act on configuration
**What goes wrong:** a scan installs a toolchain or runs a user's script.
**Why it happens:** shims and list commands load configuration first.
**How to avoid:** read directories and reject shims.
**Warning signs:** any child process named `mise`, `rustup`, `brew`, `asdf` or `volta`.

### Pitfall 3: A read-only command creates directories
**What goes wrong:** the first scan on a new machine creates Flatpak state, against D-01 and D-08.
**How to avoid:** a temporary `XDG_CACHE_HOME`, and no `--user` call without an existing repository.
**Warning signs:** the fake home in an end-to-end test is not empty after the scan.

### Pitfall 4: Volatile names change the digest
**What goes wrong:** two unchanged scans differ, failing A1.
**How to avoid:** drop transient units and keep time, duration and diagnostics outside the canonical records.

### Pitfall 5: One duplicate key fails the whole report
**What goes wrong:** `project_capture` returns `DuplicateInstallation` for the entire capture [VERIFIED: src/records/model.rs:298-300].
**Why it happens:** two versions of a formula, or an alias link.
**How to avoid:** each collector merges duplicates before projection and reports `partial` for a conflict it cannot merge.

### Pitfall 6: Unknown revisions disappear from records
**What goes wrong:** items with `RevisionEvidence::Unknown` are left out of the records and appear only as a diagnostic [VERIFIED: src/records/model.rs:304-308].
**How to avoid:** use `Observed(state)` with an explicit unknown field inside the state when the item itself was seen. Reserve `Unknown` for unreadable state.

### Pitfall 7: Filesystem collectors can also hang
**What goes wrong:** a stalled network mount or a named pipe blocks a read. The process timeout does not apply.
**How to avoid:** check that a file is regular before opening it, cap the read, and collect each thread's result with `recv_timeout`. Abandoned threads end with the process.

### Pitfall 8: Enabling `records` in production adds warnings
**What goes wrong:** retention and export code is unused outside tests and triggers `dead_code`.
**How to avoid:** keep `fixtures` and its helpers behind `cfg(test)` and allow unused items narrowly.

### Pitfall 9: New unit tests may not run in CI
**What goes wrong:** the property workflow runs `--test '*_properties'` and `records::fixtures::` only [VERIFIED: .github/workflows/property-tests.yml, both run steps]. Tests under `scan::` would not run there.
**How to avoid:** add a step for `scan::` with the same nonzero-pass guard.

## Code Examples

### Reading only approved receipt fields

```rust
#[derive(serde::Deserialize)]
struct Receipt {
    installed_on_request: Option<bool>,
    installed_as_dependency: Option<bool>,
    source: Option<ReceiptSource>,
}
#[derive(serde::Deserialize)]
struct ReceiptSource {
    tap: Option<String>,
}
```

### Synthetic fixtures

```json
{"deployments":[{"booted":true,"requested-packages":["example-tool"],"requested-local-packages":["example-local-1.2.3-1.x86_64"],"requested-base-removals":[]}]}
```

```json
[{"unit_file":"example-sync.timer","state":"enabled","preset":"disabled"},{"unit_file":"example-job.service","state":"static","preset":null}]
```

```text
org.example.Editor<TAB>1.2.0<TAB>stable<TAB>x86_64<TAB>example-remote
```

## State of the Art

| Old approach | Current approach | Impact |
|--------------|------------------|--------|
| `brew bundle dump` or `brew list` in `docs/host-probes.md` | Read receipts | No writes and much faster |
| `installed_as_dependency` always present | Often missing in current receipts | Must be optional |
| `flatpak list` text only | `--json` available in 1.18.6 | Optional for a later version |

## Assumptions Log

| # | Claim | Section | Risk if wrong |
|---|-------|---------|---------------|
| A1 | The configuration and directory lists are a useful start | Configuration and directories | Missing or unwanted entries, easy to change |
| A2 | Timeouts, size caps, depth 4 and 20,000 entries suit most hosts | Pattern 2, Project manifests | Extra `partial` results on large or slow hosts |
| A3 | Homebrew on Linux belongs to `system` scope because its prefix is shared | Homebrew | Changing scope later changes identity in saved scans |
| A4 | `node --version` prints `vX.Y.Z` | System python and node | Version reported as unknown |
| A5 | Entries in `requested-base-removals` are strings. The array was empty when probed | rpm-ostree | Handle other types as malformed |
| A6 | Older Flatpak releases may lack `--json` | Flatpak | None, the tab form is used |
| A7 | The daemons treat these queries as reads. Their internals were not traced | Collector contracts | Low, both are status queries in their manuals |
| A8 | Homebrew receipt and mise directory layouts stay stable | Homebrew, mise | Collector reports `partial` or `failed` |

## Open Questions (RESOLVED)

1. **How will edited preferences be detected?** RESOLVED: out of scope here under D-04. ROADMAP.md assigns A2 to Phase 11. Plan 08-10 documents the gap.
   - What we know: A2 needs an edited preference to appear as a change. D-04 forbids a digest of unscreened content, so this phase records presence only.
   - What's unclear: which later phase adds a screened digest or an approved field reader.
   - Recommendation: keep D-04. Record the gap for Phase 9 or 11 planning.

2. **Should the template form of a unit name replace its instance?** RESOLVED: yes, except autostart. Recorded as an [auto] decision in STATE.md.
   - What we know: instance names can encode private paths or accounts.
   - What's unclear: whether the operator wants to see their own instances.
   - Recommendation: withhold them now. Showing more later is easier than removing it.

3. **Does reading files satisfy D-07?** RESOLVED: yes, with their own time, size and entry limits. Recorded as an [auto] decision in STATE.md.
   - What we know: D-07 describes a bounded process per collector. D-08 rules out the CLI for Homebrew, rustup listing and mise.
   - Recommendation: read D-07 as requiring isolation and bounds. Give file collectors their own time, size and entry limits.

## Environment Availability

| Dependency | Required by | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| rpm-ostree | Layers | ✓ | 2026.3 | `unsupported` coverage |
| Flatpak | Applications | ✓ | 1.18.6 | `unsupported` coverage |
| systemctl | User services | ✓ | 262 | `unsupported` coverage |
| Homebrew files | Tools | ✓ | — | `unsupported` coverage |
| rustup and mise directories | Runtimes | ✓ | — | `unsupported` coverage |
| System python3 | Runtimes | ✓ | 3.15.3 | `unsupported` coverage |
| System node | Runtimes | ✗ | — | mise shim only, so `unsupported` is the correct result |
| Rust and cargo-nextest | Build and tests | ✓ | 1.100.1, 0.9.154 | — |

**Missing dependencies with no fallback:** none.
**Missing dependencies with fallback:** system node. Test it with a fake executable.

CI runs on Ubuntu, so it has no Fedora tools. Tests must use fakes and never require these programs.

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Rust tests with cargo-nextest 0.9.154 and proptest 1.11.0 |
| Config file | `.config/nextest.toml` |
| Quick run command | `cargo nextest run --bin ude --no-tests=fail -E 'test(scan::)'` |
| Full suite command | `cargo nextest run` |

Allow for build time. A cold build of the tests took several minutes. Later runs took seconds.

### Phase Requirements → Test Map

| Req ID | Behavior | Type | Automated command | File exists? |
|--------|----------|------|-------------------|--------------|
| SCAN-01 | Each parser accepts its synthetic shape and rejects malformed input | unit | `cargo nextest run --bin ude --no-tests=fail -E 'test(scan::parse::)'` | ❌ Wave 0 |
| SCAN-01 | A scan of a synthetic home returns every class | integration | `cargo nextest run --test e2e_lifecycle --no-tests=fail -E 'test(scan_)'` | ❌ Wave 0 |
| SCAN-01 | A scan leaves the synthetic home and working directory unchanged | integration | same | ❌ Wave 0 |
| SCAN-02 | Exclusion wins, unknown names exit 2, excluded scopes stay visible | integration | same | ❌ Wave 0 |
| SCAN-02 | Denied, missing, malformed, oversized and hung sources affect only their own scope | unit | `cargo nextest run --bin ude --no-tests=fail -E 'test(scan::isolation::)'` | ❌ Wave 0 |
| SCAN-02 | An unreadable Flatpak installation is never complete | unit | same | ❌ Wave 0 |
| A1, A3 | Order does not change bytes. Incomplete coverage never confirms removal. Restoring access restores results | property | `cargo nextest run --test phase08_properties --no-tests=fail` | ❌ Wave 0 |
| A9 | A sensitive marker is absent from text, JSON, digest input and errors. Counts and coverage agree | property | same | ❌ Wave 0 |
| D-10 | v1 bytes and digest unchanged | unit | `cargo nextest run --bin ude --no-tests=fail -E 'test(records::fixtures::)'` | ✅ |
| D-07 | Output over the limit is flagged even with exit 0 | unit | `cargo nextest run --bin ude --no-tests=fail -E 'test(process::)'` | ❌ new cases |

### Test design notes

- Put fake executables in a temporary directory that is the only PATH entry. Set `HOME`, all XDG variables and the Homebrew prefix to temporary paths. `taxonomy_command` in `tests/e2e_lifecycle.rs` already isolates the home variables.
- Place the fake tools outside the fake home, or the shim filter will reject them.
- Give each fake a marker file. Assert that fake `brew`, `mise` and `rustup` are never run.
- Include failing controls: remove the Flatpak check and confirm the denied test fails. Bypass the projection and confirm the marker test fails.
- Permission tests do not work as root. Skip or detect that case explicitly.

### Manual check

Run one release-build scan on the Fedora host. Record total time, coverage statuses and exit code. Do not save or commit the output. Run it twice and compare digests.

### Sampling Rate

- **Per task commit:** the quick command for the module changed
- **Per wave merge:** `cargo nextest run`
- **Phase gate:** full suite green before `/gsd-verify-work`

### Wave 0 Gaps

- [ ] `tests/phase08_properties.rs` for ordering, coverage and privacy
- [ ] `src/scan/` test modules and a fake-host helper
- [ ] A CI step for `scan::` with a nonzero-pass guard

## Security Domain

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | No accounts. Prompts are disabled |
| V3 Session Management | no | — |
| V4 Access Control | yes | Current user only. No elevation. Denied access becomes coverage |
| V5 Input Validation | yes | Typed parsing, `SafeId`, size limits, clap |
| V6 Cryptography | limited | Existing `sha2` over the safe projection only |

### Known Threat Patterns

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Project or global tool configuration runs code during a scan | Elevation of Privilege | Read files, run from `/`, clear the environment, reject shims |
| Secret embedded in a name or error message | Information Disclosure | Field allowlists, `SafeId`, sanitizer, no raw stderr |
| Terminal escape codes in tool output | Spoofing | Printable ASCII only |
| Endless output, hung tool or huge tree | Denial of Service | Output cap, timeout, group kill, walk limits |
| Links leading outside an approved root | Information Disclosure | `symlink_metadata` and no link following |
| Tool name starting with a dash passed to `rpm` | Tampering | Validate names and place `--` before them |

## Sources

### Primary
- Live source: `src/process.rs`, `src/records/`, `src/taxonomy/`, `src/cli/mod.rs`, `src/main.rs`, `src/sanitizer/mod.rs`, `tests/phase07_properties.rs`, `.github/workflows/`
- Sandboxed probes on the target host and a scratch prototype, 2026-12-24
- Local manuals: `rpm-ostree(1)`, `systemctl(1)`, `systemd.unit(5)`, `flatpak-list(1)`

### Secondary
- https://mise.jdx.dev/templates.html — `exec()`, trust and `MISE_SAFE`
- https://mise.jdx.dev/dev-tools/shims.html — automatic installation by shims
- https://rust-lang.github.io/rustup/concepts/toolchains.html — toolchain names and links
- https://rust-lang.github.io/rustup/environment-variables.html — `RUSTUP_HOME`, `RUSTUP_AUTO_INSTALL`
- https://docs.brew.sh/Manpage — `--installed-on-request`

The project tooling rates fetched web pages LOW on their own. The safety claims above rest on the probes.

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH, no additions
- Collectors: HIGH for tested behavior on this host, MEDIUM across other versions
- Record model: HIGH, prototype passed the existing tests
- Limits and allowlists: MEDIUM, proposals to measure

**Research date:** 2026-12-24
**Valid until:** 2027-01-23. Recheck mise and Homebrew behavior sooner if either is upgraded.
