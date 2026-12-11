---
phase: 03-doctor-cli-hardening
reviewed: "2026-12-10T23:42:00Z"
depth: deep
files_reviewed: 11
files_reviewed_list:
  - Cargo.toml
  - README.md
  - src/audit/mod.rs
  - src/audit/ssh.rs
  - src/cli/mod.rs
  - src/main.rs
  - src/sanitizer/mod.rs
  - src/semantic/mod.rs
  - src/sync/mod.rs
  - tests/e2e_lifecycle.rs
  - tests/fixtures/allowed_signers_rows.txt
findings:
  critical: 10
  warning: 5
  info: 0
  total: 15
  necessity: 1
status: issues_found
rechecked_commit: fc68a3a21fcc10c9be4d9af4af8dac66d036bbd7
---

# Phase 03 Code Review Report

**Reviewed commit** `017f869537c0692d019e9f9cf7af43cfbace7b59`

**Base commit** `62737bc0e957024d4f0733c593dc563e45304932`

**Depth** Deep

**Files reviewed** 11

**Status** Issues found

## Summary

The review found defects in the TypeSafe eligibility and approval checks, Git hook audits, signing checks, and init's handling of existing Git state. The GSD source filter excluded `Cargo.lock` from the file count. The dependency checks still used the locked graph. Graphify identified call sites from its `e9ec218d` snapshot, and the reviewed checkout supplied the source and line evidence.

The Phase 03 exit-contract table passed under nextest on Linux. Offline Clippy, cargo-machete, and the pinned cargo-deny check passed. Cargo-deny used a temporary copy of the advisory database and reported duplicate `syn` versions and yanked Serde packages already present in the base lockfile. The included global config and staged-index findings have isolated Git controls. Other findings are based on source inspection. Windows runtime behavior was unchecked.

## Narrative Findings (AI reviewer)

## Critical Issues

### CR-01: TypeSafe eligibility and approval refer to different file snapshots

**Severity:** BLOCKER

**File:** `src/main.rs:1406-1487`, `src/main.rs:1631`, `src/sync/mod.rs:167-197`, `src/sync/mod.rs:1769-1772`, `src/sync/mod.rs:1893-1906`

**Issue:** The status scan and template-logic check read the files independently of the later reads that supply the TypeSafe request. A concurrent edit can invalidate the outbound eligibility determined by the first reads. After a benign verdict, the authority records just the proposed bytes. A local-template push can replace a different version of the upstream policy because the reviewed original is absent from the authority and the staging transaction at `src/sync/staging.rs:183-201` checks path safety without checking the original content before replacement. The second project scan narrows this interval. It supplies no content precondition for the eventual replacement.

**Fix:** Use the same immutable original and candidate snapshots for classification, eligibility checks, transformation, scanning, and the request. Bind the approval to the original and proposed snapshots. At local publication, check the current original under the same synchronization used for replacement and withhold the edit when the original has changed. Preserve the existing fetched-head validation for remote mode.

### CR-02: Reinitialization replaces staged hook content

**Severity:** BLOCKER

**File:** `src/main.rs:422-435`, `src/main.rs:2173-2180`

**Issue:** Init preserves existing tracked hooks on disk, then runs `git update-index --add --chmod=+x` for every present hook. Git stages the worktree file along with the executable bit. A previously staged version is replaced and unstaged edits become part of the next commit. An isolated Git control with distinct staged and worktree strings verified that Git wrote the worktree string to the index.

**Fix:** Stage newly materialized hooks explicitly. Leave existing index contents untouched, or update only the mode of an existing stage-zero entry while retaining its object ID. Preserve unresolved entries and report them to the operator.

### CR-03: Local push accepts PR mode and updates templates directly

**Severity:** BLOCKER

**File:** `src/main.rs:1064-1101`, `src/main.rs:1217-1227`, `src/main.rs:1288-1294`, `src/cli/mod.rs:115-117`

**Issue:** Clap describes `--pr` as a request to open a GitHub PR. With no remote, push applies updates directly to the local template store and records the ancestor immediately. PR mode never runs because there is no remote cache. The same flag suppresses the new forced agent-rule publication notice, so the command can make a direct change without the disclosure associated with a direct push.

