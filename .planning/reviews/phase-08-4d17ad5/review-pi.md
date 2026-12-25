## CONFIRMED

### 1. A Flatpak user installation that is a dangling link reads `complete` and empty
**Severity: important**

`src/scan/packages.rs:243-254, 281-291, 307-313`

```rust
let on_disk = deployed_applications(&installation, &mut reasons)?;
let mut rows = Vec::new();
if has_applications_to_list(&installation, at.scope)? {
    rows = flatpak_list(env, budget, &program, at.scope)?;
}
...
let needed = if scope == LiveScope::System {
    installation.to_path_buf()
} else {
    installation.join("repo")
};
match list_dir(&needed, MAX_ENTRIES) {
    Ok(_) => Ok(true),
    Err(FileIssue::Missing) => Ok(false),
...
let apps = installation.join("app");
let ids = match list_dir(&apps, MAX_ENTRIES) {
    ...
    Err(FileIssue::Missing) => Vec::new(),
```

Input/state: `FLATPAK_USER_DIR=~/flatpak` (or default `~/.local/share/flatpak`) is a symlink whose target is not mounted, e.g. `~/.local/share/flatpak -> /mnt/missing/flatpak`, and a `flatpak` binary exists on `PATH`.

`list_dir(installation.join("app"))` and `list_dir(installation.join("repo"))` both return `ENOENT`. `list_dir` only detects a dangling link when the listed path itself is the link (`symlink_metadata(path).is_ok()`); here the dangling link is an ancestor, so both calls become `FileIssue::Missing`. `deployed_applications` returns empty, `has_applications_to_list` returns `false`, the lists compare equal and no reason is recorded. The user scope is reported `complete, 0 items`.

This violates "A row never reads complete when something was dropped, unreadable..." and the `home-unknown`/unreadable rationale used for the system scope. The system-scope equivalent is tested at `src/scan/tests/packages.rs:1037-1040`; the user scope is not.

Fix: check the installation directory itself (with `list_dir(&installation)` or a `symlink_metadata` check that distinguishes `Missing` from a dangling symlink) before treating `installation/app` and `installation/repo` as absent. A dangling ancestor must yield `failed` / `items-unreadable` (or `provider-missing` only when the directory truly does not exist), not `complete`.

The same ancestor-link hole makes `RUSTUP_HOME`, `MISE_DATA_DIR` and `XDG_DATA_HOME` bases that are dangling symlinks report `unsupported` / `provider-missing` (`src/scan/tools.rs:296-304, 346-353`): only `home.join("toolchains")`, `data.join("installs")` etc. are listed, so the dangling base is never seen.

---

### 2. `IdRule::Reference` accepts absolute paths, so path-shaped origin/tap/branch values are printed verbatim
**Severity: important (privacy)**

`src/records/live.rs:163-172`

```rust
Self::Reference => b"._-+@/".contains(&byte),
...
Self::Path => byte == b' ' || byte.is_ascii_graphic(),
```

`src/scan/packages.rs:400-412`

```rust
let slot = format!("{}/{}", row.arch, row.branch);
...
slot: Some(RawId::provider(slot, IdRule::Reference)),
...
origin: known(row.origin, IdRule::Reference).map_or(Field::Unknown, Field::Known),
```

`src/scan/tools.rs:288-290`

```rust
(Some(tap), true) => Field::Known(RawId::provider(tap.into(), IdRule::Reference)),
```

Concrete input: a `flatpak list` row
`org.example.Editor\t1.2.0\tstable\tx86_64\t/home/alice/private`
or a Homebrew receipt
`{"installed_on_request":true,"source":{"tap":"/home/alice/tap"}}`

The origin is accepted by `IdRule::Reference` (letters, `/`, `.`, `-` are all allowed; `allows_first` does not reject `/`). The sanitizer has no path rule for `scan/identifier`, and the value is not labeled or withheld. The report prints `origin known "/home/alice/private"` (or the tap) into JSON and text. A branch or architecture containing `../../alice` is likewise accepted into the slot.

The tests only inject `private marker` (rejected because of the space) or secret-shaped tokens; none injects a path-shaped `Reference` value. `tests/phase08_properties.rs`'s `rejected()` strategy contains no path-like accepted-by-Reference string, so the privacy property passes even if this leak exists.

