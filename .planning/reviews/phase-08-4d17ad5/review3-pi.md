## CONFIRMED

### 1. Fix 1 checks the new package name, not the base package that the request names — blocking
**File/line:** `src/scan/parse.rs:80-85`

```rust
// An entry is the new and the old package. Each starts with its full string and its name.
.any(|(source, entry)| {
    !entry[0][1]
        .as_str()
        .is_some_and(|name| is_requested(source, name))
});
```

**Concrete input:** `requested-base-remote-replacements = [["repo", ["old-pkg"]]]` and

```json
"base-remote-replacements": {"repo": [[
  ["new-pkg-2.0-1.x86_64", "new-pkg", 0, "2.0", "1", "x86_64"],
  ["old-pkg-1.0-1.x86_64", "old-pkg", 0, "1.0", "1", "x86_64"]
]]}
```

`requested-base-remote-replacements` / §2.4 describe requests to replace **base** packages; the applied pair is `(new package, old package)`, so the package a request explains is `entry[1][1]` (`old-pkg`). The code reads `entry[0][1]` (`new-pkg`).

**Wrong outcome:** Any valid applied replacement whose new package name differs from the replaced base package name is marked `has_unlisted = true` → coverage `partial` with `items-unreadable`, a false alarm. Conversely, a request naming `new-pkg` while the applied entry replaces an unrequested base package `old-pkg` passes as `complete`, although the base package actually replaced is not requested or listed (false complete).

**Why tests miss it:** `src/scan/tests/packages.rs:156-160` (`applied`) constructs `json!([package, package])` — the new and old package are identical — and `tests/phase08_properties.rs:856-858` also builds both sides with the same `name`. No test distinguishes new from old.

**Suggested fix:** Match `entry[1][1]` (old/base package name), or deliberately accept either side if upstream permits requests to name the replacement package; add tests with different new and old names, in both directions.

### 2. Fix 2 parses output before checking the exit code — minor
**File/line:** `src/scan/packages.rs:238-243`

```rust
let (output, exit) = run_tool_with_exit(env, budget, &call)?;
let answer = parse::rpm_rows(&output).map_err(|Malformed| CoverageReason::MalformedOutput)?;
if usize::try_from(exit) == Ok(answer.not_installed.len().min(254)) {
```

**Concrete input:** rpm exits `1` (failed) and writes non-UTF-8 bytes to stdout.

**Wrong outcome:** Coverage reason is `["malformed-output", "version-unavailable"]` rather than `["provider-error", "version-unavailable"]`. Versions are still unused and the row is still `partial`, so this is minor, but it contradicts “any other exit code is a provider error”.

**Suggested fix:** Check exit against `not_installed.len()` before parsing, or return `ProviderError` when the exit code mismatches regardless of whether parsing succeeded.

### 3. Changed test for the exit-code cap does not fail without fix 2 — minor test gap
**File/line:** `src/scan/tests/packages.rs:420-443`

Tested by reverting the four source hunks of `FIX.diff` while keeping the new tests:

- `rpm_ostree_reports_overrides` — fails (old count check gave `partial items-unreadable`).
- `rpm_ostree_unlisted_changes_are_partial` — fails (old code accepted request-count covering a different name).
- `rpm_ostree_unexplained_missing_version_is_partial` — fails (old code accepted exit 1/2 and omitted `provider-error`).
- `homebrew_unread_receipt_leaves_the_origin_unknown` — fails (old code returned `known: example/core` for the `{}` receipt).
- `projects_unreadable_roots_are_failed` — fails (old code returned `<root-1>/private-marker/Cargo.toml` for file home).
- `phase08_prop_rpm_ostree_requests` — fails (minimal input: `remote=[("c",["b","a"])]`, `applied={"c":["c"]}`).
- `rpm_ostree_many_unknown_names_keep_the_versions` — **passes without the fix**; it only checks acceptance of the capped values `(2,2)`, `(254,254)`, `(300,254)`, not that a mismatching exit code is rejected. The mismatch case is covered only by `rpm_ostree_unexplained_missing_version_is_partial`.
- `check_documents` (`DOCUMENTS` change) — does not fail without the fix; it passes both ways because `requested-modules` already makes `has_unlisted` true.
- Fix 5 has no test at all (documentation-only change).

## SUSPECTED

### 4. Fix 1 compares exact request strings, so pinned/architecture-qualified requests become partial — important
**File/line:** `src/scan/parse.rs:71-84`

