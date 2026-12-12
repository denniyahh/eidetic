# Host Probe Specifications (Fedora Atomic / Aurora)

This document catalogs the verified, non-root inspection commands on this host and their exact data structures.

---

## 1. Operating System Layer: `rpm-ostree`
* **Command:** `rpm-ostree status --json`
* **Privilege:** Non-root
* **Target Filter:** Active booted deployment (`.deployments[] | select(.booted == true)`)
* **Key Fields to Extract:**
  * `requested-packages`: Array of packages explicitly layered by the user (e.g. `["gcc", "make", "extra-cmake-modules", ...]`).
  * `requested-local-packages`: Array of locally layered RPMs (e.g. `["veracrypt-1.26.29-1.x86_64"]`).
  * `requested-base-removals`: Array of base image packages removed.
  * `container-image-reference`: The booted image reference (e.g. `ostree-image-signed:docker://ghcr.io/ublue-os/aurora-dx:latest`).
  * `version`: Version string.
  * `checksum`: Commit hash.

---

## 2. Desktop Applications: `flatpak`
* **Command:** `flatpak list --app --columns=application,version,branch,origin,installation`
* **Privilege:** Non-root
* **Format:** Tab-separated tabular data (or JSON via script wrapper).
* **Key Fields:**
  * `application`: Reverse-DNS application ID (e.g. `com.discordapp.Discord`, `com.bitwarden.desktop`).
  * `version`: Installed application version.
  * `origin`: Remote repo (e.g. `flathub`, `fedora`).
  * `installation`: Scope (`system` vs `user`).

---

## 3. CLI Toolchains: Homebrew (Linuxbrew)
* **Binary Path:** `/home/linuxbrew/.linuxbrew/bin/brew`
* **Command:** `brew bundle dump --file=-` or `brew list --versions`
* **Privilege:** Non-root
* **Key Outputs:**
  * Formulae list and version strings.
  * Casks (if applicable on Linux).

---

## 4. Service Units: `systemd`

### A. User Services & Timers
* **Unit Directory:** `~/.config/systemd/user/`
* **Command:** `systemctl --user list-unit-files --state=enabled,generated,linked --no-legend`
* **Privilege:** Non-root
* **Monitored Lifecycle:**
  * Unit creation: New `.service` or `.timer` created in `~/.config/systemd/user/`.
  * Unit enablement: Symlinks created in `~/.config/systemd/user/default.target.wants/` or `timers.target.wants/`.
  * Unit retirement: Unit disabled, masked, or deleted.

### B. System Services & Timers
* **Unit Directory:** `/etc/systemd/system/`
* **Command:** `systemctl list-unit-files --state=enabled --no-legend`
* **Privilege:** Non-root to query list; root required to modify.

---

## 5. Existing Machine Baseline Reference
The host currently maintains a point-in-time bootstrap reference in `~/bootstrap/aurora-rebuild/`:
* `Brewfile`: Manifest of brew packages.
* `flatpaks.txt`: Flatpak application IDs.
* `rpm-ostree.txt`: Layered package and removal blocks.
* `systemd-user-enabled.txt`: List of enabled user units.
* `aurora-image.txt`: Base container image reference.

`eidetic` builds upon this existing foundation by turning static text snapshots into a continuous, timestamped delta history.
