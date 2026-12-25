---
phase: 08-system-discovery
fixed_at: 2026-12-25T03:57:35Z
review_path: 08-REVIEW.md
iteration: 1
findings_in_scope: 8
fixed: 8
skipped: 0
status: all_fixed
source_commit: 9b29b41d55602d04e83f69347496480b01915977
---

# Phase 08 Review Fixes

All findings are tracked in [Eidetic issue #13](https://github.com/denniyahh/eidetic/issues/13).

## Fixed Issues

### CR-01: `rpm-ostree` reports `complete` while requested package changes are dropped

**Files modified:** `src/scan/parse.rs`, `src/scan/packages.rs`, `src/scan/tests/packages.rs`, `tests/phase08_properties.rs`

**Commits:** `a0c3ee5`, with tests in `ae358a0` and `4a4c924`

The parser reads the lists for local file overrides, local base replacements and remote base replacements. Each request is listed with its own origin and identity. Requested modules, and remote replacements without a matching request, make the row partial. The key types come from the public rpm-ostree source. `rpm_ostree_reports_overrides` and three more tests failed first.

### WR-01: Linked Homebrew formulae are skipped in a `complete` row, and the gap is not documented

**Files modified:** `src/scan/tools.rs`, `src/scan/tests/tools.rs`, `docs/SPECIFICATION.md`

**Commits:** `92942e3`, `531b1a2` and `9b29b41`, with tests in `8fca59a` and `9f6b33c`

A link out of its directory now makes the Homebrew or mise row partial. This replaces the documented mise gap. The first version also lowered the row for aliases that stay behind when a version is removed. The host check showed this, and `9b29b41` narrowed the rule. The verifier then found that a link to a hidden entry still counted as an alias, which `8d9195b` fixed, with the test in `4ea0155`.

### WR-02: `resolve_tool` accepts home executables when the home is unknown or `HOME` is different

**Files modified:** `src/scan/tests/packages.rs`, `docs/SPECIFICATION.md`, `src/scan/host.rs`

**Commits:** `d89df24`, with the test in `a805804`

Programs below `/home`, `/var/home` and `/root` are refused as well as those in the current home and Homebrew prefix. `tool_boundary_refuses_every_home` failed first.

### WR-03: `--root` is resolved on the main thread without a time limit

**Files modified:** `src/scan/mod.rs`, `src/scan/projects.rs`, `docs/SPECIFICATION.md`

**Commits:** `ab76a5f`, with the test in `8292167`

The check of `--root` runs on its own thread for at most 5 s. Without an answer the scan goes on and only `projects` is affected.

### IN-01: `systemctl` exit 1 with rows counts as `complete`

**Files modified:** `src/scan/services.rs`, `src/scan/host.rs`

**Commits:** `b15eac8`, with the test in `56ccbd9`

Rows from a `systemctl` that exited 1 are kept as partial with `provider-error`.

### IN-02: A refused tool is reported as `provider-missing`

**Files modified:** `docs/SPECIFICATION.md`

**Commits:** `506e619`

The documented meaning of `provider-missing` covers a tool that exists only in a refused place.

### IN-03: Every working directory error is `access-denied`

**Files modified:** `src/scan/mod.rs`, `tests/e2e_lifecycle.rs`

**Commits:** `14f40d5`, with the test in `786bd0a`

The error of the working directory is mapped to its real reason.

### IN-04: The property guard cannot notice a missing target

**Files modified:** `.github/workflows/property-tests.yml`

**Commits:** `c1f06b6`

The Phase 8 property target has its own step, which fails when the file is renamed. The hosted run is still open.

## Verification

At `9b29b41` the full locked suite passed on the Linux host: 997 passed, 0 failed, 1 skipped. Formatting and locked Clippy over all targets passed. The six Phase 08 properties passed with 1,024 cases at `531b1a2`, before the last change to the link rule, which they do not cover.

Mutation testing of the changed lines did not run, because the permission check blocked it. Eight single-line control edits replaced it, and each failed its test. One earlier full run during the fixes failed with its output cut off, so the failing test of that run is unknown. The runs after it passed, apart from one failure of the known loopback fixture in issue #12.

At `8450644` the same code was replayed onto `origin/develop` as `8a2f110` on the local branch `feature/phase-08-code`. The full locked suite passed there: 998 passed, 0 failed, 1 skipped. The six properties passed with 1,024 cases. Formatting, Clippy, cargo-machete and cargo-deny passed.

No independent second review of the fixes has been done. The external review before the pull request is marked ready covers them.