```rust
let is_requested = |source: &String, name: &str| {
    requests
        .iter()
        .any(|(from, names)| from == source && names.iter().any(|requested| requested == name))
};
```

**Concrete input:** `requested-base-remote-replacements = [["repo", ["example-tool-1.2.3-1.x86_64"]]]` (or `"example-tool.x86_64"`) with an applied entry whose package name field is `"example-tool"` (the normal pin/architecture request forms if up to the same upstream format).

**Wrong outcome:** `requested == name` is false → `has_unlisted = true` → `partial` with `items-unreadable` on a normal machine that pinned a remote replacement by NEVRA or arch. The property test only generates bare names `[a-c]{0,3}`.

**Suggested fix:** Extract the package name from the requested spec (as `parse::local_package_name` already does for local packages) or compare against both package names, and add an NEVRA/`name.arch` test case.

### 5. Homebrew cask receipt is read from the wrong level of `.metadata` — important if real Caskroom layout is used
**File/line:** `src/scan/tools.rs:142-151`

```rust
let metadata = rack.join(".metadata");
...
let receipts = [receipt(&metadata, reasons)];
```

`receipt()` reads `<metadata>/INSTALL_RECEIPT.json`. Homebrew Cask stores receipts under `.metadata/<version>/<timestamp>/INSTALL_RECEIPT.json` (Caskroom metadata has version/timestamp subdirectories), not directly under `.metadata/`. The tests (`src/scan/tests/tools.rs:26-29`, `tests/e2e_lifecycle.rs:231-234`) write `.metadata/INSTALL_RECEIPT.json`, matching the code rather than the real layout.

**Wrong outcome on a normal machine with casks:** every cask gets `receipt = None` → `items-unreadable` `partial` and unknown `requested`/`origin`, even though a valid receipt exists one/two levels below.

**Suggested fix:** Locate the receipt under the `.metadata` tree (bounded search of version/timestamp directories, or read the newest receipt), and make the fixtures use that layout.

### 6. `rpm` not-installed messages are parsed only from stdout while stderr is discarded — important if target rpm writes them to stderr
**File/line:** `src/scan/host.rs:122-124` returns only `output.stdout`; `src/process.rs:397-404` drops stderr via `spawn_counter`.

```rust
Some(code) if call.accepted_exits.contains(&code) => Ok((output.stdout, code)),
```

`parse::rpm_rows` learns missing names only from stdout lines `package X is not installed`. If the rpm build emits that message on stderr (it is a `rpmlog(RPMLOG_NOTICE, ...)` message on some rpm versions), `answer.not_installed` is always empty; with fix 2, an unknown/capability request gives exit 1 vs 0 parsed unknown names → `provider-error` + `version-unavailable` `partial` instead of the spec’s “listed with an unknown version and the row stays `complete`.”

**Suggested fix:** Parse the bounded stderr (or merge the bounded streams for rpm) for not-installed lines, or derive missing names from the requested-name set and exit count. I could not verify the stream on the target rpm under the review limits.

## Fix correctness summary

- **Fix 1:** Wrong package side (`entry[0]` new vs the requested/replaced base package `entry[1]`); also exact-string matching breaks NEVRA/arch request forms. Blocking.
- **Fix 2:** Main exit-code equality and “no version used on mismatch” are correct; only the parse-before-exit ordering is a minor reason priority issue.
- **Fix 3:** Correct. `BTreeSet<Option<&str>>` yields `Some(Some(tap))` only when every receipt is readable and names the same tap; unread (`None`) and tap-less (`Some(None)`) receipts both force `Unknown`. The changed test fails without it.
- **Fix 4:** Correct. Canonicalizing first and then requiring `is_dir()` rejects a file/FIFO home with `home-unknown`; the new `work/Cargo.toml` case fails without it.
- **Fix 5:** Documentation matches the code paths: `fs::canonicalize`/`metadata` on a home behind a dangling link yield `NotFound`/`NotADirectory`, which `home_reason` maps to `home-unknown`. No test guards the new sentence, and it is true only for collectors that actually reach home.

No confirmed privacy leak, hang or crash was found in the changed fixes; the full test suite passed in this snapshot (`cargo test --offline` green), and reverting the source fixes produced the failures listed above.

## VERDICT
**Yes — a blocking defect remains:** fix 1 validates the applied replacement against the new package name (`entry[0][1]`) instead of the requested base package (`entry[1][1]`), and its tests use identical new/old names so the defect is invisible. Fixes 2–5 are otherwise correct (apart from the minor ordering issue in fix 2 and the suspected real-layout gaps above).
