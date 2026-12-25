I reviewed the whole `ude scan` PR source, `FIX.diff`, and the surrounding tests. I ran `cargo test --offline --quiet` in this snapshot: all 782 unit tests, 217 lifecycle tests, and the integration/property suites passed.

## CONFIRMED

### 1. Broken-link home directory is still reported as `home-unknown`, not `items-unreadable` — important
**Files:**
- `src/scan/presence.rs:100-111`
  ```rust
  fs::metadata(inside)
      .map(|_| ())
      .map_err(|error| home_reason(&error))
  ```
  ```rust
  ErrorKind::NotFound | ErrorKind::NotADirectory => CoverageReason::HomeUnknown,
  ```
- `src/scan/projects.rs:125-127`
  ```rust
  fn real_home(env: &ScanEnv) -> Result<PathBuf, CoverageReason> {
      let home = env.home.as_ref().ok_or(CoverageReason::HomeUnknown)?;
      fs::canonicalize(home).map_err(|error| presence::home_reason(&error))
  }
  ```

**Input/state:** `HOME=/tmp/h/home`, where `home` is a symlink to `/tmp/h/disk` and `disk` is absent (the same shape as `/home -> /var/home` with the target disk unmounted).

**Wrong outcome:** `check_home` follows the broken link, gets `NotFound`, and returns `home-unknown`. Every collector using the home fails with `home-unknown`, and `projects` also fails with `home-unknown`. SPECIFICATION §2.4 **Broken links** requires a row reached through a link to nothing to be `failed` or `partial` with `items-unreadable`. Fix 1 is therefore incomplete for the home itself: it covers `list_dir` and `presence`, but not `check_home` or `real_home`.

**Suggested fix:** In `check_home`/`home_reason` and `real_home`, distinguish a missing path behind a broken link before mapping `NotFound`/`NotADirectory` to `HomeUnknown`, e.g. check `presence::is_behind_broken_link(home)` and return `CoverageReason::ItemsUnreadable`.

### 2. `projects::real_home` accepts an existing non-directory home — minor
**File:** `src/scan/projects.rs:125-128`
```rust
fn real_home(env: &ScanEnv) -> Result<PathBuf, CoverageReason> {
    let home = env.home.as_ref().ok_or(CoverageReason::HomeUnknown)?;
    fs::canonicalize(home).map_err(|error| presence::home_reason(&error))
}
```

**Input/state:** `HOME=/tmp/h/homefile`, where `homefile` is an existing regular file; `--root /tmp/project` contains `Cargo.toml`.

**Wrong outcome:** `fs::canonicalize` succeeds on a regular file, so `projects` scans the root and can return `complete` with items, while `config`, `directories`, `rustup` and `mise` call `check_home` and report `home-unknown`. `home-unknown` is defined for a home directory that is not known or does not exist; a file is not a home directory. Fix 10 handles only canonicalization failure, not a resolved non-directory.

**Suggested fix:** After canonicalization, verify `fs::metadata(&home)` is a directory (or use the same check as `check_home` on the resolved path) and return `HomeUnknown` otherwise.

### 3. Modified test does not fail without its fix — minor
**File:** `src/scan/tests/packages.rs:462-474`
```rust
fn rpm_ostree_unexplained_missing_version_is_partial() {
    for rpm in [
        "echo 'private marker' >&2; exit 1".to_owned(),
        "echo 'private marker'".to_owned(),
        format!(
            "{}; exit 2",
            print("package example-other is not installed")
        ),
    ] {
        let scan = host(&status(&["example-tool"], &[], &[]), &rpm).scan(Collector::RpmOstree);
        assert_eq!(item(&scan, "example-tool")["state"]["versions"], "unknown");
        assert_eq!(scan.coverage()["status"], "partial");
        assert_coverage(&scan, "partial", &["version-unavailable"]);
    }
}
```

**Input/state:** Revert fixes 5/7 to the old code (`accepted_exits: &[0, 1]`, `installed_versions(...).ok()` swallowing errors).

**Wrong outcome:** This modified test still passes on the old code: the `exit 2` case becomes `ProviderError`, which the old code swallowed into `None`, producing exactly `partial`/`version-unavailable` with an unknown version. It does not by itself regress either accepted exit codes or reporting a failed rpm call; those are covered by the new tests `rpm_ostree_many_unknown_names_keep_the_versions` and `rpm_ostree_failed_rpm_names_its_reason`. Similarly, the fixture-only change in `flatpak_fresh_user_scope_is_not_run` (`src/scan/tests/packages.rs:1057`, creating `SYSTEM/repo`) passes both old and new code; the new `flatpak_system_directory_without_a_repository_is_not_run` is the test that actually fails without fix 13.

**Suggested fix:** No production change needed; if this test is meant to guard the new behavior, make it also assert something that changes (or rely explicitly on the two new tests above).

