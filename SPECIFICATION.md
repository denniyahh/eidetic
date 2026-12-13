# Eidetic System Specification & Architecture

## 1. Overview & Problem Statement
On a customized developer workstation—particularly on an immutable Linux OS like Fedora Kinoite/Aurora—customizations accumulate across multiple disparate systems:
* Layered OS packages via `rpm-ostree`
* Flatpak desktop apps
* CLI toolchains via Linuxbrew
* User and system systemd services & timers
* Ad-hoc project, cache, and configuration directories

Existing tools (AIDE, auditd, etckeeper, osquery) either focus narrowly on single aspects (security file hashes, kernel syscall audits, traditional `/etc` tracking) or fail to understand the hybrid package/container model of Fedora Atomic.

**Eidetic** bridges this gap by acting as an auditable memory system (a "state ledger") that records what was modified, added, or retired, providing instant situational awareness to both the machine owner and AI coding assistants.

---

## 2. Research Findings: Existing Tooling Evaluation

| Tool / Ecosystem | Evaluated Capabilities | Deficiencies for Dual Mandate on Fedora Atomic |
| :--- | :--- | :--- |
| **Osquery** | SQL query engine for OS state (`systemd_units`, `rpm_packages`, `file_events`, `brew`) | No out-of-the-box knowledge of `rpm-ostree` layered packages vs. base image. No native `flatpak` table. Continuous FIM daemon is noisy. |
| **Etckeeper** | Automated Git commits for `/etc` | Scoped only to `/etc`. Blind to user home directory (`~`), user systemd units, Homebrew, and Flatpaks. |
| **AIDE / Tripwire** | Cryptographic filesystem integrity checks | Operates strictly on raw file hashes/inodes. No semantic concept of "package installed" or "systemd timer retired". Text-diff outputs are difficult for LLMs to query cleanly. |
| **Linux Audit Subsystem (`auditd`)** | Kernel syscall auditing (`mkdir`, `rmdir`, `unlink`) | Requires root; extremely verbose/noisy; logs low-level syscalls rather than high-level developer customizations. |
| **Chezmoi** | Dotfile & template management via Git | Excellent for intended files, but passive: does not record ad-hoc directory deletions, package installations, or retired systemd timers. |
| **Aconfmgr** | Tracks untracked packages, files, services | Hard-locked to Arch Linux and `pacman`. |

**Conclusion:** No existing open-source tool natively synthesizes the hybrid package stack (`rpm-ostree` + `flatpak` + `brew`), dual systemd scopes (`user` + `system`), and directory lifecycle into an agent-queryable interface.

---

## 3. Architecture Proposals

### Option 1 (Recommended): Lightweight Hybrid Ledger (SQLite + Git Markdown)
* **Ingestion:** A small daemon or periodic systemd timer invokes non-root snapshot collectors:
  * `rpm-ostree status --json` -> requested packages & local overlays
  * `flatpak list --columns=application,version,origin,installation` -> desktop packages
  * `brew bundle dump` -> Homebrew CLI tools
  * `systemctl --user list-unit-files` + `/etc/systemd/system/` -> enabled/active services & timers
  * Monitored directory diffs (hash or inode tracking of specified user paths)
* **Storage Engine:**
  * **Primary (Machine/Agent):** Local SQLite database (`./data/eidetic.db`) storing structured event history (`timestamp`, `entity_type`, `action`, `identifier`, `payload_json`).
  * **Secondary (Human/VCS):** Auto-generated Markdown ledgers (`./ledger/LATEST.md`, `./ledger/CHANGELOG.md`) committed to Git.
* **Why it wins:**
  * Zero daemon bloat: runs in milliseconds via systemd timer or shell hooks.
  * AI agents can query precise slices with zero token waste via `sqlite3 -json`.
  * Humans can view diffs, git blame, and markdown logs natively in GitHub/GitLab.

### Option 2: Osquery + Custom Extensions
* Deploy `osqueryd` on the host to monitor file events, Homebrew, and systemd units.
* Write custom osquery extensions (in Go or Python) to parse `rpm-ostree` and `flatpak`.
* **Drawbacks:** Substantial operational overhead; requires running a daemon with elevated permissions; lacks high-level semantic event logging out of the box.

### Option 3: Full Declarative Migration (Ansible / Nix / Home-Manager)
* Redefine the machine completely as code. Audit drift using dry-run playbooks (`ansible-playbook --check`).
* **Drawbacks:** Does not passively capture ad-hoc changes as they happen during daily development; high behavioral friction.

---

## 4. Open Decision Points (Operator Action Required)

The following items must be explicitly determined before implementation commences:

1. **Architecture Selection:** Confirm whether to proceed with **Option 1 (Hybrid SQLite + Git Markdown)** or an alternative.
2. **Directory Monitoring Boundaries:**
   * Which directory scopes should be tracked for creation/deletion? (e.g., `~/Github/*`, `~/.config/*`, `~/.local/bin/*`, `~/Applications/*`).
   * Should scratch/cache directories (`~/.cache`, `node_modules`, `target/`) be strictly ignored by pattern?
3. **Execution Cadence:**
   * **Periodic:** Background systemd timer running every N hours / daily.
   * **Reactive / Hooked:** Post-command shell wrapper or filesystem watcher (`inotify`/`path` units).
   * **Hybrid:** Snapshot on boot/daily + manual CLI command (`eidetic record "added new project"`).

---

## 5. Technical Hazards & Awareness Items

1. **Root vs. Non-Root Boundaries:**
   * `ostree admin config-diff` requires root (`sudo`).
   * `rpm-ostree status --json`, `flatpak list`, `brew`, and `systemctl --user` run non-root.
   * **Policy:** Eidetic collectors should execute as the regular user by default, only requesting root elevation if explicitly configured for system-level `/etc` deep diffs.
2. **Credential & Password Prompt Deadlocks:**
   * Any integration touching `chezmoi` must pass `--skip-secrets` when Bitwarden/keychain sessions are locked to avoid hanging unattended scripts.
3. **Storage & Token Economy:**
   * Raw log dumps bloat agent context windows. Eidetic MUST compute semantic deltas (e.g., `ACTION: PACKAGE_ADDED, NAME: gcc`) rather than dumping full multi-megabyte package catalogs into prompt queries.
