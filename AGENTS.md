# Eidetic — Agent Guidelines & System Context

This document provides operating context, architecture contracts, and boundary constraints for AI agents interacting with `eidetic`.

---

## 1. Project Mission & Dual Mandate

The [v.1 candidate PRD](docs/PRD-v0.1.md) describes the broader cross-platform product direction. The Rust CLI is named Eidetic and follows the [implementation contract](docs/SPECIFICATION.md). The original Fedora scope below is the first inventory target. Treat the example ledger queries as proposed interfaces until implemented.

**Eidetic** is a local system state monitoring and customization ledger designed for Fedora Atomic / Aurora Linux.
Its purpose is to passively track, ledger, and surface system modifications over time:
1. **Directories**: Created, modified, and deleted across monitored scopes.
2. **Packages**: Installed, upgraded, and removed across a split package stack:
   - `rpm-ostree` (OS layer / requested packages)
   - `flatpak` (Desktop GUI applications, system & user remotes)
   - `brew` (CLI developer tools in `/home/linuxbrew/.linuxbrew`)
3. **Systemd Units**: Services, timers, and path units created, enabled, modified, or retired across:
   - User units (`~/.config/systemd/user/`)
   - System units (`/etc/systemd/system/`)

### The Dual Mandate
The resulting state repository MUST be:
* **Queryable by AI Agents:** Zero-friction programmatic querying via SQL (`sqlite3`), structured JSON outputs, or deterministic CLI tools with low context-token overhead.
* **Readable & Auditable by Humans:** Human-friendly Git-diffable Markdown ledger files, chronological journals, or lightweight local dashboard surfaces.

---

## 2. Host System Constraints (CRITICAL)
Agents operating in this repository MUST respect these immutable host environment properties:
* **OS Distribution:** Immutable Fedora Atomic (Kinoite / Aurora / uBlue base).
* **Package Management Rule:** **NEVER suggest or attempt `dnf` commands.** The host root `/usr` is read-only. Package changes occur via `rpm-ostree`, `flatpak`, or `brew`.
* **Privilege Boundaries:**
  - Non-root inspection: `rpm-ostree status --json`, `flatpak list`, `systemctl --user list-unit-files` run non-root.
  - Homebrew: `brew` commands run non-root but are not read-only. Even listings and `brew --version` can write files. For inspection, read the `INSTALL_RECEIPT.json` files below the Homebrew prefix instead.
  - Root-restricted commands: `ostree admin config-diff`, system `auditctl`, and direct `/etc/systemd/system` alterations require root. The agent MUST NOT prompt or block on interactive password prompts.
* **Chezmoi / Bitwarden Isolation:** The host user uses `chezmoi` for dotfiles. Headless audits must never run commands that lock waiting on Bitwarden / credential prompts (e.g., must pass `--skip-secrets` when calling `chezmoi status`).
* **Agent Harness Sync:** Antigravity Desktop (`~/.gemini/antigravity`) and Antigravity CLI (`~/.gemini/antigravity-cli`) share conversation and brain payloads via unified symlinks, with index metadata synced bidirectionally via `agy-sync-sessions` (and the `antigravity-session-sync` skill).

---

## 3. Querying Contract for Agents
When an agent is tasked with answering questions about the system state:
* If querying SQLite: Query the local ledger directly via structured read-only SQL:
  ```bash
  sqlite3 -json ./data/eidetic.db "SELECT timestamp, entity_type, action, name, details FROM events ORDER BY timestamp DESC LIMIT 20;"
  ```
* If querying Markdown reports: Inspect `./ledger/` or `./manifests/` using bounded line ranges or `rg`.
* Avoid parsing raw unbounded system logs (`journalctl` / `audit.log`) in the primary conversation context.

## 4. Workspace Ownership

Keep `workspace/denniyahh` checked out at the repository root. Commit `.planning/` and machine-specific environment and agent configuration only on `workspace/denniyahh`. Use linked worktrees for isolated implementation, and keep work intended for `develop` free of workspace files. Before starting a workflow that commits planning artifacts, check which branch will receive those commits.