**Fix:** Reject `--pr` with exit 2 before loading templates or attempting semantic evaluation when there is no configured remote. Add a local-template control that checks the exit and preserves the template and ancestor.

### CR-04: Doctor passes hooks with a single unresolved Git index entry

**Severity:** BLOCKER

**File:** `src/audit/mod.rs:286-308`, `src/audit/mod.rs:317-338`

**Issue:** Git's stage field identifies unresolved entries. The parser discards it and the verdict uses the number of rows as the only conflict signal. An unresolved path with a single nonzero-stage entry and mode `100755` can pass when the working-tree hook is executable.

**Fix:** Parse stage and mode from every row. Warn on any nonzero stage and accept the executable index mode only for a stage-zero entry. Cover a single unresolved entry as well as a multi-entry conflict.

### CR-05: Disk warnings hide hook index failures

**Severity:** BLOCKER

**File:** `src/audit/mod.rs:222-235`, `src/audit/mod.rs:251-273`

**Issue:** A missing, empty, or nonregular hook returns a warning before `hook_index_modes` runs. The CLI can therefore downgrade a Git index failure to exit 1. It also omits the index diagnosis when an independently actionable disk warning exists. Phase 03 requires both sides to be checked and gives a failed Git query exit 2.

**Fix:** Run both observations for every hook. Combine disk and index findings at their highest severity so the one report per hook still includes both applicable remedies. Verify the case where an index query and a disk check both fail.

### CR-06: Doctor accepts a different effective hook path

**Severity:** BLOCKER

**File:** `src/audit/mod.rs:557-578`, `src/audit/mod.rs:222-225`

**Issue:** `hooks_path_status` trims the whole Git config value before checking it. Quoted values can have significant outer spaces. A different path can therefore pass as `scripts/hooks`, while doctor inspects the expected directory and Git selects another location.

**Fix:** Read the effective value using a NUL-delimited path query and preserve the value bytes. Resolve or compare the resulting path under Git's path semantics before auditing the hooks it selects.

### CR-07: Global signing checks miss included values and valid Git booleans

**Severity:** BLOCKER

**File:** `src/audit/mod.rs:125-170`, `src/audit/mod.rs:624-635`

**Issue:** The allowed-signers query enables included global config. The two adjoining signing queries omit `--includes` and compare untyped output against literals. Git may sign commits with included settings or a valid boolean spelling such as `yes`, yet doctor marks the host Critical and now exits 2. Both queries also discard subprocess errors before choosing the diagnosis. An isolated Git control confirmed that the direct query missed a value returned with `--includes`.

**Fix:** Use the status-aware helper with `--global --includes` for all three values. Use Git's boolean conversion for `commit.gpgsign`, and distinguish unsuccessful reads from a disabled or missing value.

### CR-08: Init registers the wrong include for nonstandard Git directories

**Severity:** BLOCKER

**File:** `src/main.rs:615-621`, `src/main.rs:2151-2167`, `src/audit/mod.rs:453-459`

**Issue:** Init always installs `../.gitconfig` into the local Git config. Git resolves that path relative to the config file that defines it, which can live outside the worktree with a separate Git directory. A linked worktree similarly shares the common config. If the main worktree lacks its own root configuration, initializing only the linked worktree leaves its new root configuration inactive. Init still reports success when the Git config write succeeds.

**Fix:** Determine the origin and scope where init will write the include. Resolve the intended root file against that origin, compare existing includes by resolved target, and use worktree-local configuration where an individual linked worktree needs its own include. Verify the effective include before reporting the baseline configured.

### CR-09: Doctor rejects an otherwise valid signer file because of comment encoding

**Severity:** BLOCKER

**File:** `src/audit/mod.rs:666-676`, `src/audit/ssh.rs:191-219`, `src/audit/ssh.rs:251-260`

**Issue:** The host reads the entire allowed-signers file with `read_to_string` before the parser can skip full-line comments or ignore trailing comments. A comment saved in a legacy encoding causes an exit 2 even when all signer fields meet the grammar. Phase 03 explicitly accepts free-text key comments.

