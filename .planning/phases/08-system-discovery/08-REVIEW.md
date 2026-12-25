---
phase: 08-system-discovery
reviewed: 2026-12-25T03:02:00Z
depth: deep
files_reviewed: 37
files_reviewed_list:
  - .github/workflows/property-tests.yml
  - README.md
  - docs/SPECIFICATION.md
  - docs/host-probes.md
  - src/cli/mod.rs
  - src/main.rs
  - src/process.rs
  - src/records/live.rs
  - src/records/mod.rs
  - src/records/model.rs
  - src/records/tests/live.rs
  - src/scan/coverage.rs
  - src/scan/engine.rs
  - src/scan/host.rs
  - src/scan/mod.rs
  - src/scan/packages.rs
  - src/scan/parse.rs
  - src/scan/plan.rs
  - src/scan/presence.rs
  - src/scan/projects.rs
  - src/scan/report.rs
  - src/scan/services.rs
  - src/scan/tests/docs.rs
  - src/scan/tests/engine.rs
  - src/scan/tests/isolation.rs
  - src/scan/tests/mod.rs
  - src/scan/tests/packages.rs
  - src/scan/tests/presence.rs
  - src/scan/tests/projects.rs
  - src/scan/tests/selection.rs
  - src/scan/tests/services.rs
  - src/scan/tests/support.rs
  - src/scan/tests/tools.rs
  - src/scan/tools.rs
  - src/scan/units.rs
  - tests/e2e_lifecycle.rs
  - tests/phase08_properties.rs
findings:
  critical: 1
  warning: 3
  info: 4
  total: 8
  necessity: 0
status: issues_found
---

# Phase 08: Code Review Report

**Reviewed:** 2026-12-25T03:02:00Z
**Depth:** deep
**Files Reviewed:** 37
**Status:** issues_found

## Summary

The review covered the scan pipeline (selection, engine, collectors, parsers, projection, report), the shared process runner, the version 2 record model, the tests, the workflow and the documentation. One finding breaks the coverage promise: `rpm-ostree` reads `complete` while it silently drops some changes that the user requested. CR-01, WR-01 and WR-02 were reproduced with the existing debug build on synthetic hosts. WR-03 and the Info findings come from reading the code.

The production sources, the workflow and the documentation changes were read in full. The test files were read in part, for reliability and for what they assert, so a weak test in the unread parts would not be listed here.

Decisions on the points raised for this review:

| Point | Decision |
| --- | --- |
| 1. Honest coverage | Not met. See CR-01 and WR-01. The mise link, file system and depth 4 gaps are listed in the specification, so they are not findings. |
| 2. Privacy | No leak found. `RawId` has no `Debug`, stderr is never kept, and errors are fixed codes. An unknown `--include` or `--exclude` name is repeated by the argument parser, but that is the user's own input. |
| 3. `src/process.rs` | No defect found. The git and gh callers keep the same messages, deadline, group kill and unlimited output. The Windows build was only read, not compiled. |
| 4. Version 1 bytes | No change found. Field order, names and discriminants are the same, and the Phase 07 fixtures were not edited. The known-answer tests were not run again. |
| 5. No writing provider, no home or Homebrew executable | Not met when the home is unknown or `HOME` points elsewhere. See WR-02. |
| 6. Workflow | Each filter fails on zero tests. IN-04 is a remaining hole. The 10 minute limit looks safe but was not measured in CI: earlier runs took about 45 s, the new steps took about 153 s in the plan's local measurement without building, and the Phase 8 properties took 16 s here with the nightly 1024 cases. |

No necessity findings.

## Narrative Findings (AI reviewer)

## Critical Issues

### CR-01: `rpm-ostree` reports `complete` while requested package changes are dropped

**Classification:** BLOCKER
**File:** `src/scan/parse.rs:25-34`, `src/scan/packages.rs:93-175`, `docs/SPECIFICATION.md:211`
**Issue:** `Deployment` reads three request lists. `rpm-ostree status --json --booted` has more. The key names `requested-local-fileoverride-packages`, `requested-base-local-replacements` and `base-remote-replacements` were confirmed on a Fedora Atomic host. Serde ignores them, so local packages installed with file replacement and packages replaced with `override replace` never reach the report, and no reason is given.

A fake `rpm-ostree` with one entry in each of these three keys and empty lists elsewhere gave `rpm-ostree system complete, 0 items` and the headline `Complete`. The specification says that a missing item means absence only in a `complete` row, and its list of gaps does not mention these changes. This breaks D-06. Phase 09 would save the false absence as a baseline.

**Fix:** Read the extra lists and report their entries. If that is too much for this phase, lower the row to `partial` with a typed reason whenever one of them is not empty. A missing key should count as empty here, because older versions may not write it.

```rust
// Deployment
#[serde(default)]
requested_local_fileoverride_packages: Vec<String>,
#[serde(default)]
requested_base_local_replacements: Vec<String>,
// Check the shape of base-remote-replacements against rpm-ostree before typing it.
```

Add a test for each key that fails when the row is `complete` without the item, and document whatever stays uncovered.