Fix: `Reference` values representing origins/taps/branches should reject a leading `/`, any `..` component, or any path introduced by slash (or origin/tap should use a rule that only accepts the provider's remote/tap syntax, e.g. no leading slash/`..`). Add a test that puts `/home/private-marker/...` in `origin`, `branch` and `tap` and asserts it is withheld or labeled.

---

### 3. A symlink to the directory itself, or to a nested descendant, is treated as an alias and leaves the row `complete`
**Severity: important**

`src/scan/tools.rs:194-201`

```rust
let real = fs::canonicalize(directory).ok();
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
```

Input/state: in `Cellar`, `ln -s . Cellar/loop` (or `ln -s <prefix>/Cellar Cellar/loop`), or `ln -s 1.0/bin Cellar/example-tool/weird`.

`fs::canonicalize(Cellar/loop)` equals `real`, `strip_prefix(real)` returns the empty path, `is_hidden(empty)` is false, so `is_alias` is true. The link is skipped with no `items-unreadable` reason and the Homebrew row is `complete`. For the nested link `1.0/bin`, `below` is `1.0/bin`, which is not hidden, so it is also treated as an alias although it is not "another visible entry of the same directory" as the specification says. This hides a non-alias link and can also hide a link standing for a version.

The tests cover links to `work/...`, an absent path, and `PREFIX`, but not a self-link or a nested descendant (`src/scan/tests/tools.rs:155-177, 206-222, 708-731`), so this passes.

Fix: require `below` to contain exactly one normal component (`components().count() == 1`, `Component::Normal`), reject empty `below`, and reject hidden components; keep the direct-entry check for each component. Add self-link and nested-target cases.

---

### 4. Directory entry truncation is readdir-order dependent, so item sets and digests are not deterministic
**Severity: important**

`src/scan/host.rs:276-280`

```rust
for (index, entry) in entries.enumerate() {
    if index == max_entries {
        listing.limit_reached = true;
        break;
    }
```

`collect_entries` consumes `fs::read_dir` in filesystem order and stops after `max_entries`, then sorts only the retained rows. In a directory with more than 20,000 entries, which 20,000 entries are retained depends on readdir order, which is not specified and can differ across filesystems, mounts or runs.

Concrete state: a Homebrew `Cellar` with 20,001 formula directories (or a Flatpak `app/` with 20,001 app IDs). One run can keep formulas 1..20000 and drop 20001; another can drop a different formula. The report says `partial` / `limit-reached`, so the coverage status is honest, but the set of listed items and the SHA-256 digest are nondeterministic, violating "Output is deterministic." The digest is what automation compares.

`src/scan/tests/tools.rs:homebrew_entry_limit_is_partial` only checks that some item survives and that `limit-reached` appears; it never compares the retained set or digest across entry orders.

Fix: make truncation deterministic, e.g. read names into a bounded max-heap retaining the lexicographically smallest 20,000 names (still bounded memory), or sort all names before truncating; alternatively sort directory entries with a bounded external ordering. Add a test that creates >20,000 entries in two differently ordered directories and asserts the same report and digest.

---

### 5. Applied base-remote replacements are ignored when any request exists, so an unrequested replacement can leave the rpm-ostree row `complete`
**Severity: important**

`src/scan/parse.rs:74-76`

```rust
let has_unlisted = !booted.requested_modules.is_empty()
    || !booted.requested_modules_enabled.is_empty()
    || (base_remote_replacements.is_empty() && !booted.base_remote_replacements.is_empty());
```

`base_remote_replacements` is the flattened requested names; `booted.base_remote_replacements` is a `BTreeMap<String, IgnoredAny>` whose contents are never inspected. The check only asks whether the requested list is empty while some effect exists.

Concrete state:
```json
{
  "booted": true,
  "requested-packages": [],
  "requested-local-packages": [],
  "requested-base-removals": [],
  "requested-base-remote-replacements": [["fedora", ["foo"]]],
  "base-remote-replacements": {"fedora": ["foo"], "updates": ["bar"]}
}
```
`base_remote_replacements` is non-empty, so `has_unlisted` is false. `bar` is in effect but not in any request and is not listed; the row is `complete`. The specification says the row is `partial` with `items-unreadable` when the request for a base package replaced from a repository is missing.

`tests/phase08_properties.rs:858-862` encodes the same bug in its oracle:
```rust
let unlisted = !list(5).is_empty()
    || !list(6).is_empty()
    || (names.is_empty() && applied.is_some_and(|applied| !applied.is_empty()));
```
so the property test would still pass if the rule were broken for an extra applied source. `src/scan/tests/packages.rs:270-305` likewise only tests an empty request or a request naming an empty package list.

Fix: deserialize `base_remote_replacements` contents (source names and package names) and set `has_unlisted` when any applied replacement is not covered by the requested list, not merely when the requested list is empty. Add partial test with one requested and one extra applied replacement; update the property oracle to compare sets rather than emptiness.

---

### 6. `rpm -q` failure reasons are discarded and reported only as `version-unavailable`
**Severity: important**

`src/scan/packages.rs:232-233`

```rust
let output = run_tool(env, budget, &call).ok()?;
parse::rpm_rows(&output).ok()
```

`installed_versions` returns `Option<RpmAnswer>`, dropping the `CoverageReason` from `run_tool`. If `rpm` hangs past its 10 s limit, writes more than 4 MiB, fails to start, or exits with a provider error, `with_versions` sees `answer == None` and inserts only `VersionUnavailable`.

Concrete input: fake `rpm` that sleeps past 10 s (or writes `>4 MiB` to stdout). `run_tool` returns `Err(TimedOut)` (or `OutputLimit`), `.ok()?` turns it into `None`, and the row is reported `partial` with reasons `["version-unavailable"]` instead of `["timed-out"]` / `["output-limit"]` / `["provider-error"]`. Other version commands (`node`, `python3`, `rustc`) preserve these reasons through `known_version`; `rpm` is inconsistent and the reason table distinguishes them.

Tests only cover `rpm` exit 1/2 and no output (`src/scan/tests/packages.rs:395-409`); there is no timeout or output-limit case for `rpm`, so this passes.

Fix: make `installed_versions` return `Result<RpmAnswer, CoverageReason>` (or preserve the error alongside `None`) and let `with_versions` insert that reason; reserve `VersionUnavailable` for an answer that lacks a name, not for a failed call.

---

### 7. Homebrew `tap()` ignores unreadable receipts and invents a unique origin
**Severity: minor**

`src/scan/tools.rs:282-291`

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

Input/state: formula with two installed versions: version `1.0` has receipt `{"source":{"tap":"example/a"}}`; version `2.0` has a malformed/missing receipt. `receipt()` records `items-unreadable` and pushes `None`, but `tap()` skips `None` with `flatten()` and reports `origin Known("example/a")`. The unreadable receipt could name a different tap, as the two-readable-tap test in `homebrew_formula_with_two_versions_is_one_item` expects `unknown`. `requested()` handles `None` by returning `Unknown`; `tap()` does not.

The tests never combine a good receipt with a bad receipt for the same package (`src/scan/tests/tools.rs:124-140, 260-282`).

Fix: if any entry is `None` (an unreadable receipt), return `Field::Unknown` unless all receipts are readable and name exactly one tap.

---

### 8. `check_home` accepts a regular file as a home directory, then reports all config/directories absent
**Severity: minor**

`src/scan/presence.rs:100-101`

```rust
match fs::metadata(inside) {
    Ok(_) => Ok(()),
```

and `src/scan/presence.rs:111-116`

```rust
Err(error) => matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
    .then_some(PresenceKind::Absent),
```

Input/state: `env.home` (or `HOME` when `BaseDirs` uses it) points to a regular file `/tmp/home-file`. `fs::metadata(home/.)` succeeds (it follows the final "." and stats the file), so `check_home` returns `Ok`. Each label path `home/.bashrc`, `home/.config/nvim`, etc. returns `ENOTDIR` from `symlink_metadata`, which `presence` maps to `Present::Absent`. Both `config` and `directories` rows become `complete` with all paths `absent`, even though the home directory does not exist and no metadata below it could be examined.

Tests cover missing home and denied home (`src/scan/tests/presence.rs:110-136`) but not a non-directory home.

Fix: require `metadata.is_dir()` in `check_home`; otherwise return `HomeUnknown` (or `ItemsUnreadable`). Also consider rejecting an ancestor that is a dangling symlink instead of mapping `ENOTDIR`/`ENOENT` below it to `Absent`.

---

## SUSPECTED

### S1. Homebrew cask receipts are read from `.metadata/INSTALL_RECEIPT.json` without a version directory
**Severity: important (real-world assumption)**

`src/scan/tools.rs:142-150`

```rust
fn cask(rack: &Path, token: String, reasons: &mut Reasons) -> Option<RawItem> {
    let metadata = rack.join(".metadata");
    let (versions, whole) = version_names(rack, reasons);
    ...
    let receipts = [receipt(&metadata, reasons)];
```

Modern Homebrew casks typically store per-version metadata under `Caskroom/<token>/.metadata/<version>/` (with the receipt under that version directory, or named `CASK_RECEIPT` depending on Homebrew version), not directly at `Caskroom/<token>/.metadata/INSTALL_RECEIPT.json`. If so, every cask on a real machine gets `receipt = None`, `items-unreadable`, and `requested`/`origin` `unknown`.

The tests create the exact non-versioned layout the code expects (`src/scan/tests/tools.rs:24-29`), so they cannot detect this assumption. Fix: read the receipt from the cask's version metadata directory (and accept the actual receipt file name/layout), without opening other files; add a fixture matching the Homebrew version used on the target Fedora host.

### S2. rpm-ostree JSON shape assumptions for requested/applied remote replacements
**Severity: important (real-world assumption)**

`src/scan/parse.rs:49-52`

```rust
#[serde(default)]
requested_base_remote_replacements: Vec<(String, Vec<String>)>,
...
#[serde(default)]
base_remote_replacements: BTreeMap<String, IgnoredAny>,
```

The parser requires `requested-base-remote-replacements` to be a JSON array of `[source, [names]]` pairs and rejects an object map (`{"source":["name"]}`) as malformed (`src/scan/tests/packages.rs:316`). If the target rpm-ostree serializes that field as a map (the same shape as `base-remote-replacements`), or emits `base-remote-replacements: null` when empty, every deployment with those fields present fails the whole collector with `malformed-output`. Verify against the actual `rpm-ostree status --json` schema on the target Fedora Atomic release; if both shapes occur, accept both with `untagged` or normalize to a map. The property-generator fixtures currently encode only the array shape.

### S3. `flatpak list --system` may include extra system installations despite `extra-installations`
**Severity: important (real-world assumption)**

`src/scan/packages.rs:382-395` only flags extra installations by listing `installations.d`, while `flatpak_list` runs:

```rust
let call = ToolCall {
    program,
    args: &["list", "--app", installation, columns].map(OsStr::new),
    ...
};
```

With `--system`, Flatpak can list applications from all configured system installations (including `installations.d` entries) unless restricted to an installation with `--installation=default`. If so, the report lists applications from installations the specification says "are not scanned" and also gets `count-mismatch` because `on_disk` only walks the default installation directory. The tests use a fake Flatpak that prints the same row for every `--system` call and never simulate an extra installation actually containing an app (`src/scan/tests/packages.rs:1043-1061`). Verify real `flatpak list --system --columns=...` behavior and, if needed, pass `--installation=default` or filter rows to the default installation.

---

## TESTS THAT WOULD PASS IF THE GUARDED RULE WERE BROKEN

- `tests/phase08_properties.rs:858-862` mirrors the `names.is_empty() && applied nonempty` bug in Finding 5; it never compares applied source/package keys to requested keys.
- `src/scan/tests/tools.rs:155-177, 206-222, 708-731` never create a self-link or nested-descendant link, so Finding 3 passes while reporting `complete`.
- `src/scan/tests/packages.rs:395-409` tests only `rpm` exit 1/2/no output; no timeout, output-limit or provider-error case for `rpm`, so Finding 6 passes with the reason collapsed to `version-unavailable`.
- `src/scan/tests/presence.rs:110-136` has missing-home and denied-home cases but no regular-file home and no dangling intermediate symlink; Finding 8 passes with an all-absent `complete` report.
- `src/scan/tests/packages.rs:1029-1041` tests a dangling system Flatpak directory but not a dangling user directory; `flatpak_fresh_user_scope_is_not_run` (line 979) expects a missing user installation to be `complete` empty, so the dangling-user false `complete` in Finding 1 is indistinguishable in the tests.
- `tests/e2e_lifecycle.rs:1832-1925` and the `rejected()` strategy in `tests/phase08_properties.rs` use marker text with spaces, secret tokens, control/non-ASCII and overlong names, but no path-shaped `Reference` value (`/home/...`), so Finding 2's privacy leak passes both tests.
- `src/scan/tests/tools.rs:homebrew_entry_limit_is_partial` checks only presence of `limit-reached` and one surviving formula, not that the retained first 20,000 names (and digest) are independent of directory iteration order; Finding 4 passes.

## COVERAGE

Read in full:
- `docs/SPECIFICATION.md` (including §2.4)
- `src/scan/mod.rs`, `engine.rs`, `plan.rs`, `coverage.rs`, `tools.rs`, `packages.rs`, `host.rs`, `parse.rs`, `presence.rs`, `projects.rs`, `services.rs`, `report.rs`, `units.rs`
- `src/records/live.rs`, `src/records/model.rs`, `src/records/mod.rs`
- `src/process.rs`
- `src/cli/mod.rs`
- `src/scan/tests/docs.rs`, `isolation.rs`, `presence.rs`, `projects.rs`, `selection.rs`, `services.rs`, `support.rs`, `tools.rs`, `mod.rs`
- `tests/phase08_properties.rs`
- `.github/workflows/property-tests.yml`

Read in part:
- `src/main.rs` (only top-level dispatch through `Commands::Scan`)
- `src/scan/tests/engine.rs` (most, not final lines)
- `src/scan/tests/packages.rs` (lines 1-1100 of 1229)
- `src/records/tests/live.rs` (lines 1-260)
- `src/sanitizer/mod.rs` (lines 200-340, `scan_bytes` path)
- `tests/e2e_lifecycle.rs` (scan fixture and `test_scan_cli_*` sections, lines 70-300 and 1330-2200)
- `PR-14.diff` (workflow, docs, CLI, main, process, records, model sections; not all test diffs)

Not read:
- `src/sync/*`, `src/audit/*`, `src/profiles/*`, `src/taxonomy/*`, `src/template/*`, `src/semantic/*`, `src/sanitizer` rules besides `scan_bytes`/`scan_view`, `src/init.rs`, `src/manifest/*`
- Remaining parts of `tests/e2e_lifecycle.rs`, `tests/phase07_properties.rs`, and other non-scan tests
- `Cargo.toml`, `Cargo.lock`, templates, scripts

Areas checked with no defect found:
- **Selection/plan** (`src/scan/plan.rs`): known-pair parsing, include/exclude precedence, non-selected rows remain present as `excluded`; unknown names rejected by clap before any collector runs.
- **Engine timing/isolation** (`src/scan/engine.rs`): per-collector thread, limit + 3 s grace, panic containment, result after deadline ignored, failed row has no items; grace covers process runner timeout + 1 s reader grace.
- **Process runner** (`src/process.rs::run_capped` and `spawn_prepared`): output caps flag truncation before parsing, stderr capped and dropped, process group killed on timeout, timeout output returns no partial list as success; no leaked child on the normal group path.
- **Records/projection/determinism** (`src/records/live.rs`, `model.rs`): keys sorted, duplicate states deterministically chosen by encoded state, withheld identities lower complete to partial, unsafe manifest/name/slot drops item and counts withheld, coverage reasons ordered; v1 fixture schema types and `CanonicalPayload`/`CheckedRecord` serialization unchanged by the diff (deduced from the diff; tests not run).
- **Report format** (`src/scan/report.rs`): text/JSON use only checked values and fixed reasons, incomplete is partial+failed only, unsupported/excluded do not make incomplete, item rows sorted by key.
- **Project walk** (`src/scan/projects.rs`): no file opened, `follow_links(false)`, `same_file_system(true)`, depth 4, skipped dependency dirs, root containing home refused after canonicalization, home-prefixed paths labeled `~/` and outside roots `<root-N>/`, unsafe/non-UTF8 paths withheld with partial coverage.
- **Unit instance privacy** (`src/scan/services.rs`, `units.rs`): instance names never reach RawItem, templates emitted with `instances_withheld`, autostart names kept, transient rows dropped, unit values checked by `IdRule::Unit`.
- **Presence/config collection** (`src/scan/presence.rs`): only metadata, labels fixed compiled strings, no file contents opened; read-only check confirmed no writes except Flatpak temporary cache in `packages.rs:318` (removed by `TempDir`).

Checks not run: `cargo test` (not needed to establish the traced defects) and no `ude scan`, provider binaries or real-machine inspection were executed, per the limits.