**Fix:** Read the file as bytes and ignore comment bytes before decoding any textual fields used by the parser. Keep strict validation on the structural fields and include a valid key with a non-UTF-8 comment in the fixture.

## Warnings

### WR-01: Init saves its ledger before a required comparison can fail

**Severity:** WARNING

**File:** `src/main.rs:615-674`, `tests/e2e_lifecycle.rs:7825-7867`

**Issue:** Init persists the proposed ancestor state and writes Git settings before it compares tracked missing files. The comparison can now terminate with exit 2 after state and settings have changed. The regression test asserts the failure and retry result without checking what the failed invocation persisted.

**Fix:** Compare tracked missing files before committing the proposed ledger and Git configuration. Give the scan the proposed state explicitly if it needs that version. Check the before-and-after ledger and Git settings in the failure test.

### WR-02: Loopback curl test can hang and uses inherited curl configuration

**Severity:** WARNING

**File:** `src/semantic/mod.rs:647-700`

**Issue:** The curl round-trip test uses a blocking accept and waits for the server thread. Its socket read timeout begins after accept. The test curl command loads default config and has no transfer timeout. Host proxy settings or a curl configuration that diverts the request can leave the test waiting on a connection that never arrives.

**Fix:** Give accept, curl, and socket operations a deadline. Pass `-q` first and explicitly bypass proxies for the loopback fixture. Use the bounded process runner for the curl invocation.

### WR-03: Agent-rule diagnostics say force is the only publication path

**Severity:** WARNING

**File:** `src/main.rs:1162-1178`, `src/main.rs:1665-1690`, `src/main.rs:1623-1632`

**Issue:** The skip and status messages tell operators that an agent-rule edit requires `--force`. A successful TypeSafe verdict can now authorize an ordinary edit. The message offers a security override even when an authorized retry is available.

**Fix:** Distinguish edits from deletions and describe the missing authorization. For edits, report the actual TypeSafe reason and preserve ordinary retry as an option. Keep the explicit-force language for a deletion.

### WR-04: Impossible-state guard for transformed TypeSafe UTF-8

**Severity:** WARNING

**File:** `src/main.rs:1452-1479`, `src/sync/mod.rs:1725-1748`

**Category:** necessity

**Issue:** Both inputs already come from `read_typesafe_text` as `String`. For valid UTF-8, `publish_bytes` can only emit bytes taken from Rust strings after path and line-ending transformations. Its byte-preserving branch is reachable only for invalid UTF-8 input. The outbound caller's encoding failure therefore cannot occur.

**Fix:** Share a text transformation that returns `String` for text callers. Let `publish_bytes` preserve binary files separately after deciding whether it has text.

---

_Reviewer: gsd-code-reviewer_

## Repair re-review

The first repair review inspected `7b897e8`. The follow-up review inspected `fc68a3a` and confirmed the three material follow-up fixes. See [the disposition ledger](03-REVIEW-DISPOSITION.md).

- CR-01 is fixed within the documented local and remote publication model. Original, candidate and prepared bytes are bound to approval, uncertain agent override metadata withholds evaluation, and local UDE pushes sharing a template root coordinate through state handling. Concurrent writes by noncooperating external tools remain unverified.
- CR-03 through CR-07 and CR-09 are fixed. CR-02 and CR-08 remain open as separate init defects.
- WR-04 is fixed by typed text transformation. WR-01 through WR-03 remain open.

### CR-10: Valid Git index descendants reported as malformed

**Severity** BLOCKER

**File** `src/audit/mod.rs`

The first repair returned the wrong severity for a hook path that was a directory with a tracked descendant. The follow-up validates these records and checks the mode and stage of only the exact hook path. The real-Git fixture verified warning exit 1. Fixed in `aa2c3e9`.

### WR-05: Remote progress can announce success before publication is confirmed

**Severity** WARNING

**File** `src/main.rs` and `src/sync/mod.rs`

Remote output can report success before fetched-base validation or say it opened a proposal after a no-change result. This review finding remains open. Canonical-branch and ancestor-state behavior were verified independently in the proposal and direct-push controls.