## Warnings

### WR-01: Linked Homebrew formulae are skipped in a `complete` row, and the gap is not documented

**Classification:** WARNING
**File:** `src/scan/tools.rs:96-104`, `docs/SPECIFICATION.md:317`
**Issue:** Only real directories in `Cellar` and `Caskroom`, and in each formula, are read. The comment justifies this for a link to the new name of a renamed formula, but a link that leads out of the directory is dropped too. With `Cellar/example-moved` linked to a directory elsewhere, the scan gave `homebrew system complete` with 0 items. The specification documents the same gap for mise only.
**Fix:** Skip a link without a reason only when its resolved target is inside the same directory. Otherwise add `items-unreadable`. One helper can serve Homebrew and mise, and would close the documented mise gap as well. At the least, list the Homebrew gap in the specification.

### WR-02: `resolve_tool` accepts home executables when the home is unknown or `HOME` is different

**Classification:** WARNING
**File:** `src/scan/host.rs:33-57`
**Issue:** The function refuses programs in `env.home` and in one Homebrew prefix. This list fails open:

- With a relative `HOME`, `env.home` is `None` and no home is refused. `projects` fails with `home-unknown` in this state, but the tool lookup carries on.
- With `HOME` set to another directory while `PATH` still names the real home, the real home is not refused.
- `HOMEBREW_PREFIX` replaces the default prefix in the list, so programs in `/home/linuxbrew/.linuxbrew` are accepted when it points elsewhere. This case was read from the code and not run.

A script shim named `node` in a synthetic home ran in the first two cases, wrote a file and was reported as the `system` runtime with `complete`. With the right `HOME` it did not run. Shims that are links to a manager are still refused by the name check, but shims that are scripts, as asdf and pyenv use, are not. This breaks D-08 in these environments.
**Fix:** Prefer an allowlist: accept a resolved program only below the system directories, such as `env.system_path("usr")`. The fake hosts in the tests must then put their tools there. If the list of refused directories stays, return `HomeUnknown` when `env.home` is `None`, and always refuse the default Homebrew prefix next to the variable:

```rust
let default_prefix = env.system_path("home/linuxbrew/.linuxbrew");
.chain([env.homebrew_prefix(), default_prefix])
```

This smaller change does not cover a `HOME` that points elsewhere. Add tests for `env.home = None` and for a `HOMEBREW_PREFIX` other than the default.

### WR-03: `--root` is resolved on the main thread without a time limit

**Classification:** WARNING
**File:** `src/scan/mod.rs:99-104`, `src/scan/projects.rs:60-66`
**Issue:** `with_roots` calls `validate_roots`, which runs `canonicalize` and `is_dir` before the engine starts. A root on a stalled network or FUSE mount blocks the whole scan, and no collector reports. D-07 asks for a time limit per collector, and the specification promises a wait of at most 23 s. The comments in `projects.rs` and `host.rs` move the home lookup into the collector for this very reason, and `usable_root` resolves each root again there.
**Fix:** Run the validation on a thread with a time limit, and on timeout keep the given absolute paths, so that `projects` alone fails with `timed-out`. If this is accepted instead, limit the 23 s claim to scans without `--root`.

## Info

### IN-01: `systemctl` exit 1 with rows counts as `complete`

**Classification:** WARNING (Info tier)
**File:** `src/scan/services.rs:113`
**Issue:** Exit 1 is accepted so that empty output can become `provider-unreachable`. Exit 1 with rows is then accepted too, and a test expects `complete`. A failed command is weak evidence for a full list. No real `systemctl` that does this was found.
**Fix:** Accept exit 1 only with empty output or an empty list. Otherwise report `provider-error` or lower the row to `partial`.

### IN-02: A refused tool is reported as `provider-missing`

**Classification:** WARNING (Info tier)
**File:** `src/scan/host.rs:46-56`, `src/scan/tools.rs` (`system_runtime`)
**Issue:** `resolve_tool` returns `None` both when nothing is on `PATH` and when every candidate was refused. The reason text says that the tool does not exist, which is false in the second case. The collector table does explain the lookup.
**Fix:** Return a separate reason for a refused candidate, or widen the documented meaning of `provider-missing`.

### IN-03: Every working directory error is `access-denied`

**Classification:** WARNING (Info tier)
**File:** `src/scan/mod.rs:75-77`
**Issue:** `current_dir` also fails when the directory was deleted. The report then names a permission problem that does not exist.
**Fix:** Map the error with `FileIssue::from(error).directory_reason()`, as `usable_root` does.

### IN-04: The property guard cannot notice a missing target

**Classification:** WARNING (Info tier)
**File:** `.github/workflows/property-tests.yml:34-43`
**Issue:** The new check fails when an existing target ran no tests. If `tests/phase08_properties.rs` is renamed so that `*_properties` no longer matches, the other targets still pass and the job stays green.
**Fix:** Name the target in its own guarded step, such as `cargo test --locked --test phase08_properties`. Cargo then fails when it does not exist.

---

_Reviewed: 2026-12-25T03:02:00Z_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: deep_
