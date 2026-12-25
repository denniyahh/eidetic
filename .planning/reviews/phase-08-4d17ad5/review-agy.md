## CONFIRMED

### 1. [blocking] Uncanonicalized `$HOME` bypasses `root-too-broad` and walks `/var/home`

- **Location:** [src/scan/projects.rs](src/scan/projects.rs#L74-L78), [src/scan/projects.rs](src/scan/projects.rs#L120-L127)
  ```rust
  // When the home cannot be resolved, no resolved root can lead into it.
  let home = fs::canonicalize(home).unwrap_or_else(|_| home.clone());
  ```
  ```rust
  fn usable_root(root: &Path, home: &Path) -> Result<PathBuf, CoverageReason> {
      let unreadable = |error: io::Error| FileIssue::from(error).directory_reason();
      let root = fs::canonicalize(root).map_err(unreadable)?;
      if home.starts_with(&root) {
          return Err(CoverageReason::RootTooBroad);
      }
      fs::read_dir(&root).map_err(unreadable)?;
      Ok(root)
  }
  ```
- **Concrete input/state:** On Fedora Atomic (`/home` is a symlink to `/var/home`), `HOME=/home/alice`, and `/var/home/alice` is absent or unmounted (the same unmounted-home scenario handled in `presence::check_home`), while `/var/home/bob/private-repo/Cargo.toml` exists. The user runs `ude scan --root /home` or `ude scan --root /var/home` (or runs `ude scan` with working directory `/home` or `/var/home`).
- **Wrong outcome:** `fs::canonicalize("/home/alice")` returns `Err(NotFound)`, so `home` stays `/home/alice`. `usable_root` canonicalizes `/home` (or `/var/home`) to `/var/home`. `Path::new("/home/alice").starts_with("/var/home")` is `false`. The comment's claim ("When the home cannot be resolved, no resolved root can lead into it") is false: `usable_root` accepts `/var/home` and `find_manifests` walks `/var/home` to depth 4, exposing other users' names and private directories as `<root-1>/bob/private-repo/Cargo.toml` under `status: "complete"`.
- **Suggested fix:** Require `home` to exist and canonicalize (via `presence::check_home(env)` and `fs::canonicalize(home)`), failing `projects` with `HomeUnknown` / `AccessDenied` / `ItemsUnreadable` instead of falling back to an uncanonicalized `home` path.

---

### 2. [blocking] Dangling `~/.local/share/flatpak` symlink produces a false `complete` with 0 user Flatpaks

- **Location:** [src/scan/packages.rs](src/scan/packages.rs#L266-L277), [src/scan/packages.rs](src/scan/packages.rs#L306-L312), [src/scan/host.rs](src/scan/host.rs#L264-L272)
  ```rust
  fn has_applications_to_list(installation: &Path, scope: LiveScope) -> Result<bool, CoverageReason> {
      let needed = if scope == LiveScope::System {
          installation.to_path_buf()
      } else {
          installation.join("repo")
      };
      match list_dir(&needed, MAX_ENTRIES) {
          Ok(_) => Ok(true),
          Err(FileIssue::Missing) => Ok(false),
          Err(issue) => Err(issue.directory_reason()),
      }
  }
  ```
  ```rust
  let apps = installation.join("app");
  let ids = match list_dir(&apps, MAX_ENTRIES) {
      Ok(listing) => listing.names(EntryKind::Directory, reasons).0,
      Err(FileIssue::Missing) => Vec::new(),
      Err(issue) => return Err(issue.directory_reason()),
  };
  ```
- **Concrete input/state:** `flatpak` is on `PATH`, and `~/.local/share/flatpak` (or `$FLATPAK_USER_DIR`) is a dangling symlink (e.g., pointing to an unmounted volume `/mnt/data/flatpak`).
- **Wrong outcome:** Both `list_dir(&installation.join("app"))` and `list_dir(&installation.join("repo"))` call `fs::read_dir` (returns `NotFound`) and then `fs::symlink_metadata` on the *child* path (`.../app` or `.../repo`), which also returns `NotFound` because `lstat` fails while traversing the dangling parent symlink. Both calls return `Err(FileIssue::Missing)`. `deployed_applications` returns `Ok(vec![])`, `has_applications_to_list` returns `Ok(false)`, `listed == on_disk` (`[] == []`), and `flatpak/user` returns `Collected::complete(vec![])` — claiming complete evidence that zero user Flatpak apps exist (which `compare_captures` treats as confirmed removals). Note: `flatpak_absent_system_installation_is_not_run` only tests a dangling symlink on `SYSTEM` (`installation` itself is passed to `list_dir`), never on `USER`. The same dangling-parent issue also causes `rustup` (`~/.rustup -> /unmounted`) and `mise` (`~/.local/share/mise -> /unmounted`) to report `unsupported (provider-missing)` instead of `failed (items-unreadable)`.
- **Suggested fix:** Check `installation` itself with `list_dir(&installation, 1)` (or check `symlink_metadata(&installation)` / `metadata(&installation)`) before probing child paths: return `Failed(ItemsUnreadable)` if `installation` is a dangling symlink or non-directory, and do the same for `$RUSTUP_HOME` / `~/.rustup` and `$MISE_DATA_DIR` / `~/.local/share/mise`.

---

### 3. [blocking] `rpm -q` exits with the count of missing names, wiping all `rpm-ostree` versions when 2+ requests are capabilities

- **Location:** [src/scan/packages.rs](src/scan/packages.rs#L146-L156), [src/scan/packages.rs](src/scan/packages.rs#L201-L216)
  ```rust
  let call = ToolCall {
      program: &program,
      args: &args,
      limit: CALL_LIMIT,
      extra_env: &[],
      // One unknown name gives exit 1.
      accepted_exits: &[0, 1],
  };
  let output = run_tool(env, budget, &call).ok()?;
  parse::rpm_rows(&output).ok()
  ```
- **Concrete input/state:** A Fedora Atomic machine whose `requested-packages` contains two or more virtual provides/capabilities rather than exact package names (e.g., `["docker-compose", "python3-pip", "htop"]` where two are provided by other packages).
- **Wrong outcome:** Real `rpm -q` returns the *count* of packages not found as its exit status (here `2`, up to `255`). Because `accepted_exits` is `&[0, 1]`, `run_tool` returns `Err(ProviderError)`, `installed_versions` returns `None`, **every** layered package (including `htop`) gets `versions: "unknown"`, and `rpm-ostree/system` drops to `partial (version-unavailable)`. This contradicts [docs/SPECIFICATION.md](docs/SPECIFICATION.md#L322) ("Requested names that are no package: a request can name something that a package provides. `rpm` does not know a version for such a name, so it is listed with an unknown version and the row stays `complete`"). `rpm_ostree_unknown_name_keeps_item` only mocks a single unknown name with `exit 1`.
- **Suggested fix:** Because `with_versions` already requires every queried name to appear in either `answer.versions` or `answer.not_installed` (so a broken RPM DB or bad invocation still fails the `answered` check), accept exit codes `0..=255` (or verify `exit == answer.not_installed.len().min(255) as i32`) when parsing `rpm -q` output.

---

### 4. [important] Arch- or EVR-qualified `rpm-ostree` requests never match `rpm -q` output, dropping versions and marking the row `partial`

- **Location:** [src/scan/packages.rs](src/scan/packages.rs#L51), [src/scan/packages.rs](src/scan/packages.rs#L149-L169), [src/scan/parse.rs](src/scan/parse.rs#L115-L119)
  ```rust
  const RPM_FORMAT: &str = r"%{NAME}\t%{EPOCHNUM}:%{VERSION}-%{RELEASE}\t%{ARCH}\n";
  ```
  ```rust
  if let [name, version, _arch] = fields[..] {
      let versions = answer.versions.entry(name.into()).or_default();
      versions.push(version.into());
  }
  ```
- **Concrete input/state:** A user installs a multilib or version-qualified package such as `rpm-ostree install glibc.i686` or `mesa-va-drivers.i686` (common on Fedora Atomic for Steam/Wine). `requested-packages` contains `"glibc.i686"`, which `IdRule::Package` accepts.
- **Wrong outcome:** `rpm -q --qf ... -- glibc.i686` succeeds with exit 0 and prints `glibc\t0:2.40-12.fc41\ti686`. `rpm_rows` discards `_arch` and stores the version only under `"glibc"`. `with_versions` looks up `"glibc.i686"`, gets `None`, reports `versions: "unknown"`, and marks `rpm-ostree/system` as `partial (version-unavailable)`.
- **Suggested fix:** Also index `answer.versions` by `format!("{name}.{arch}")` (and `NEVR`/`NEVRA` forms if queried), or match queried names against both `name` and `name.arch`.

---

### 5. [important] `resolve_tool` runs `mise`-managed runtimes and shims when `MISE_DATA_DIR` or `XDG_DATA_HOME` is outside `HOME`

- **Location:** [src/scan/host.rs](src/scan/host.rs#L39-L46), [src/scan/tests/tools.rs](src/scan/tests/tools.rs#L956-L989)
  ```rust
  let skipped: Vec<_> = env
      .home
      .clone()
      .into_iter()
      .chain([env.homebrew_prefix()])
      .chain(["home", "var/home", "root"].map(|directory| env.system_path(directory)))
      .map(|directory| fs::canonicalize(&directory).unwrap_or(directory))
      .collect();
  ```
- **Concrete input/state:** `MISE_DATA_DIR=/opt/mise` (or `XDG_DATA_HOME=/opt/data`) — both explicitly read by `ScanEnv` (`HOST_VARS`) — and `PATH=/opt/mise/installs/node/24.2.0/bin:/opt/mise/shims:/usr/bin` (standard `mise activate` / shim PATH).
- **Wrong outcome:** `skipped` does not include `MISE_DATA_DIR`, `XDG_DATA_HOME/mise`, or `RUSTUP_HOME`. Because `/opt/mise/installs/node/24.2.0/bin/node` (and any wrapper-script shim `/opt/mise/shims/node`) has file name `node`, `is_named_like` accepts it. `ude scan` executes the mise runtime/shim and reports it as `node/system` (or `python/system`). Both `runtime_managers_are_never_run` and `test_scan_cli_never_runs_managers` still pass because `runtime_managers_are_never_run` places `mise/shims` and `mise/installs` only inside `home/`, where `env.home` hides the gap.
- **Suggested fix:** Add `env.absolute_var("MISE_DATA_DIR")`, `env.absolute_var("XDG_DATA_HOME").map(|d| d.join("mise"))`, and `env.absolute_var("RUSTUP_HOME")` to `skipped` in `resolve_tool`, and add a test with `MISE_DATA_DIR` outside `home`.

---

### 6. [important] Homebrew cask with `.metadata/INSTALL_RECEIPT.json` and no version directories produces a false `complete` (hidden by test gap)

- **Location:** [src/scan/tools.rs](src/scan/tools.rs#L138-L146), [src/records/live.rs](src/records/live.rs#L367-L369), [src/scan/tests/tools.rs](src/scan/tests/tools.rs#L284-L289)
  ```rust
  fn cask(rack: &Path, token: String, reasons: &mut Reasons) -> Option<RawItem> {
      let metadata = rack.join(".metadata");
      let (versions, whole) = version_names(rack, reasons);
      if versions.is_empty() && whole && presence::presence(&metadata) == Some(PresenceKind::Absent) {
          return None;
      }
      let receipts = [receipt(&metadata, reasons)];
      let versions = known_versions(versions, whole);
      Some(item(ItemClass::Applications, token, versions, &receipts))
  }
  ```
  ```rust
  // src/scan/tests/tools.rs:284-289
  let host = FakeHost::new();
  cask(&host, "example-app", "1.0", &requested());
  fs::remove_dir(host.path(PREFIX).join("Caskroom/example-app/1.0")).unwrap();
  let scan = scan(&host);
  assert_eq!(state(&scan, "example-app")["versions"], "unknown");
  assert_eq!(state(&scan, "example-app")["requested"], "by-user");
  ```
- **Concrete input/state:** `Caskroom/example-app/` contains a readable `.metadata/INSTALL_RECEIPT.json` and no version directory (the exact setup of the second half of `homebrew_incomplete_cask_keeps_the_item`).
- **Wrong outcome:** `version_names` returns `(vec![], true)` with no reasons; `receipt` succeeds with no reasons; `known_versions(vec![], true)` returns `Field::Known(vec![])`, which `checked_versions` silently turns into `Field::Unknown` without setting `withheld_values` or any reason. `homebrew/system` reports `status: "complete"`, `reasons: []`, despite reporting an incomplete cask with `versions: "unknown"`. `homebrew_incomplete_cask_keeps_the_item` omits `assert_coverage` on this case, letting the false `complete` pass.
- **Suggested fix:** In `cask()`, when `versions.is_empty()` and `.metadata` exists, insert `CoverageReason::VersionUnavailable` (or `ItemsUnreadable`) into `reasons` and emit `Field::Unknown`. Assert `partial` coverage in `homebrew_incomplete_cask_keeps_the_item`.

---

### 7. [important] Homebrew and `mise` symlink-alias check accepts self-links, nested paths, regular-file links, and dangling hidden links as `complete`

- **Location:** [src/scan/tools.rs](src/scan/tools.rs#L182-L210)
  ```rust
  let is_alias = |link: &String| {
      let link = directory.join(link);
      match fs::canonicalize(&link) {
          Ok(target) => real
              .as_ref()
              .and_then(|real| target.strip_prefix(real).ok())
              .is_some_and(|below| !is_hidden(below)),
          Err(error) => error.kind() == ErrorKind::NotFound && names_an_entry_beside(&link),
      }
  };
  ...
  fn names_an_entry_beside(link: &Path) -> bool {
      fs::read_link(link).is_ok_and(|target| {
          let target = target.strip_prefix(".").unwrap_or(&target);
          target
              .file_name()
              .is_some_and(|name| Path::new(name) == target)
      })
  }
  ```
- **Concrete inputs:** Inside `Cellar`, `Cellar/<name>`, `Caskroom`, `Caskroom/<token>`, `mise/installs`, or `mise/installs/<tool>`:
  1. Self-symlink `alias -> .`: `target == real`, `strip_prefix(real)` is `Ok("")`, `is_hidden("")` is `false` -> accepted as alias.
  2. Symlink to a nested path `alias -> tool/subdir` or `alias -> tool/.hidden`: `strip_prefix(real)` has multiple components -> accepted as alias.
  3. Symlink to a regular file in the same directory `alias -> some-file` (not listed, because only `EntryKind::Directory` is listed) -> accepted as alias.
  4. Dangling symlink to a hidden entry `alias -> .removed` (or `./.removed`): `names_an_entry_beside` does not check `!is_hidden(target)` -> accepted as alias, inconsistent with existing hidden targets.
- **Wrong outcome:** All four are silently skipped and keep `whole = true` and `status: "complete"`, contradicting [docs/SPECIFICATION.md](docs/SPECIFICATION.md#L223) ("a link to another visible entry of the same directory is an alias ... Any other link is not listed either, but it makes the row `partial` with `items-unreadable`").
- **Suggested fix:** In the `Ok(target)` branch, require `below` to be a single non-hidden `Component::Normal` that is in `names` (an actual listed sibling directory). In `names_an_entry_beside`, also require `!is_hidden(target)`.

---

### 8. [important] `ude scan --root ""` silently scans the current working directory instead of failing with `scan.invalid-root`

- **Location:** [src/scan/mod.rs](src/scan/mod.rs#L120-L125)
  ```rust
  let given = roots
      .iter()
      .map(path::absolute)
      .collect::<io::Result<Vec<_>>>()
      .map_err(|_| projects::INVALID_ROOT)?;
  ```
- **Concrete input/state:** `ude scan --root ""` run from any valid working directory (e.g. a project directory).
- **Wrong outcome:** `std::path::absolute(Path::new(""))` joins `env::current_dir()` with `""` and returns `Ok(current_dir)`. `validate_roots` then canonicalizes `current_dir`, sees it is a directory, and accepts it. `ude scan` exits `0` and scans the current working directory instead of exiting `2` with `scan.invalid-root`, contradicting [docs/SPECIFICATION.md](docs/SPECIFICATION.md#L201) and [docs/SPECIFICATION.md](docs/SPECIFICATION.md#L304).
- **Suggested fix:** Reject any `root` where `root.as_os_str().is_empty()` with `Err(projects::INVALID_ROOT)` before calling `path::absolute`.

---

### 9. [important] `WalkDir::sort_by_file_name()` reads and sorts unbounded single directories before `MAX_WALK_ENTRIES` or `budget` is checked

- **Location:** [src/scan/projects.rs](src/scan/projects.rs#L140-L157)
  ```rust
  let entries = roots.iter().flat_map(|root| {
      WalkDir::new(root)
          .follow_links(false)
          .min_depth(1)
          .max_depth(MAX_DEPTH)
          .same_file_system(true)
          .sort_by_file_name()
          .into_iter()
          .filter_entry(|entry| !is_skipped(entry))
  });
  for (index, entry) in entries.enumerate() {
      if index == max_entries {
          reasons.insert(CoverageReason::LimitReached);
          break;
      }
  ```
- **Concrete input/state:** A directory at depth 0–3 under a project root containing 500,000 files (e.g., an unskipped cache or dataset directory).
- **Wrong outcome:** Because `.sort_by_file_name()` is set, `walkdir` reads **every** entry in that directory into a `Vec` and sorts it before yielding the first entry to the `enumerate()` loop. Neither `max_entries` (20,000) nor `budget.allow(...)` bounds memory or read count on a single large directory (unlike `host::collect_entries`, which stops at `MAX_ENTRIES` before sorting).
- **Suggested fix:** Walk project roots with a custom bounded traversal using `read_dir` that stops reading as soon as total examined entries reach `max_entries` or `budget.allow` expires, before sorting per-directory entries.

---

### 10. [minor] Duplicate identity with a withheld value can drop `value-withheld` and under-report `withheld` (untested by `phase08_prop_privacy`)

- **Location:** [src/records/live.rs](src/records/live.rs#L482-L501), [tests/phase08_properties.rs](tests/phase08_properties.rs#L733-L737)
  ```rust
  for (key, mut states) in observed {
      let Some((_, state)) = states.pop_first() else {
          continue;
      };
      let omitted = omissions.entry(key.clone().into()).or_default();
      omitted.values += state.withheld_values();
      omitted.duplicates += states.len();
  ```
- **Concrete input/state:** Two `RawItem`s with the same `LiveKey`, where one has `preset: Field::Known("bad value")` (checked to `Field::Withheld`, encoded `"preset":"withheld"`) and the other has `preset: Field::Unknown` (encoded `"preset":"unknown"`).
- **Wrong outcome:** Because `'u' < 'w'`, `states.pop_first()` selects the `Unknown` state (`withheld_values() == 0`) and counts the `Withheld` state only in `omitted.duplicates`. The coverage row reports `withheld: 0` and omits `value-withheld` (only emitting `duplicate-identity`). `phase08_prop_privacy` still passes because it generates `distinct_observations()` and never exercises duplicate identities with withheld values.
- **Suggested fix:** Account for `withheld_values()` across all states of a duplicated key (or record `value-withheld` whenever any state in `states` had withheld values), and cover non-distinct observations in `phase08_prop_privacy`.

---

### 11. [minor] `requested-packages` and `requested-local-packages` share `slot: None`, causing `duplicate-identity` on overlap

- **Location:** [src/scan/packages.rs](src/scan/packages.rs#L101-L116), [src/scan/tests/packages.rs](src/scan/tests/packages.rs#L219-L260)
  ```rust
  for (names, slot, origin) in [
      (requested.packages, None, "layered"),
      (requested.base_remote_replacements, Some(remote), remote),
  ] { ... }
  for (packages, slot, origin) in [
      (requested.local_packages, None, "local"),
  ```
- **Concrete input/state:** `rpm-ostree` deployment lists `"example-tool"` in `requested-packages` and `"example-tool-1.0-1.x86_64"` in `requested-local-packages`.
- **Wrong outcome:** Both produce `LiveKey { name: "example-tool", slot: None }` with different `origin` (`"layered"` vs `"local"`). `live_capture` drops the `"local"` item and marks `rpm-ostree/system` as `partial (duplicate-identity)`. `rpm_ostree_requests_for_one_package_stay_apart` tests all other request lists together but omits `requested-local-packages`.
- **Suggested fix:** Give `requested.local_packages` its own slot (e.g., `Some("local")`) and include `requested-local-packages` in `rpm_ostree_requests_for_one_package_stay_apart`.

---

### 12. [minor] `unit_name` misclassifies non-autostart `@autostart` instances as `Autostart` and accepts empty-prefix `@.service`

- **Location:** [src/scan/units.rs](src/scan/units.rs#L36-L48)
  ```rust
  Some(match name.split_once('@') {
      None => UnitName::Plain,
      Some((_, "")) => UnitName::Template,
      Some((_, "autostart")) => UnitName::Autostart,
      Some((prefix, _)) => UnitName::Instance {
          template: format!("{prefix}@.{unit_type}"),
      },
  })
  ```
- **Concrete input/state:**
  1. A non-desktop unit instance whose instance parameter happens to be `autostart`, e.g., `vpn@autostart.service` or `backup@autostart.timer`.
  2. A malformed unit name with empty prefix `@secret.service`.
- **Wrong outcome:** (1) Treated as `UnitName::Autostart` and reported verbatim with `complete` coverage instead of withholding the instance name; systemd desktop autostart units generated by `systemd-xdg-autostart-generator` always have prefix `app-` and type `.service`. (2) `@secret.service` synthesizes template `"@.service"`, which `IdRule::Unit` accepts (because `service` is alphanumeric) and reports as a fabricated unit.
- **Suggested fix:** Return `None` if `prefix.is_empty()`, and match `UnitName::Autostart` only when `prefix.starts_with("app-") && unit_type == "service"`.

---

### 13. [minor] Homebrew `tap()` ignores unreadable (`None`) receipts, inconsistent with `requested()`

- **Location:** [src/scan/tools.rs](src/scan/tools.rs#L126-L134), [src/scan/tools.rs](src/scan/tools.rs#L260-L270)
  ```rust
  fn tap(receipts: &[Option<HomebrewReceipt>]) -> Field<RawId> {
      let mut taps: BTreeSet<_> = receipts
          .iter()
          .flatten()
          .filter_map(HomebrewReceipt::tap)
          .collect();
      match (taps.pop_first(), taps.is_empty()) {
          (Some(tap), true) => Field::Known(RawId::provider(tap.into(), IdRule::Reference)),
          _ => Field::Unknown,
      }
  }
  ```
- **Concrete input/state:** A formula has version `1.0` with a readable receipt (`tap: "homebrew/core"`) and version `2.0` with an unreadable/corrupt receipt (`None`), or `!whole` pushes `None` for an unlisted version directory.
- **Wrong outcome:** `requested()` preserves `None` as `Requested::Unknown` so unreadable versions cannot silently agree with `Dependency`/`NotRequested`, whereas `tap()` uses `.flatten()`, dropping `None` and claiming `origin: Known("homebrew/core")` as if all versions shared that tap.
- **Suggested fix:** Return `Field::Unknown` if `receipts.iter().any(Option::is_none)`.

---

### 14. [minor] `specification_lists_what_the_scan_reads` checks only `code -> spec` and skips `coverage`/`items` row fields

- **Location:** [src/scan/tests/docs.rs](src/scan/tests/docs.rs#L112-L135)
  ```rust
  let report = Scan::of(&[], || ScanEnv::for_tests(Path::new("/nonexistent"))).json;
  ```
- **Concrete input/state:** Removing or renaming a field on `CoverageRow` or `ItemRow`, or leaving a stale collector/path/manifest/reason in `docs/SPECIFICATION.md`.
- **Wrong outcome:** Because `Scan::of(&[], ...)` produces empty `coverage` and `items` arrays, `CoverageRow` and `ItemRow` JSON keys are never checked against the specification, and stale entries in the specification are never detected.
- **Suggested fix:** Generate a report containing at least one `coverage` row and one `items` row (including an `Unclassified` item with `exclude`) to verify their keys, and add reverse checks for specification tables.

---

## SUSPECTED

### 1. [important] Real `rpm-ostree status --json` shape for `requested-base-remote-replacements` may not match `Vec<(String, Vec<String>)>`

- **Location:** [src/scan/parse.rs](src/scan/parse.rs#L46-L51)
  ```rust
  #[serde(default)]
  requested_base_remote_replacements: Vec<(String, Vec<String>)>,
  #[serde(default)]
  base_remote_replacements: BTreeMap<String, IgnoredAny>,
  ```
- **Concrete input/state:** A Fedora Atomic machine with an active `rpm-ostree override replace --experimental --from repo=...` entry.
- **Wrong outcome:** If real `rpm-ostree status --json` serializes `requested-base-remote-replacements` as a JSON object (as `json-glib` does for GVariant `a{sas}`, matching `base-remote-replacements` right below it) rather than an array of `[source, [pkgs]]` tuples, `serde_json::from_slice` will fail the entire `rpm-ostree/system` collector with `MalformedOutput` (verified in `rpm_ostree_misshapen_optional_key_is_malformed`). Could not run `rpm-ostree` under review limits to confirm the live schema.
- **Suggested fix:** Verify against real `rpm-ostree status --json --booted` output with a remote base replacement; if it is a JSON object or version-dependent, deserialize accordingly (or accept the actual GVariant JSON representation).

---

### 2. [important] `flatpak list --app --system` runs when `FLATPAK_SYSTEM_DIR` exists without `repo`

- **Location:** [src/scan/packages.rs](src/scan/packages.rs#L266-L277)
  ```rust
  let needed = if scope == LiveScope::System {
      installation.to_path_buf()
  } else {
      installation.join("repo")
  };
  ```
- **Concrete input/state:** `/var/lib/flatpak` (or a writable `FLATPAK_SYSTEM_DIR`) exists as an empty directory with no `repo` subdirectory.
- **Wrong outcome:** Unlike `User` scope (which skips running `flatpak` when `repo` is absent so `flatpak` does not initialize a repository on disk), `System` scope runs `flatpak list --app --system` whenever `installation` exists. On a writable `FLATPAK_SYSTEM_DIR` (or when run as root), `flatpak` may create `repo/` on disk (violating the read-only rule); on a read-only `/var/lib/flatpak` without `repo`, `flatpak` may exit non-zero (`provider-error`) instead of reporting an empty installation. Could not run `flatpak` under review limits to confirm.
- **Suggested fix:** Check `installation` itself for existence/dangling-symlink first, then require `installation.join("repo")` for both `System` and `User` scopes before invoking `flatpak list`.

---

### 3. [minor] R11 entropy screen treats `/` as a token character, causing false-positive withholding of normal project paths

- **Location:** [src/records/mod.rs](src/records/mod.rs#L37-L46), [src/sanitizer/entropy.rs](src/sanitizer/entropy.rs#L173-L176)
  ```rust
  fn is_body_byte(b: u8) -> bool {
      b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'_' | b'-' | b'.')
  }
  ```
- **Concrete input/state:** A project manifest at a normal mixed-case path with digits such as `~/Work/MyApp2/v1/Cargo.toml` or `~/Code/MyApp1/v2/Cargo.toml`.
- **Wrong outcome:** Because `/` is a body byte in `entropy.rs`, `/Code/MyApp1/v2/Cargo.toml` is scored as one 26-byte token (~19 distinct chars, Shannon entropy ~4.1 bits >= 3.76 bar, 10 class switches >= 9.34 bar), so `Sanitizer::scan_bytes` flags it as `high-entropy`, withholding the item and downgrading `projects/project` to `partial (identifier-withheld)`. Also, any identifier containing the substring `"ude:allow-entropy"` bypasses R11 (named rules and gitleaks still run). Not executed against `Sanitizer::scan_bytes` directly, computed analytically from `entropy.rs`.
- **Suggested fix:** Screen path components separately or exclude `ALLOW_MARKER` bypass when screening untrusted scan identifiers.

---

## COVERAGE

### Read in full
- [docs/SPECIFICATION.md](docs/SPECIFICATION.md)
- [README.md](README.md)
- [Cargo.toml](Cargo.toml)
- [.github/workflows/property-tests.yml](.github/workflows/property-tests.yml)
- [src/cli/mod.rs](src/cli/mod.rs)
- [src/process.rs](src/process.rs) (lines 1–940 read directly, lines 930–1061 read in `PR-14.diff`)
- [src/records/mod.rs](src/records/mod.rs)
- [src/records/live.rs](src/records/live.rs)
- [src/records/model.rs](src/records/model.rs)
- [src/records/report.rs](src/records/report.rs)
- [src/records/fixtures.rs](src/records/fixtures.rs)
- [src/records/tests/live.rs](src/records/tests/live.rs)
- [src/records/tests/tracer.rs](src/records/tests/tracer.rs)
- [src/records/tests/comparison.rs](src/records/tests/comparison.rs)
- [src/scan/mod.rs](src/scan/mod.rs)
- [src/scan/coverage.rs](src/scan/coverage.rs)
- [src/scan/engine.rs](src/scan/engine.rs)
- [src/scan/host.rs](src/scan/host.rs)
- [src/scan/packages.rs](src/scan/packages.rs)
- [src/scan/parse.rs](src/scan/parse.rs)
- [src/scan/plan.rs](src/scan/plan.rs)
- [src/scan/presence.rs](src/scan/presence.rs)
- [src/scan/projects.rs](src/scan/projects.rs)
- [src/scan/report.rs](src/scan/report.rs)
- [src/scan/services.rs](src/scan/services.rs)
- [src/scan/tools.rs](src/scan/tools.rs)
- [src/scan/units.rs](src/scan/units.rs)
- [src/scan/tests/mod.rs](src/scan/tests/mod.rs)
- [src/scan/tests/support.rs](src/scan/tests/support.rs)
- [src/scan/tests/docs.rs](src/scan/tests/docs.rs)
- [src/scan/tests/engine.rs](src/scan/tests/engine.rs)
- [src/scan/tests/isolation.rs](src/scan/tests/isolation.rs)
- [src/scan/tests/packages.rs](src/scan/tests/packages.rs)
- [src/scan/tests/presence.rs](src/scan/tests/presence.rs)
- [src/scan/tests/projects.rs](src/scan/tests/projects.rs)
- [src/scan/tests/selection.rs](src/scan/tests/selection.rs)
- [src/scan/tests/services.rs](src/scan/tests/services.rs)
- [src/scan/tests/tools.rs](src/scan/tests/tools.rs)
- [tests/phase08_properties.rs](tests/phase08_properties.rs)

### Read in part
- [PR-14.diff](PR-14.diff) (lines 1–800, file list, and `src/records/model.rs` diff section)
- [src/main.rs](src/main.rs) (lines 1–800; covers all PR-14 edits)
- [tests/e2e_lifecycle.rs](tests/e2e_lifecycle.rs) (lines 1–460 and 1540–2300; covers all `scan_*` helpers and all `test_scan_cli_*` tests)
- [src/sanitizer/mod.rs](src/sanitizer/mod.rs), [src/sanitizer/entropy.rs](src/sanitizer/entropy.rs), [src/sanitizer/gitleaks.rs](src/sanitizer/gitleaks.rs) (lines 1–800 each; full production code)

### Not read
- Unchanged modules outside PR 14: `src/audit/*`, `src/init.rs`, `src/manifest/*`, `src/profiles/*`, `src/semantic/*`, `src/sync/*`, `src/taxonomy/*`, `src/template/*`, `src/records/tests/export.rs`, `src/records/tests/privacy.rs`, `tests/phase07_properties.rs`, `templates/*`, `template/*`, `scripts/*`.

### Areas checked with no defects found
- **Version 1 canonical bytes and digest preservation (`src/records/model.rs`):** Verified the `Schema` trait generalization preserves `Fixture` enum discriminants, `CURRENT_CONTRACT = { 1, 1 }`, `CanonicalPayload` field order, and sorting (`left.key.cmp(&right.key)`); pinned v1 bytes/digest tests in `src/records/tests/comparison.rs` remain unchanged.
- **No-save / no-network / read-only enforcement (`src/scan/*`):** Verified `scan::run` writes only to stdout (and fixed error codes to stderr), creates no state/config files, cleans up the temporary `XDG_CACHE_HOME` dir for `flatpak`, and never opens project or user config files (only Homebrew `INSTALL_RECEIPT.json` via `read_regular`).
- **Selector parsing and exclusion precedence (`src/scan/plan.rs`, `src/cli/mod.rs`):** Verified `--exclude` always overrides `--include`, unknown collector/scope names fail with exit 2 without echoing user input in custom codes, and unselected/excluded scopes stay visible in coverage with `excluded` status and distinct reasons (`not-selected` vs `excluded-by-request`).
- **Process group isolation, output caps, and grace-period accounting (`src/process.rs`, `src/scan/engine.rs`):** Verified `run_capped` wraps children in a process group (`ProcessGroup::leader()`), drops stderr bytes while counting against the 64 KiB cap, closes pipes past `limit + 1`, kills the group on timeout with `KILL_GRACE = 1s`, and `SETTLE_GRACE = 3s` gives `terminate()` time to finish before `execute()` abandons a collector.
- **Test execution:** Ran `cargo test --locked --test phase08_properties` (6 passed, 0 failed). Did not run `ude scan` or host tools directly.
