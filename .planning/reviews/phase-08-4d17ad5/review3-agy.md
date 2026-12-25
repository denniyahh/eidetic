### Fix-by-Fix Summary & Test Verification

1. **rpm-ostree applied remote replacements ([parse.rs](src/scan/parse.rs#L70-L85)):** Correct for bare package-name requests, panic-free (`serde_json::Value` indexing returns `Value::Null` on non-arrays/out-of-bounds), and fixes both the false `complete` on unrequested replacements and the false `partial` on multilib (two applied entries for one requested name). See the minor `name.arch` / NEVRA gap under `CONFIRMED`. **Tests fail without the fix:** [packages.rs](src/scan/tests/packages.rs#L184-L193) (`rpm_ostree_reports_overrides` fails as `partial` because 3 applied > 2 requested), [packages.rs](src/scan/tests/packages.rs#L286-L310) (`rpm_ostree_unlisted_changes_are_partial` fails as `complete` on 1 applied vs 2 requested), and [phase08_properties.rs](tests/phase08_properties.rs#L840-L878) (`phase08_prop_rpm_ostree_requests` fails whenever applied/requested counts match with different names).
2. **`rpm -q` exit-code validation ([packages.rs](src/scan/packages.rs#L238-L245)):** Right for real `rpm -q` (mismatched exit codes discard all versions and add `provider-error` + `version-unavailable`; 255 always fails). See the minor defensive note on unqueried `not installed` lines under `CONFIRMED`. **Tests fail without the fix:** [packages.rs](src/scan/tests/packages.rs#L477-L495) (`rpm_ostree_unexplained_missing_version_is_partial` fails on both the `exit 1` and `print(RPM_ROWS); exit 2` cases; the latter previously returned `complete` with a known version). Note: `rpm_ostree_many_unknown_names_keep_the_versions` ([packages.rs](src/scan/tests/packages.rs#L420-L435)) is a positive control for the 254 cap and would still pass without the fix.
3. **Homebrew receipt origin agreement ([tools.rs](src/scan/tools.rs#L284-L294)):** Right and complete—collecting `Option<&str>` into a `BTreeSet` returns `Field::Known` if and only if every receipt is readable and names the same tap, and [tools.rs](src/scan/tests/tools.rs#L798-L815) (`homebrew_unread_receipt_leaves_the_origin_unknown`) fails without it on the `{}` receipt case.
4. **Projects collector rejects non-directory home ([projects.rs](src/scan/projects.rs#L125-L133)):** Right and complete—a file or link-to-file home now fails with `home-unknown` matching `presence::check_home`, and [projects.rs](src/scan/tests/projects.rs#L447-L459) (`projects_unreadable_roots_are_failed`, `"work/Cargo.toml"` case) fails without it by walking `users` and returning `complete`.
5. **Home behind a broken link reported as `home-unknown` ([SPECIFICATION.md](docs/SPECIFICATION.md#L226)):** Code behavior matches the updated specification across all home-using collectors (`presence::check_home` in [presence.rs](src/scan/presence.rs#L85-L101) and `real_home` in [projects.rs](src/scan/projects.rs#L125-L133)), but no test covers this case (see under `CONFIRMED`).

Test runs in this snapshot: `cargo test --bin ude` (781 passed, 0 failed, 1 ignored) and `cargo test --test phase08_properties` (7 passed, 0 failed).

---

## CONFIRMED

### 1. False `partial` when a requested `rpm-ostree` remote replacement includes `.arch` or full NEVRA
- **Severity:** minor
- **Location:** [src/scan/parse.rs:70-85](src/scan/parse.rs#L70-L85)
  ```rust
  let requests = &booted.requested_base_remote_replacements;
  let is_requested = |source: &String, name: &str| {
      requests
          .iter()
          .any(|(from, names)| from == source && names.iter().any(|requested| requested == name))
  };
  let has_unrequested = booted
      .base_remote_replacements
      .iter()
      .flat_map(|(source, applied)| applied.iter().map(move |entry| (source, entry)))
      // An entry is the new and the old package. Each starts with its full string and its name.
      .any(|(source, entry)| {
          !entry[0][1]
              .as_str()
              .is_some_and(|name| is_requested(source, name))
      });
  ```
- **Concrete input / state:** A deployment where the user requested a remote override with an explicit architecture (which [parse.rs:138-140](src/scan/parse.rs#L138-L140) already supports for `rpm -q` lookups):
  ```json
  {
    "deployments": [{
      "booted": true,
      "requested-packages": [],
      "requested-local-packages": [],
      "requested-base-removals": [],
      "requested-base-remote-replacements": [["repo=updates-testing", ["example-remote.i686"]]],
      "base-remote-replacements": {
        "repo=updates-testing": [
          [
            ["example-remote-1.0-1.i686", "example-remote", 0, "1.0", "1", "i686"],
            ["example-remote-0.9-1.i686", "example-remote", 0, "0.9", "1", "i686"]
          ]
        ]
      }
    }]
  }
  ```
- **Wrong outcome:** `entry[0][1]` is `"example-remote"`, which does not equal `"example-remote.i686"`. `has_unrequested` becomes `true`, so `rpm-ostree` is reported as `partial` with `items-unreadable` even though the replacement was explicitly requested from that source and `rpm -q` resolves its version cleanly. The same happens if the request was written as a full NEVRA (`entry[0][0]`).
- **Suggested fix:** Check `entry[0][1]` (`name`), `format!("{name}.{arch}")` (when `entry[0][5]` is a string), and `entry[0][0]` (`nevra`) against `is_requested`:
  ```rust
  let matches_entry = |source: &String, entry: &Value| {
      let pkg = &entry[0];
      let Some(name) = pkg[1].as_str() else {
          return false;
      };
      is_requested(source, name)
          || pkg[5]
              .as_str()
              .is_some_and(|arch| is_requested(source, &format!("{name}.{arch}")))
          || pkg[0].as_str().is_some_and(|nevra| is_requested(source, nevra))
  };
  ```

### 2. No regression test for a home directory behind a broken link (Fix 5)
- **Severity:** minor
- **Location:** [docs/SPECIFICATION.md:226](docs/SPECIFICATION.md#L226), [src/scan/tests/projects.rs:444-459](src/scan/tests/projects.rs#L444-L459), [src/scan/tests/presence.rs:206-222](src/scan/tests/presence.rs#L206-L222)
  ```rust
  // src/scan/tests/projects.rs:444-451
  fs::create_dir(host.path("users")).unwrap();
  symlink(host.path("users"), host.path("linked-users")).unwrap();
  manifests(&host, &["users/private-marker/Cargo.toml"]);
  for home in [
      "linked-users/absent",
      "work/Cargo.toml/absent",
      "work/Cargo.toml",
  ] {
  ```
- **Concrete input / state:** `env.home` set to a dangling symlink (`broken-home -> absent`) or a path behind one (`broken-users/user` where `broken-users -> absent`). In `projects.rs:444-451`, `linked-users` points to an *existing* `users` directory, so `"linked-users/absent"` is not behind a broken link; in `presence.rs:206-222`, the broken link is at `home/.config`, not at or above `home`.
- **Wrong outcome:** None at runtime (tracing `presence::check_home` and `projects::real_home` confirms both return `HomeUnknown` on `ErrorKind::NotFound`), but no test enforces the newly documented contract in [SPECIFICATION.md:226](docs/SPECIFICATION.md#L226). (Related doc nit: the `home-unknown` table row at [SPECIFICATION.md:276](docs/SPECIFICATION.md#L276) says `The home directory is not known or does not exist`, without mentioning a non-directory home from Fix 4.)
- **Suggested fix:** Add broken-link home cases (`broken-home -> absent` and `broken-users/user` with `broken-users -> absent`) to `presence_missing_home_fails` (or `presence_behind_a_broken_link_is_unknown`) and `projects_unreadable_roots_are_failed`, and optionally add "or is not a directory" to the `home-unknown` row in `docs/SPECIFICATION.md`.

### 3. `installed_versions` counts unqueried `package <X> is not installed` lines toward `rpm`'s exit code
- **Severity:** minor
- **Location:** [src/scan/packages.rs:238-245](src/scan/packages.rs#L238-L245)
  ```rust
  let (output, exit) = run_tool_with_exit(env, budget, &call)?;
  let answer = parse::rpm_rows(&output).map_err(|Malformed| CoverageReason::MalformedOutput)?;
  if usize::try_from(exit) == Ok(answer.not_installed.len().min(254)) {
      Ok(answer)
  } else {
      Err(CoverageReason::ProviderError)
  }
  ```
- **Concrete input / state:** `names = ["example-tool"]`, and `rpm` prints:
  ```text
  example-tool	0:2.0.1-3	x86_64
  package example-other is not installed
  ```
  and exits `1`.
- **Wrong outcome:** `answer.not_installed.len()` is `1`, which matches `exit == 1`, so `installed_versions` returns `Ok(answer)`. In `with_versions`, `names.iter().all(answered)` checks only `"example-tool"` (present in `answer.versions`), so the row is reported `complete` even though `rpm` exited `1` with an unqueried `not installed` line. (Unlikely with real `rpm -q -- <names>`, which echoes only its arguments, so this is purely defensive hardening.)
- **Suggested fix:** Require `answer.not_installed.iter().all(|name| names.contains(&name.as_str()))` alongside the exit-code check, returning `Err(CoverageReason::ProviderError)` otherwise.

---

## SUSPECTED

None. All five fixes and the surrounding `ude scan` collectors, parser/projection boundary, process runner, and engine isolation were traced directly in the source with no unverified suspects remaining.

---

## VERDICT

**No blocking defect remains.** All five fixes achieve their stated goals without introducing a false `complete`, a false alarm on a normal machine, a privacy leak, a hang, or a crash; the changed tests for fixes 1–4 fail without their fixes and pass with them (781 binary unit tests and 7 Phase 8 property tests pass). Only three minor follow-ups were found (`name.arch`/NEVRA matching in `base-remote-replacements`, a missing broken-link-home regression test for Fix 5, and defensive filtering of `answer.not_installed` to queried names).
