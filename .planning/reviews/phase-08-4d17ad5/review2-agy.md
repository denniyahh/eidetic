### Verification run
`cargo test` in this snapshot passes in full (782 unit tests, 217 `e2e_lifecycle` tests, 5 `phase07_properties` tests, 7 `phase08_properties` tests).

---

### Per-fix summary (1–13)
1. **Broken links (`is_behind_broken_link`):** Correct and complete; `presence` and `list_dir` treat paths behind broken links (including nested chains and broken links at the target itself) as unreadable without false alarms on valid links or missing directories.
2. **Applied `rpm-ostree` remote replacements:** Incomplete — count-only comparison allows false `"complete"` in two concrete cases (see **CONFIRMED #2**) and risks a false `"partial"` on multi-package/multilib replacements (see **SUSPECTED #1**).
3. **Cask without a version directory:** Correct and complete; adds `VersionUnavailable` whenever `versions.is_empty() && whole` while `.metadata` is not `Absent`, eliminating the false `"complete"`.
4. **Homebrew/mise alias links:** Correct and complete; non-dangling links must resolve to a listed directory in `names` (sorted in ascending `str::cmp` order), and dangling links must be written as a plain visible sibling name (rejecting `.`, subpaths, files, and hidden entries).
5. **Accepting any `rpm -q` exit code (`0..=255`):** Introduces a **regression / new false `"complete"`** because the exit code is discarded instead of checked against the number of `not_installed` answers, and `FIX.diff` weakened an existing test to accommodate it (see **CONFIRMED #1**).
6. **Architecture-qualified `rpm` request (`example.i686`):** Mostly right; works for normal `name.arch` queries, with a minor coupling edge case when both `name` and `name.arch` are requested (see **CONFIRMED #3**).
7. **Failed `rpm` call reports its own reason:** Incomplete — works for signal death, timeout, output limit, and invalid UTF-8, but a non-zero exit with empty stdout (e.g., `exit 2` or `exit 127`) is swallowed by Fix 5's `0..=255` acceptance and omits `provider-error` (see **CONFIRMED #1**).
8. **Homebrew origin unknown on unread receipt:** Correct for unread receipts; minor gap when one of multiple *readable* receipts omits `source.tap` (see **CONFIRMED #4**).
9. **Local packages have their own slot (`Some("local")`):** Correct and complete; all six `rpm-ostree` request kinds now have distinct slots.
10. **Projects collector fails when home cannot be resolved:** Correct and complete for preventing the canonicalization bypass/privacy leak; minor inconsistency when `HOME` points to a regular file (see **CONFIRMED #5**).
11. **Reference cannot be an absolute path or contain `..`:** Correct and complete; rejects leading `/` and `..` path segments while preserving valid refs such as `example/1..2` and `x86_64/stable`.
12. **Skip programs in `MISE_DATA_DIR`, `RUSTUP_HOME`, and `XDG_DATA_HOME`:** Correct and complete; canonicalized against resolved candidates in `resolve_tool`.
13. **Skip `flatpak` when an installation lacks a `repo` directory:** Correct and complete; prevents `flatpak` from creating a repository for both system and user scopes while flagging apps-without-repo as `partial` (`count-mismatch`).

---

## CONFIRMED

### 1. [blocking] Fix 5 & Fix 7: Discarding `rpm`'s exit code introduces a new false `"complete"` and hides `provider-error`

- **Location:** [src/scan/packages.rs](src/scan/packages.rs#L223-L239) and [src/scan/packages.rs](src/scan/packages.rs#L154-L164)
  ```rust
      // rpm exits with the number of unknown names.
      let any_exit: Vec<_> = (0..=255).collect();
      ...
      let call = ToolCall {
          program: &program,
          args: &args,
          limit: CALL_LIMIT,
          extra_env: &[],
          accepted_exits: &any_exit,
      };
      let output = run_tool(env, budget, &call)?;
      parse::rpm_rows(&output).map_err(|Malformed| CoverageReason::MalformedOutput)
  ```
- **Test regression introduced by `FIX.diff`:** [src/scan/tests/packages.rs](src/scan/tests/packages.rs#L462-L470) replaced the pre-existing `format!("{}; exit 2", print(RPM_ROWS))` case with `package example-other is not installed; exit 2` because the original case now passes as `complete`.
- **Concrete input/state:**
  1. `rpm-ostree` requests `["example-tool"]` (e.g., a multi-version or multilib package). `rpm` prints `example-tool\t0:2.0.1-3\tx86_64\n` (zero `not_installed` lines), then hits an rpmdb/I/O error on a second header or exits with status `1`, `2`, or `139`.
  2. `rpm-ostree` requests `["example-tool"]`. `rpm` fails immediately with `exit 127` (e.g., broken dynamic linker/library) or `exit 2` and prints nothing to stdout.
- **Wrong outcome:**
  1. `run_tool` accepts any exit code in `0..=255` and discards it; `names.iter().all(answered)` is `true` because `example-tool` is in `answer.versions`; the `rpm-ostree` row reports **`complete`** (false `"complete"`, potentially missing versions).
  2. `installed_versions` returns `Ok(RpmAnswer::default())` instead of `Err(CoverageReason::ProviderError)`, so coverage reports only `["version-unavailable"]` and omits `provider-error` (contradicting Fix 7).
- **Suggested fix:** Call `run_tool_with_exit` in `installed_versions`. After parsing `answer`, count requested names answered only as not installed:
  ```rust
  let missing = names
      .iter()
      .filter(|name| !answer.versions.contains_key(**name) && answer.not_installed.contains(**name))
      .count();
  ```
  Verify that `exit` matches `missing` (`exit == (missing % 256) as i32`, or also `missing >= 255 && exit == 255` if guarding against saturating `rpm` builds). Crucially, whenever `missing == 0`, any non-zero exit must return `Err(CoverageReason::ProviderError)`. Restore `format!("{}; exit 2", print(RPM_ROWS))` in `rpm_ostree_unexplained_missing_version_is_partial` (asserting `partial` with `provider-error` and `version-unavailable`, and `versions: "unknown"`).

---

### 2. [blocking] Fix 2: Count-only matching of `base-remote-replacements` allows false `"complete"`

- **Location:** [src/scan/parse.rs](src/scan/parse.rs#L50-L53) and [src/scan/parse.rs](src/scan/parse.rs#L69-L81)
  ```rust
      let mut base_remote_replacements = Vec::new();
      let mut requested_from: BTreeMap<_, usize> = BTreeMap::new();
      for (source, names) in booted.requested_base_remote_replacements {
          *requested_from.entry(source).or_default() += names.len();
          base_remote_replacements.extend(names);
      }
      // Both keys name a source in the same way. A request without an effect is normal.
      let is_unlisted = |(source, applied): (&String, &Vec<_>)| {
          applied.len() > requested_from.get(source).copied().unwrap_or_default()
      };
      let has_unlisted = !booted.requested_modules.is_empty()
          || !booted.requested_modules_enabled.is_empty()
          || booted.base_remote_replacements.iter().any(is_unlisted);
  ```
- **Concrete input/state:**
  1. **Ineffective request masks an unexplained replacement:**
     ```json
     "requested-base-remote-replacements": [["repo=fedora", ["inactive-req"]]],
     "base-remote-replacements": {"repo=fedora": [["other-pkg"]]}
     ```
     (with `rpm` printing `package inactive-req is not installed`, which is normal per the comment on line 75 and spec §2.4).
  2. **Duplicate request name inflates `requested_from`:**
     ```json
     "requested-base-remote-replacements": [["repo=fedora", ["example-tool", "example-tool"]]],
     "base-remote-replacements": {"repo=fedora": [["a"], ["b"]]}
     ```
- **Wrong outcome:**
  1. `requested_from["repo=fedora"]` is `1` and `applied.len()` is `1`, so `1 > 1` is `false` and `has_unlisted` is `false`. The scan reports **`complete`**, lists only `inactive-req` (version unknown), and silently omits the applied replacement `other-pkg`.
  2. `requested_from["repo=fedora"]` counts `names.len()` (`2`) instead of distinct names (`1`), so `2 > 2` is `false`. In [src/records/live.rs](src/records/live.rs#L580-L581), `live_capture` silently collapses the two identical `example-tool` items and keeps status **`complete`**, hiding the second applied replacement.
- **Suggested fix:** Deduplicate requested names per source (`BTreeMap<String, BTreeSet<String>>`) rather than summing `names.len()`, and compare the actual replaced package name from each entry of `base-remote-replacements` (deserializing only the package name and `IgnoredAny` for the remaining tuple elements so no unapproved text is kept) against that source's requested set so an ineffective or duplicate request can never explain a different applied package.

---

### 3. [minor] Fix 6: Dual-keying every `rpm` row under `name` and `name.arch` can mark an unanswered bare-name request as answered

- **Location:** [src/scan/parse.rs](src/scan/parse.rs#L125-L130)
  ```rust
          if let [name, version, arch] = fields[..] {
              // A request can name the architecture too.
              for requested in [name.into(), format!("{name}.{arch}")] {
                  let versions = answer.versions.entry(requested).or_default();
                  versions.push(version.into());
              }
  ```
- **Concrete input/state:** `requested-packages` contains `"example-tool.i686"` and `requested-local-packages` contains `"example-tool-2.1-1.x86_64"` (stripped to `"example-tool"`). If `rpm` prints only `example-tool\t0:2.0-1\ti686` and exits with an error before answering `"example-tool"`, `answer.versions` still gets both `"example-tool.i686"` and `"example-tool"`. (Also, a versioned request in `requested-packages` like `"example-tool-2.0-1.x86_64"` matches neither key and becomes `partial`/`version-unavailable`, though that fails safe.)
- **Wrong outcome:** `answered("example-tool")` evaluates to `true` and assigns `["0:2.0-1"]` to the bare-name item even though `rpm` never answered the bare-name query (compounded by **CONFIRMED #1**, which ignores the non-zero exit code).
- **Suggested fix:** Fixing **CONFIRMED #1** (rejecting mismatched exit codes) prevents partial `rpm` runs from being accepted. Optionally, only insert the bare `name` key when `names` actually contains `name` (or keep `rpm_rows` keyed by `(name, arch)` and resolve queries in `with_versions`).

---

### 4. [minor] Fix 8: Homebrew `tap()` ignores a readable receipt that omits `source.tap`

- **Location:** [src/scan/tools.rs](src/scan/tools.rs#L284-L297)
  ```rust
  fn tap(receipts: &[Option<HomebrewReceipt>]) -> Field<RawId> {
      if receipts.iter().any(Option::is_none) {
          return Field::Unknown;
      }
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
- **Concrete input/state:** A formula has two installed versions: `1.0` has a valid receipt with `"source": {"tap": "example/core"}`, and `2.0` has a valid receipt `{}` (no `source.tap`, e.g., installed from a local `.rb` file or URL).
- **Wrong outcome:** `.filter_map(HomebrewReceipt::tap)` drops `None`, so `taps` has one element and `origin` is reported as `{"known": "example/core"}` for the whole formula, inconsistent with `requested()` above it ([src/scan/tools.rs](src/scan/tools.rs#L253-L281)), where a silent receipt yields `Unknown`.
- **Suggested fix:** Check `if receipts.iter().any(|r| r.as_ref().and_then(HomebrewReceipt::tap).is_none()) { return Field::Unknown; }` (or collect `Option<&str>` into `taps` and require `(Some(Some(tap)), true)`).

---

### 5. [minor] Fix 10: `projects::real_home` accepts a regular file as `HOME`

- **Location:** [src/scan/projects.rs](src/scan/projects.rs#L125-L128)
  ```rust
  fn real_home(env: &ScanEnv) -> Result<PathBuf, CoverageReason> {
      let home = env.home.as_ref().ok_or(CoverageReason::HomeUnknown)?;
      fs::canonicalize(home).map_err(|error| presence::home_reason(&error))
  }
  ```
- **Concrete input/state:** `HOME=/tmp/some-regular-file` and `--root /work`.
- **Wrong outcome:** `presence::check_home` ([src/scan/presence.rs](src/scan/presence.rs#L97-L103)) probes `home/.` and fails with `home-unknown` (`NotADirectory`), whereas `fs::canonicalize(home)` succeeds on a regular file, so `projects` runs and reports `complete` while `config`/`directories` fail with `home-unknown`. (No privacy leak because `home.starts_with(&root)` still rejects `/tmp`.)
- **Suggested fix:** Require `home.is_dir()` after `fs::canonicalize` (returning `Err(CoverageReason::HomeUnknown)` otherwise), or canonicalize `home.join(".")` to match `presence::check_home`.

---

## SUSPECTED

### 1. [important] Fix 2: Possible false `partial` (`items-unreadable`) on normal multilib / multi-package `rpm-ostree` remote replacements

- **Location:** [src/scan/parse.rs](src/scan/parse.rs#L76-L81)
  ```rust
      let is_unlisted = |(source, applied): (&String, &Vec<_>)| {
          applied.len() > requested_from.get(source).copied().unwrap_or_default()
      };
  ```
- **Concrete input/state:** A user overrides a base package from a remote repo with one arch-less request (e.g. `["repo=fedora", ["foo"]]`) when the base image contains two architectures of `foo` (`foo.x86_64` and `foo.i686`), or one capability request replaces two packages, and `rpm-ostree` writes two elements into `base-remote-replacements["repo=fedora"]`.
- **Wrong outcome:** `applied.len()` (`2`) > `requested_from["repo=fedora"]` (`1`), flagging `has_unlisted = true` and turning a normal, completely explained `rpm-ostree` row into `partial` (`items-unreadable`). *(Suspected because `rpm-ostree` was not run to confirm whether one arch-less request produces two entries in `base-remote-replacements`.)*
- **Suggested fix:** Match applied entries by package name against the source's requested names (same fix as **CONFIRMED #2**), so two architectures of one requested package name `foo` are both explained by `"foo"`.

---

### Check: Does each new test fail without its fix?
Traced every new/updated test in `FIX.diff` against the pre-fix code (without editing source files):

- **Fix 1** (`presence_behind_a_broken_link_is_unknown` in [src/scan/tests/presence.rs](src/scan/tests/presence.rs#L207-L222), `flatpak_behind_a_broken_link_is_not_empty` in [src/scan/tests/packages.rs](src/scan/tests/packages.rs#L1125-L1141), `runtime_behind_a_broken_link_is_failed` in [src/scan/tests/tools.rs](src/scan/tests/tools.rs#L814-L829)): **All fail without Fix 1** (pre-fix `presence` returned `Absent`, and `list_dir` only checked `symlink_metadata(path).is_ok()`, returning `Missing` whenever an ancestor was the broken link).
- **Fix 2** (`rpm_ostree_unlisted_changes_are_partial` new cases in [src/scan/tests/packages.rs](src/scan/tests/packages.rs#L286-L294) and `phase08_prop_rpm_ostree_requests` in [tests/phase08_properties.rs](tests/phase08_properties.rs#L841-L879)): **Fail without Fix 2** (pre-fix only flagged `base_remote_replacements` when `requested` was completely empty).
- **Fix 3** (`homebrew_incomplete_cask_keeps_the_item` added assertion in [src/scan/tests/tools.rs](src/scan/tests/tools.rs#L306)): **Fails without Fix 3** (pre-fix returned `complete` with `[]`).
- **Fix 4** (`homebrew_link_that_is_no_second_name_is_partial` in [src/scan/tests/tools.rs](src/scan/tests/tools.rs#L782-L794)): **Fails without Fix 4** (all four targets `.`, `example-tool/1.0`, `example-file`, `.example-removed` passed pre-fix `is_alias`).
- **Fix 5** (`rpm_ostree_many_unknown_names_keep_the_versions` in [src/scan/tests/packages.rs](src/scan/tests/packages.rs#L407-L430)): **Fails without Fix 5** (pre-fix `accepted_exits: &[0, 1]` rejected exits 2, 3, 200). Note however that `FIX.diff` **weakened** `rpm_ostree_unexplained_missing_version_is_partial` ([src/scan/tests/packages.rs](src/scan/tests/packages.rs#L462-L470)), removing a valid regression check that fails *with* Fix 5.
- **Fix 6** (`rpm_ostree_name_with_an_architecture_has_a_version` in [src/scan/tests/packages.rs](src/scan/tests/packages.rs#L434-L443) and `check_documents` in [tests/phase08_properties.rs](tests/phase08_properties.rs#L571)): **Fail without Fix 6** (pre-fix `rpm_rows` only inserted bare `name`).
- **Fix 7** (`rpm_ostree_failed_rpm_names_its_reason` in [src/scan/tests/packages.rs](src/scan/tests/packages.rs#L447-L457)): **Fails without Fix 7** (pre-fix `installed_versions` returned `Option`, leaving only `["version-unavailable"]`).
- **Fix 8** (`homebrew_unread_receipt_leaves_the_origin_unknown` in [src/scan/tests/tools.rs](src/scan/tests/tools.rs#L798-L810)): **Fails without Fix 8** (pre-fix `tap` returned `{"known": "example/core"}`).
- **Fix 9** (`rpm_ostree_requests_for_one_package_stay_apart` in [src/scan/tests/packages.rs](src/scan/tests/packages.rs#L238-L263)): **Fails without Fix 9** (pre-fix `local_packages` collided with `packages` on `slot: None`, causing `duplicate-identity` and 5 items).
- **Fix 10** (`projects_unreadable_roots_are_failed` missing-home loop in [src/scan/tests/projects.rs](src/scan/tests/projects.rs#L444-L455)): **Fails without Fix 10** (pre-fix fell back to uncanonicalized `home`, walked `users`, and returned `complete` with `private-marker`).
- **Fix 11** (`live_rejects_unsafe_identifiers` in [src/records/tests/live.rs](src/records/tests/live.rs#L159-L162), `flatpak_path_as_origin_is_withheld` in [src/scan/tests/packages.rs](src/scan/tests/packages.rs#L1145-L1153), `phase08_prop_references_are_no_paths` in [tests/phase08_properties.rs](tests/phase08_properties.rs#L831-L836)): **All fail without Fix 11** (pre-fix `IdRule::Reference` accepted leading `/` and `..` segments).
- **Fix 12** (`runtime_managers_outside_the_home_are_never_run` in [src/scan/tests/tools.rs](src/scan/tests/tools.rs#L833-L854)): **Fails without Fix 12** (pre-fix `resolve_tool` ran the shim under all three variables).
- **Fix 13** (`flatpak_system_directory_without_a_repository_is_not_run` in [src/scan/tests/packages.rs](src/scan/tests/packages.rs#L1113-L1121)): **Fails without Fix 13** (pre-fix ran `flatpak --system` whenever `SYSTEM` itself existed).
- **Docs test update** (`specification_lists_what_the_scan_reads` in [src/scan/tests/docs.rs](src/scan/tests/docs.rs#L114-L139)): Strengthens key-documentation coverage; not tied to a code fix.

---

## VERDICT

**Blocking defects remain (2 confirmed blocking defects).**
Fix 5 introduces a new false `"complete"` when `rpm` prints versions and exits non-zero (and removed an existing test for that exact case, while also dropping `provider-error` on non-zero empty exits), and Fix 2's raw count comparison still yields false `"complete"` when an ineffective or duplicate `requested-base-remote-replacements` entry masks an unexplained applied replacement from the same source. Both must be fixed before merging.
