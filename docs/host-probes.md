# Host Probe Specifications (Fedora Atomic / Aurora)

This document catalogs the verified, non-root inspection commands on this host and their exact data structures.

---

## 1. Operating System Layer: `rpm-ostree`
* **Command:** `rpm-ostree status --json --booted`. Without `--booted` the output also holds the other deployments and is about twice as large.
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
* **Commands:** one for each installation, so that a failure in one does not hide the other:
  * `flatpak list --app --system --columns=application,version,branch,arch,origin`
  * `flatpak list --app --user --columns=application,version,branch,arch,origin`
* **Privilege:** Non-root
* **Format:** Tab-separated, one row per application, no header when piped.
* **Check directory access first:** the tool exits 0 with no rows and no message when it cannot read an installation. An empty result only means "no applications" when `/var/lib/flatpak/app` (system) or `~/.local/share/flatpak/app` (user) can be read. Compare the row count with the `app/<id>/<arch>/<branch>/active` entries there.
* **Writes:** the commands write to the cache directory, so set `XDG_CACHE_HOME` to a temporary directory. Without `~/.local/share/flatpak/repo`, do not run the user command, because it creates a repository.
* **Key Fields:**
  * `application`: Reverse-DNS application ID (e.g. `org.example.Editor`).
  * `version`: Installed application version. It can be empty.
  * `branch` and `arch`: Tell apart several installs of one application.
  * `origin`: Name of the remote (e.g. `example-remote`).

---

## 3. CLI Toolchains: Homebrew (Linuxbrew)
* **Do not run `brew`.** Every command tried wrote to disk, even listings and `brew --version`.
* **Source:** `INSTALL_RECEIPT.json` files below the prefix, `/home/linuxbrew/.linuxbrew` by default:
  * Formulae: `Cellar/<formula>/<version>/INSTALL_RECEIPT.json`
  * Casks: `Caskroom/<token>/.metadata/INSTALL_RECEIPT.json`
* **Privilege:** Non-root
* **Key Fields:**
  * `installed_on_request`: Whether the user asked for it.
  * `installed_as_dependency`: Often missing. Treat that as unknown.
  * `source.tap`: The tap it came from.
* Skip a link in `Cellar` that leads to another entry there. A renamed formula leaves one to its new name. A link that leads elsewhere stands for something that is not listed. A receipt can be missing, and its other fields hold paths and build details.

---

## 4. Service Units: `systemd`

### A. User Services & Timers
* **Unit Directory:** `~/.config/systemd/user/`
* **Command:** `systemctl --user --no-ask-password --no-pager --output=json list-unit-files --type=service,timer,path,socket`
* **Format:** A JSON array of objects with `unit_file`, `state` and `preset`. `preset` can be null.
* **Failure:** Without `XDG_RUNTIME_DIR` or a user bus it exits 1 and prints nothing.
* **Instance names can be private:** the part between `@` and the unit type can hold a path or an account. Keep only the template, such as `example@.service`.
* **Privilege:** Non-root
* **Monitored Lifecycle:**
  * Unit creation: New `.service` or `.timer` created in `~/.config/systemd/user/`.
  * Unit enablement: Symlinks created in `~/.config/systemd/user/default.target.wants/` or `timers.target.wants/`.
  * Unit retirement: Unit disabled, masked, or deleted.

### B. System Services & Timers
*Outside Phase 08. `eidetic scan` does not read system units.*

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