All truly new behavioral test functions added by `FIX.diff` do fail against the pre-fix logic when traced individually (`presence_behind_a_broken_link_is_unknown`, `runtime_behind_a_broken_link_is_failed`, `flatpak_behind_a_broken_link_is_not_empty`, `flatpak_system_directory_without_a_repository_is_not_run`, `flatpak_path_as_origin_is_withheld`, `homebrew_link_that_is_no_second_name_is_partial`, `homebrew_unread_receipt_leaves_the_origin_unknown`, `runtime_managers_outside_the_home_are_never_run`, `rpm_ostree_many_unknown_names_keep_the_versions`, `rpm_ostree_name_with_an_architecture_has_a_version`, `rpm_ostree_failed_rpm_names_its_reason`, `phase08_prop_references_are_no_paths`, and the new cases in `rpm_ostree_unlisted_changes_are_partial`, `projects_unreadable_roots_are_failed`, `phase08_prop_rpm_ostree_requests`, and the cask/low-level assertions).

## SUSPECTED

### 1. Fix 2 matches applied remote replacements only by cardinality per source — important if applied entries carry package identity
**File:** `src/scan/parse.rs:69-81`
```rust
let mut requested_from: BTreeMap<_, usize> = BTreeMap::new();
for (source, names) in booted.requested_base_remote_replacements {
    *requested_from.entry(source).or_default() += names.len();
    base_remote_replacements.extend(names);
}
let is_unlisted = |(source, applied): (&String, &Vec<_>)| {
    applied.len() > requested_from.get(source).copied().unwrap_or_default()
};
```

**Input/state:** Requested replacement from source `"repo=fedora"` for `["foo"]`, applied `{"repo=fedora": [["bar"]]}`, with no other request for `bar`. Or requested `["foo", "foo"]` (duplicates inflate the count) and applied with two different entries.

**Wrong outcome:** `applied.len() <= requested_from[source]` makes `has_unlisted` false, so the row can be `complete` even though the applied package is not requested from that source, or because duplicate requested names consumed the count. If the applied entry's package name is fixed by the real format, this is a false `complete`. If the applied entries are intentionally opaque and only cardinality is knowable, this is a documented limitation rather than a bug; the existing test fixtures use placeholder entries (`[["a"]]`, `[["private marker"]]`), so I could not confirm that identity matching is intended.

**Suggested fix:** Deduplicate requested names per source before counting at minimum. If applied entries expose the replaced package name, compare the requested-name set per source against the applied entries rather than only lengths.

### 2. Fix 9 gives all local packages one shared `local` slot — minor/important
**File:** `src/scan/packages.rs:117-141`
```rust
(requested.local_packages, Some("local"), "local"),
...
let name = parse::local_package_name(&package).map(str::to_owned);
...
layers.push(Layer {
    is_name: name.is_some(),
    name: name.unwrap_or(package),
    slot,
    origin,
});
```

**Input/state:** `requested-local-packages` containing two packages with the same parsed name and different architectures/versions, e.g. `example-tool-1.0-1.x86_64` and `example-tool-2.0-1.i686`.

**Wrong outcome:** Both become name `example-tool` with the same slot `"local"`. The projection key is identical (`collector`, `scope`, `class`, `name`, `slot`). If their resolved states are equal they silently collapse to one item with no `duplicate-identity` count; if states differ one is dropped with `duplicate-identity`. Fix 9 separates local packages from layered packages, but does not give local packages distinct slots for same-name packages as SPEC’s slot description suggests (“tells apart items with the same name, for example by architecture and branch”). If rpm-ostree never records two same-name local packages this is harmless.

**Suggested fix:** Use a screened slot derived from the full package string or parsed architecture/version for local packages, rather than the single literal `"local"`.

## Fix-by-fix verdict

1. **Mostly correct** for `list_dir` and `presence`; incomplete for a home reached through a broken link (CONFIRMED 1).
2. **Correct** for matching applied entries to requests by source and count; see SUSPECTED 1 for count-only identity/duplicate limitations.
3. **Correct** for casks with `.metadata` and no version directory; still skips an empty rack with neither versions nor `.metadata`, matching the existing stale-directory test.
4. **Correct**: canonical target must be a listed visible directory, and a dangling link is an alias only when written as a plain non-hidden sibling name.
5. **Correct**: accepts every normal exit code while still requiring each queried name to be answered by a version row or an “is not installed” line.
6. **Correct**: `name.arch` rows resolve architecture-qualified requests without breaking bare-name lookups.
7. **Correct**: rpm spawn/timeout/output-limit/malformed-output reasons are inserted alongside `version-unavailable`.
8. **Correct**: any unreadable receipt makes the Homebrew tap unknown.
9. **Correct** for separating local packages from layered packages; see SUSPECTED 2 for same-name local packages.
10. **Correct** for canonicalization failures; see CONFIRMED 2 for an existing non-directory home.
11. **Correct**: `Reference` now rejects a leading `/` and any `..` path component, while retaining ordinary names such as `example/1..2`.
12. **Correct** for PATH-resolved tools; the rustup collector intentionally still runs the toolchain `rustc` under `RUSTUP_HOME` as SPEC §2.4’s rustup row and the e2e fixture require, so that is not a regression.
13. **Correct**: both system and user Flatpak installations require a `repo` directory before `flatpak` is run, and broken links are propagated as unreadable.

## VERDICT

No blocking defect remains. The fixes do not introduce a false `complete`, privacy leak, hang or crash that I could trace. The remaining issues are the incorrect `home-unknown` reason for a broken-link home (important), the existing non-directory home accepted by `projects` (minor), the count-only applied-replacement matching limitation (important if applied entries expose package identities), and the shared local-package slot collision (minor/important).
