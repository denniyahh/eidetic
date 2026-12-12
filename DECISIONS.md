# Project Decisions & Status Tracker

This file documents settled decisions, deferred choices, and pending action items for `eidetic`.

---

## 1. Operator Decision Log

| Date | Item | Status | Summary / Direction |
| :--- | :--- | :--- | :--- |
| **2026-10-06** | **Core Architecture Selection** | **DEFERRED** | Operator explicitly deferred choosing between Option 1 (Hybrid SQLite + Markdown), Option 2 (Osquery), and Option 3 (Declarative/Ansible). Research and trade-offs documented in [`SPECIFICATION.md`](SPECIFICATION.md). |
| **2026-10-06** | **Directory Monitoring Boundaries** | **PENDING** | Depends on architecture choice. Proposed candidates: `~/Github/*`, `~/.config/*`, `~/.local/bin/*`, `~/Applications/*`. Exclusions: caches, build targets, lockfiles. |
| **2026-10-06** | **Triggering / Execution Cadence** | **PENDING** | Candidates: systemd user timer (periodic) vs. reactive shell wrappers vs. ad-hoc CLI invocation. |

---

## 2. Invariants & Fixed Constraints (Settled)

* **Host System Platform:** Fedora Atomic (Aurora / Kinoite). Root `/usr` is immutable.
* **Package Management Rule:** Never use `dnf`. All host packages go through `rpm-ostree`, `flatpak`, or `brew`.
* **Credential Safety:** Any background tooling querying dotfiles/manifests must pass `--skip-secrets` to prevent deadlocking on Bitwarden/keychain master password prompts.
* **Dual Mandate:** Must remain directly queryable by AI agents (structured SQL/JSON) AND by human operators (diffable Git Markdown).
* **Harness Independence:** The project and its query interface must run as standalone CLI / local utilities, independent of whether the operator runs Antigravity Desktop or Antigravity CLI.
