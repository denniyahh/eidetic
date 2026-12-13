# Eidetic 🧠

> An auditable customization ledger and state-tracking system for developer workstations on immutable Linux (Fedora Kinoite / Aurora).

Eidetic passively monitors and documents intentional system customizations—directory structures, package lifecycles, and systemd units—creating a single, unified source of truth queryable by both human engineers and AI coding agents.

---

## The Dual Mandate

1. **AI-Agent Queryable:** Expose clean, structured, low-token interfaces (`sqlite3 -json`, concise CLI outputs) so AI agents can instantly answer questions like:
   * *"When was package X installed?"*
   * *"What user systemd timers were added in the past month?"*
   * *"What project directories were created or retired recently?"*
2. **Human Auditable:** Maintain clean, Git-versioned Markdown ledgers and diffs that can be reviewed in a browser or terminal without needing a heavy database server.

---

## Monitored Surfaces

* **OS Packages (`rpm-ostree`):** Requested layered packages, overrides, and local replacements on top of the base image.
* **Desktop Applications (`flatpak`):** System and user-scoped desktop applications.
* **CLI Toolchains (`brew`):** Homebrew packages and casks managed in Linuxbrew.
* **Systemd Units (`systemctl`):** Custom user services/timers (`~/.config/systemd/user/`) and system services (`/etc/systemd/system/`).
* **Filesystem Structures:** Tracked additions and removals across specified directory scopes (e.g., `~/Github`, `~/.config`, `~/Applications`).

---

## Documentation Index

* [System Specification & Architecture](../SPECIFICATION.md): Tool evaluation, architectural options, open decision items, and technical hazards.
* [Agent Guidelines](../AGENTS.md): AI agent operational rules, querying standards, and Fedora Atomic constraints.

---

## Project Status

- [x] Initial research & tooling landscape evaluation (Osquery, etckeeper, auditd, AIDE, chezmoi)
- [x] Repository initialization & architectural specification
- [ ] Operator decision on core architecture (Option 1: Hybrid SQLite + Markdown vs. alternatives)
- [ ] Prototype collector implementation (non-root package & systemd delta collectors)
- [ ] Schema definition & SQLite event store setup
- [ ] Markdown ledger generator & git auto-sync
