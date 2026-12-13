# Phase 3: Doctor & CLI Hardening - Research

**Researched:** 2026-11-20
**Domain:** Rust CLI diagnostics (OpenSSH key wire format, git config/index semantics), POSIX exit-code contract, fail-closed gating of an external classification API
**Confidence:** HIGH for codebase facts, git and OpenSSH behaviour (probed on this host); MEDIUM for TypeSafe response semantics (official docs, not probed live)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions
The operator delegated every gray area and the todo triage to Claude ("you decide", 2026-11-20).
Every decision below is therefore Claude's call. The operator can overturn any of them before
planning.

### Exit-code contract (CLI-04)
- **D-01:** Every subcommand uses the existing constants `EXIT_DRIFT = 1` and `EXIT_HARD_FAILURE = 2`
  in `src/main.rs`. Bare `std::process::exit(1)` / `exit(2)` literals are replaced by the constants.
  Exit 0 only when nothing needs attention.
- **D-02:** Meaning: **1** = the operator should look but nothing is broken or unsafe (drift, a
  skipped or refused file, a doctor warning). **2** = a security invariant is violated, or UDE could
  not do its job (missing required tool, I/O or git failure, unparseable state). Phase 1/2 carry
  forward: refusals (secret, boundary, reversibility, policy shift) stay exit 1, with nothing
  published.
- **D-03:** Doctor: `Critical` → 2, `Fail` → 2 (it is a system failure: required tool missing, not a
  git repo), `Warning` → 1. Today a warning exits 0 and `Fail` exits 1.
  — **Reversibility:** costly — scripts and CI will branch on doctor's exit code.
- **D-04:** So that a warning stays meaningful, a missing *optional* tool (cargo, zig, gitleaks, mise,
  podman) is no longer a warning. Add an informational status (e.g. `CheckStatus::Info`) that prints
  and serialises but never affects the exit code. Without this, doctor would exit 1 on almost every
  machine. JSON output gains a variant, which is an additive change.
- **D-05:** `ude sync status` exits 1 when any managed file is not in sync (locally modified, upstream
  modified, conflict, deleted), and 0 only when everything is in sync. This reverses Phase 1's
  "status exits 0 on drift", as CLI-04 requires. — **Reversibility:** costly — a published CLI
  contract that scripts will rely on.
- **D-06:** A test table drives the contract: one row per subcommand outcome (clean → 0, drift or
  refusal → 1, hard failure → 2), asserting the exit code *and* the stderr text. The suite includes at
  least one row per exit value per command, so a mapping that collapses to one code fails.

### SSH allowed_signers parsing (CLI-01)
- **D-07:** Parse each non-blank, non-`#` line of `allowed_signers` in OpenSSH format:
  `principals [options] keytype base64 [comment]`. Base64-decode the body and check the wire format:
  a length-prefixed type string equal to the declared keytype, then the type's fields with no
  trailing bytes. For `ssh-ed25519`, exactly one 32-byte key string.
- **D-08:** Other OpenSSH key types (`ssh-rsa`, `ecdsa-sha2-*`, `sk-*@openssh.com`) are accepted when
  their wire structure is well-formed: type string matches, every length prefix is in bounds, no
  trailing bytes. Only ed25519 gets full field validation. Rejecting valid RSA/ECDSA signers would
  break working setups for no security gain.
- **D-09:** Any malformed key line → `Critical`, naming the file and line number, never the key bytes.
  A file with no valid key line → `Critical` (as today). A missing principal or an unknown key type
  is also malformed.
- **D-10:** The parser is a pure function over `&str` with unit tests: a valid ed25519 line; a corrupted
  base64 body; a truncated key; a type-string mismatch (body says `ssh-rsa`, line says `ssh-ed25519`);
  trailing bytes; a valid RSA line. Fixtures are built at runtime from known bytes, not pasted real
  keys. A `proptest` checks that arbitrary input never panics.

### Hook mode audit (CLI-02)
- **D-11:** For each hook in `scripts/hooks/`, check both the disk mode (any `0o111` bit, on Unix) and the
  git index mode. Pass only when the disk mode is executable *and* (the index says `100755`, or the
  hook is untracked). Each mismatch is a `Warning` that names which side is wrong and its remedy
  (`chmod +x` or `git update-index --chmod=+x`). Today the disk mode is read only for untracked hooks.
- **D-12:** If the `git ls-files --stage` call itself fails, that is a `Fail` (exit 2), not a silent
  empty string. Today `.ok()…unwrap_or_default()` turns the failure into "untracked".

### Include resolution and repo detection (CLI-03)
- **D-13:** Doctor finds the repository with `git rev-parse --show-toplevel` and `--git-dir`, not
  `repo_path.join(".git").exists()`, so it works from a subdirectory and in worktrees.
- **D-14:** Each `include.path` value is resolved the way git resolves it: relative paths against the
  directory of the config file that holds them (`.git/` for the local config), `~/` expanded. The
  result is canonicalised and compared with the canonical `<toplevel>/.gitconfig`. String-comparing
  `../.gitconfig` / `.gitconfig` is dropped. (The roadmap's "`.gitconfig.repo`" is the upstream
  template `templates/projects/generic/gitconfig.repo`; the project-side file is `.gitconfig`.)
- **D-15:** Tests: run doctor from a subdirectory of a clean repo → no include warning, as a control
  against the string match it replaces; an include that points at a different file → warning; a
  worktree → passes.

### TypeSafe fail-closed (SEC-05)
- **D-16:** Only a `benign_rephrase` verdict with confidence ≥ 0.85 **and** a top-two margin ≥ 0.20 may
  authorise publishing agent rules (`allow_agent_rules = true`). Everything else is fail-closed: a
  lower score, a missing margin data, `project_exception`, `Uncertain`, a parse error, a timeout or
  a missing key. Fail-closed means the agent rules are not published, the other files still are, the
  reason goes to stderr, and push exits 1, following the D-10 skip pattern from Phase 1. This
  replaces today's "bypassed" notice, which then pushes without the rules and exits 0.
- **D-17:** Thresholds are named constants (`0.85`, `0.20`). The margin is top choice minus runner-up.
  If the API returns no per-choice scores, so no margin can be computed, the verdict fails closed.
  The researcher must confirm what the System One response returns; do not assume a field exists.
- **D-18:** `policy_shift` without `--force` keeps refusing (exit 1). `--force` keeps its current
  meaning: the operator authorises the agent rules and TypeSafe is advisory only.
- **D-19:** Scan before sending: run `check_secrets` on **both** the local and the upstream text. A hit
  in the local text refuses the push (exit 1, rule name and file, never the value; as today). A hit in
  the upstream text means no API call; the check fails closed (D-16), and stderr names the upstream
  template path. Neither text is sent if either has a hit.
- **D-20:** Never send local-only or overridden content: if `.agents/AGENTS.md` is local-only
  (`is_local_only_path`) or in `SyncStatus::Overridden`, skip the API call. It is not publishable
  anyway. The symlink refusal stays.
- **D-21:** Tests use a fake TypeSafe endpoint (an injectable URL or transport), with no network. They
  cover: benign at 0.90/0.30 → published (the positive control); benign at 0.84 → skipped, exit 1;
  benign at 0.90/0.19 → skipped, exit 1; timeout → skipped, exit 1; an upstream secret → the fake
  endpoint records **zero** requests; local-only or overridden → zero requests. Assert on the request
  count, not only on the exit code.

### Claude's Discretion
- Exact names (`CheckStatus::Info`, helper functions), the parser module layout, and whether the
  key parser lives in `src/audit/` or a new `src/audit/ssh.rs`.
- How the TypeSafe transport is made injectable for tests, without printing or logging the API key.
- Whether `curl` stays the transport. `curl`'s `--max-time 15` bound must stay, or be replaced by an
  equivalent bound.

### Folded Todos
- **"Register hooks and gitconfig when init runs in a monorepo subdirectory"**, the **doctor half
  only**: doctor uses `rev-parse`-based repo detection (D-13), so `ude doctor --repo <subdir>` no
  longer says "not a git repository". The init half stays in the todo (see Deferred).

### Deferred Ideas (OUT OF SCOPE)
- Check that `user.signingkey`'s public key is present in allowed_signers: a new doctor check, beyond CLI-01.

### Reviewed Todos (not folded)
- **Register hooks and gitconfig in a monorepo subdirectory (init half):** a design choice with
  repo-wide effects (`core.hooksPath` is shared across subprojects); it belongs with init work, not doctor.
- **Never publish files that init kept over the shared template:** a push-classification change (a new
  state class), not a TypeSafe transmission rule. Phase 3 covers only "overridden files never go to the API" (D-20).
- The other 14 matches were keyword-only overlaps (sanitizer, push, init and tooling items) with no
  Phase 3 requirement behind them.

</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| CLI-01 | Host doctor implements strict OpenSSH public key parser validating `ssh-ed25519` key structures and comment metadata. | Pattern 1 (tokenizer + wire reader), OpenSSH acceptance probe table, `base64ct` strict padded decoding, Pitfalls 1-3 |
| CLI-02 | Doctor audits both filesystem executable permissions and Git index mode flags (`100755` vs `100644`) for all repository hooks. | Pattern 4 (two-sided matrix), `git ls-files --stage` exit semantics probe, Pitfall 7 |
| CLI-03 | Repo doctor canonicalizes relative include paths relative to the Git repository root (`.git/`) to prevent false warnings in subdirectories. | Pattern 3 (`rev-parse` + `--show-origin -z --type=path`), worktree probe (Finding F2), Pitfalls 4-6 |
| CLI-04 | All CLI subcommands enforce the strict POSIX exit code contract (`0` = clean, `1` = warning/drift, `2` = critical failure). | Pattern 2 (pure exit mapping), exit-site inventory, status-variant mapping, clap/panic exits (Pitfalls 9-10) |
| SEC-05 | TypeSafe semantic drift evaluation fails closed below 0.85 confidence or 0.20 top-two margin, and never transmits unscanned or local-only content. | Pattern 5 (pure gate), TypeSafe response schema, threshold math (Finding F3), fake endpoint via existing curl stub, Findings F1/F4 |
</phase_requirements>

## Summary

Every change in this phase lands in three files the planner already named (`src/audit/mod.rs`, `src/semantic/mod.rs`, `src/main.rs`), plus one small visibility change in `src/sync/mod.rs` and test updates in `tests/e2e_lifecycle.rs`. No new subcommand and no architectural change is needed. The single new dependency recommended is `base64ct` (RustCrypto, strict padded Base64) for CLI-01; everything else reuses existing helpers (`run_bounded`, `run_bounded_with_input`, `Sanitizer::check_secrets`, `refuse_symlink_under`).

The research turned up five facts that change how the CONTEXT decisions must be implemented (Findings F1-F5 below). Two of them contradict a premise in CONTEXT.md: today a TypeSafe error already makes push exit 1 whenever `.agents/AGENTS.md` is locally modified (F1), and in a linked worktree git resolves `include.path = ../.gitconfig` to the *main* checkout's `.gitconfig`, so "compare with `<toplevel>/.gitconfig`" (D-14) makes the worktree case of D-15 fail (F2). A third is arithmetic: with three Choice options, confidence ≥ 0.85 already forces a top-two margin ≥ 0.80, so the 0.20 margin gate only bites when the response's `confidence` disagrees with its `probabilities` (F3).

**Primary recommendation:** Implement each guard as a pure, unit-tested function (key-line parser, doctor exit mapping, include-target comparison, hook-mode verdict, TypeSafe authorisation gate) and keep `main.rs` as thin wiring; drive e2e coverage through the existing `ude_command` / `typesafe_stub_cli` fixtures, extended so the curl stub returns a canned response and counts invocations.

### Findings that change the implementation (evidence against CONTEXT premises first)

- **F1 — D-16's "today ... pushes without the rules and exits 0" is only half true.** [VERIFIED: src/main.rs:1054, 1139-1145, 1320-1326; src/sync/mod.rs:1772-1778] On `Err(e)` main prints `"TypeSafe semantic evaluation bypassed"` and leaves `allow_agent_rules = force` (false). `push_updates` then pushes `.agents/AGENTS.md` into `skipped_boundary` when its status is `LocallyModified` or `LocalDeleted` (sync/mod.rs:1736-1739 `matches!(state.status, SyncStatus::LocalDeleted | SyncStatus::LocallyModified)`), and main exits `EXIT_DRIFT` for a non-empty `skipped_boundary`. So exit 0 happens only when AGENTS.md is *not* a publish candidate. But the TypeSafe call is gated on `local_txt != up_txt` (main.rs:1083), which is also true when only *upstream* changed (`UpstreamModified`). **Implication:** gate the API call on AGENTS.md being a publish candidate (`LocallyModified`), not on text inequality; otherwise a D-16 "exit 1 on failure" would fire on pushes that publish nothing and would send text that has no publish decision attached. The fail-closed exit can then flow through the existing `skipped_boundary` → `EXIT_DRIFT` path, with the TypeSafe reason printed to stderr beside it.
- **F2 — worktrees: D-14 and D-15 conflict as written.** [VERIFIED: probe in scratch repo, git 2.56.1] In a linked worktree, `git config --local` reads the common dir's `config`; its relative `include.path=../.gitconfig` resolves against that file's directory, i.e. `<main checkout>/.git/../.gitconfig`. Probe output from the worktree: `file:/…/incprobe/repo/.git/../.gitconfig	ude.marker=main` while the worktree's own `.gitconfig` said `marker = worktree`. **Recommendation (within Claude's discretion, D-15 was delegated):** Pass when the resolved include equals the canonical `<toplevel>/.gitconfig` **or**, in a linked worktree, the canonical `.gitconfig` of the main worktree (the parent of `--git-common-dir` when that dir is named `.git`). Anything else is a Warning naming the resolved path. Keep D-15's worktree test, asserting this rule.
- **F3 — the margin gate is redundant for a self-consistent 3-option answer.** [CITED: docs.typesafe.ai/confidence.md] Choice confidence is `(p_max − 1/n) / (1 − 1/n)`; for n = 3 that is `(3·p_max − 1)/2`. Confidence ≥ 0.85 ⇔ p_max ≥ 0.90 ⇒ runner-up ≤ 0.10 ⇒ margin ≥ 0.80. The margin (computed from `probabilities`) therefore only fails when the server's `confidence` field disagrees with its `probabilities` — which makes it a useful cross-check on the two fields, not dead code. D-21's fixtures "0.90/0.30" and "0.90/0.19" cannot come from a consistent distribution; they are fine as fake-endpoint payloads (they test each guard alone), but the planner should not describe them as realistic API output, and should also unit-test the gate function directly.
- **F4 — `is_local_only_path(".agents/AGENTS.md", false)` is always `true`.** [VERIFIED: src/sanitizer/mod.rs:331-336] `if first == ".agents" { if allow_agent_rules && full_rel == ".agents/AGENTS.md" { return false; } return true; }`. D-20's local-only test must call it with `true` (equivalently `push_boundary(path)` is `PushBoundary::Never`), or every push would skip the call. The Overridden check needs `check_for_override` (sync/mod.rs:4207, currently private `fn check_for_override(local_root: &Path, rel: &Path) -> bool`) to become `pub` (or a `pub fn` wrapper); it detects `.agents/AGENTS.local.md` and `.ude/overrides/.agents/AGENTS.md`.
- **F5 — an existing e2e test will break under CLI-01.** [VERIFIED: tests/e2e_lifecycle.rs:295-298, 321-325] `test_doctor_critical_security_exit_code_2_and_negative_control` writes `"alice@example.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI...\n"` as its *passing* control and asserts `assert_ne!(doctor_fixed.status.code(), Some(2), …)`. That body is truncated and becomes Critical (exit 2). The fixture must be rebuilt from known bytes (D-10), e.g. base64 of `00 00 00 0b "ssh-ed25519" 00 00 00 20 <32 bytes>`.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| allowed_signers parsing (CLI-01) | Audit module (pure fn over `&str`) | — | Format validation is deterministic; no I/O beyond reading the file |
| Hook mode audit (CLI-02) | Audit module | git subprocess (`ls-files --stage`) | Disk mode from `std::fs`, index mode from git |
| Repo detection + include resolution (CLI-03) | Audit module | git subprocess (`rev-parse`, `config --show-origin`) | git is the authority on its own path semantics |
| Exit-code contract (CLI-04) | CLI dispatcher (`src/main.rs`) | Audit (`CheckStatus` severity) | Only main calls `process::exit` (verified: no `process::exit` outside main.rs) |
| TypeSafe gating (SEC-05) | Semantic module (pure gate + client) | CLI dispatcher (publish decision), sanitizer (scan), external API | The verdict is advisory data; the publish decision stays in local code |

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `base64ct` | 1.8.3 (`features = ["alloc"]`) | Strict RFC 4648 padded Base64 decode of the key body | RustCrypto crate; rejects unpadded and non-canonical input, which matches OpenSSH's own acceptance (probe below) [VERIFIED: cargo info; scratch compile probe] |
| `proptest` | 1.6 (already a dev-dependency) | D-10 "arbitrary input never panics" | Already in `Cargo.toml` `[dev-dependencies] proptest = "1.6"` [VERIFIED: Cargo.toml] |
| `serde` / `serde_json` | existing | `CheckStatus::Info` serialisation; TypeSafe response | Already used; `#[serde(tag = "status", content = "message")]` makes `Info(String)` serialise as `{"status":"Info","message":…}` [VERIFIED: src/audit/mod.rs:5-12] |

### Supporting (existing, reuse)
| Item | Location | Use |
|------|----------|-----|
| `run_bounded(cmd, label, timeout)` | src/process.rs:125 | every git call (already used by doctor) |
| `run_bounded_with_input(cmd, label, timeout, input: Vec<u8>)` | src/process.rs:137-147 | replace the raw `Command::new("curl")…spawn()` in semantic/mod.rs:134-162; adds process-group kill and env scrubbing; keep curl's `--max-time 15` |
| `LOCAL_TIMEOUT` / `NETWORK_TIMEOUT` | src/process.rs:12, 15 (`Duration::from_secs(30)` / `Duration::from_secs(60)`) | bounds |
| `Sanitizer::check_secrets(&self, content: &str) -> SanitizationResult` | src/sanitizer/mod.rs:210 | both-sided pre-transmission scan (D-19) |
| `EXIT_DRIFT: i32 = 1`, `EXIT_HARD_FAILURE: i32 = 2` | src/main.rs:17-19 | the only exit literals allowed (D-01) |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `base64ct` | `base64` 0.23.1 | Also legitimate; default features include `simd-unsafe` (would need `default-features = false`), and its default engine semantics differ; no advantage here |
| `base64ct` | 25-line hand-written decoder | No new dependency, but padding/canonical-bit rules are exactly where hand-rolled decoders go wrong |
| hand-written wire reader | `ssh-key` crate | Full OpenSSH parsing, but latest is `0.7.0-rc.12` (pre-release) with a large RustCrypto tree; D-08 only asks for structural checks |

**Installation:**
```toml
# Cargo.toml [dependencies]
base64ct = { version = "1.8", features = ["alloc"] }
```
Then `mise run supply-chain` (cargo-deny): license `Apache-2.0 OR MIT` is on the allow list in `deny.toml` [VERIFIED: deny.toml allow = ["Apache-2.0", …, "MIT", …]].

## Package Legitimacy Audit

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| base64ct | crates.io | first published 2021-01-21 | 11.7M/wk | github.com/RustCrypto/formats | OK | Approved |
| base64 (alternative only) | crates.io | first published 2015-12-04 | 43.6M/wk | github.com/marshallpierce/rust-base64 | OK | Not recommended (see Alternatives) |

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none
Source: `gsd-tools query package-legitimacy check --ecosystem crates base64ct base64` this session. Crates have no postinstall hook; build scripts: none known for base64ct [ASSUMED — confirm with `cargo tree -e build` after adding].

## Architecture Patterns

### System Architecture Diagram

```
ude doctor [--repo P] [--format json]
   │
   ├─► audit_host ──► which(tool) ──► Pass | Fail(required) | Info(optional)        (D-04)
   │              └─► read $XDG_CONFIG/git/allowed_signers
   │                     └─► for each non-blank, non-# line: parse_signer_line()
   │                            tokenize → principals → [options] → keytype → base64 → [comment]
   │                            base64ct decode → wire reader (len-prefixed fields, no trailing bytes)
   │                            any malformed line / zero valid lines ─► Critical(file:line)
   │
   ├─► audit_repo(P) ─► git rev-parse --show-toplevel / --absolute-git-dir / --git-common-dir
   │                    fail ─► Fail (exit 2)                                         (D-13)
   │                 ├─► include: git config --local --show-origin -z --type=path --get-all include.path
   │                 │      resolve value vs dirname(origin) → canonicalize → compare targets  (D-14, F2)
   │                 ├─► hooks: disk mode (0o111) × index mode (ls-files --stage)    (D-11, D-12)
   │                 └─► state.json tracking check (unchanged)
   │
   └─► doctor_exit_code(all reports): any Critical|Fail → 2; any Warning → 1; else 0  (D-03)

ude sync push
   ├─► AGENTS.md publish candidate? (LocallyModified, not Overridden, not local-only) ─ no ─► no API call
   ├─► refuse_symlink_under (both sides)  ─ err ─► skip call
   ├─► check_secrets(local)  ─ hit ─► refuse push, exit 1 (rule + file, never value)   (D-19)
   ├─► check_secrets(upstream) ─ hit ─► no API call, fail closed (names upstream path)
   ├─► TypeSafe client (curl via run_bounded_with_input) ─► SystemOneResponse
   ├─► authorize_agent_rules(answer): benign_rephrase ∧ conf ≥ 0.85 ∧ margin ≥ 0.20 ─► allow
   │      policy_shift ∧ ¬force ─► refuse, exit 1;  --force ─► allow (advisory)          (D-18)
   │      anything else ─► fail closed: reason → stderr, allow = false                  (D-16)
   └─► push_updates(allow_agent_rules) ─► skipped_boundary non-empty ─► exit 1
```

### Recommended Project Structure
```
src/audit/
├── mod.rs        # AuditReport, CheckStatus (+Info), Auditor, repo/hook/include checks
└── ssh.rs        # NEW: parse_allowed_signers / parse_signer_line + wire reader (pure, unit + proptest)
src/semantic/mod.rs   # gate fn + thresholds; client switched to run_bounded_with_input
src/main.rs           # doctor_exit_code(), status exit, TypeSafe wiring
```

### Pattern 1: allowed_signers line parser (CLI-01)
**What:** a tokenizer that honours double quotes, then a strict wire-format reader.
**Field grammar** [VERIFIED: local `man ssh-keygen` ALLOWED SIGNERS, OpenSSH_10.6p2]: "principals, options, keytype, base64-encoded key. Empty lines and lines starting with a `#` are ignored as comments." Options: "comma-separated option specifications. No spaces are permitted, except within double quotes." Supported option keywords (case-insensitive): `cert-authority`, `namespaces=`, `valid-after=`, `valid-before=`.

**OpenSSH ground truth, probed this session with `ssh-keygen -Y verify`** (a real ed25519/ecdsa key in scratch; each line written alone to an allowed_signers file):

| Line shape | OpenSSH |
|---|---|
| `a@x ssh-ed25519 <b64>` | ACCEPT |
| …` <b64> some comment here` (trailing comment) | ACCEPT |
| `"a@x" ssh-ed25519 <b64>` (quoted principal) | ACCEPT |
| `a@x namespaces="fi le,file" <key>` (space inside quoted option) | ACCEPT |
| leading whitespace; TAB as separator; `b@y,a@x` | ACCEPT |
| body truncated by 4 chars; body with `!!!!`; `ssh-rsa` declared over an ed25519 blob | REJECT `invalid key` |
| ed25519 blob + 5 trailing bytes; ed25519 key string of 31 bytes | REJECT `invalid key` |
| ecdsa body with its `=` padding removed | REJECT `invalid key` |
| no principal (`ssh-ed25519 <b64>` alone) | REJECT |
| `valid-before=20991231` (unquoted) | REJECT `bad options: missing start quote` |
| `bogus-opt` | REJECT `bad options: unknown key option` |

Ed25519 blob layout [VERIFIED: `od` of a freshly generated key, 51 bytes]: `00 00 00 0b` `"ssh-ed25519"` `00 00 00 20` + 32 key bytes. Other types' field lists, for D-08 structural checks [ASSUMED from RFC 4253 `6.6, RFC 5656 `3.1, OpenSSH PROTOCOL.u2f — confirm against those texts]:

| keytype | fields after the type string |
|---|---|
| `ssh-ed25519` | string key (exactly 32 bytes) |
| `ssh-rsa` | mpint e, mpint n |
| `ecdsa-sha2-nistp256` / `-nistp384` / `-nistp521` | string curve id (must equal the suffix), string Q |
| `sk-ssh-ed25519@openssh.com` | string key (32 bytes), string application |
| `sk-ecdsa-sha2-nistp256@openssh.com` | string curve id `nistp256`, string Q, string application |

**Example (shape, not final code):**
```rust
// src/audit/ssh.rs — pure, no I/O. Error text never contains key bytes (D-09).
pub enum SignerLineError { NoPrincipal, BadOptions, UnknownKeyType, BadBase64, Truncated, TypeMismatch, BadKeyLength, TrailingBytes }

fn read_string<'a>(buf: &mut &'a [u8]) -> Result<&'a [u8], SignerLineError> {
    if buf.len() < 4 { return Err(SignerLineError::Truncated); }
    let len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    let rest = &buf[4..];
    if rest.len() < len { return Err(SignerLineError::Truncated); }   // bounds before slicing
    let (field, tail) = rest.split_at(len);
    *buf = tail;
    Ok(field)
}
// decode: base64ct::Base64::decode_vec(token) — padded, strict; map Err to BadBase64.
// then: type == declared keytype, per-type fields, buf.is_empty() else TrailingBytes.
```
Tokenizer rule: split on ASCII space/TAB outside double quotes; after principals, if the next token is a known keytype it is the key, otherwise it is the options field and the token after it must be a keytype (this is how the probed cases above all classify).

### Pattern 2: one pure exit mapping per command (CLI-04)
```rust
// src/main.rs
fn doctor_exit_code(reports: &[audit::AuditReport]) -> Option<i32> {
    if reports.iter().any(|r| r.is_fail()) { Some(EXIT_HARD_FAILURE) }   // is_fail covers Fail|Critical
    else if reports.iter().any(|r| r.is_warning()) { Some(EXIT_DRIFT) }
    else { None }                                                        // Info and Pass never count
}
```
`is_fail` already matches `Fail(_) | Critical(_)` [VERIFIED: src/audit/mod.rs:22-24]. Both the JSON branch (main.rs:62-67) and the text branch (126-147) must use the same function; today they duplicate the literals `exit(2)` / `exit(1)`.

**Bare literals to replace (D-01)** [VERIFIED: rg `exit\(` src/main.rs]: lines 63, 65, 133, 141 (doctor), 1097, 1110 (TypeSafe), 1335 (`PushResult::SecretBlocked`). No other file calls `process::exit`.

**`ude sync status` (D-05) variant mapping** — `SyncStatus` has 13 variants [VERIFIED: src/sync/mod.rs:18-41: `InSync, LocallyModified, UpstreamModified, Merged, Conflicted, Overridden, LocalDeleted, UpstreamDeleted, MissingUpstream, BothDeleted, Unmanaged, Absent, ConflictPending`]. Recommended: exit 1 if any of `LocallyModified, UpstreamModified, Merged, Conflicted, LocalDeleted, UpstreamDeleted, BothDeleted, ConflictPending`; informational (no effect) for `InSync, Overridden, MissingUpstream, Unmanaged, Absent` — these are stable states the operator chose or that no command changes. The planner should list this mapping in the plan so the test table has one row per class.

**Commands without an exit-1 outcome:** init/project init has only `EXIT_HARD_FAILURE` exits (no `EXIT_DRIFT` in main.rs:149-720 [VERIFIED: rg]); `sync resolve` exits 0 or 2 (main.rs:1652-1674). D-06's "one row per exit value per command" should read "per exit value the command can produce".

### Pattern 3: repository detection and include resolution (CLI-03)
```text
git -C <repo_path> rev-parse --show-toplevel          → toplevel (fail ⇒ Fail "not a git repository", exit 2)
git -C <repo_path> rev-parse --path-format=absolute --git-common-dir
git -C <toplevel> config --local --show-origin -z --type=path --get-all include.path
   output: "file:<origin>\0<value>\0" pairs; exit 1 = no include.path set (not an error)
```
Probed facts [VERIFIED: scratch repo, git 2.56.1]: `--type=path` expands `~/x.gitconfig` to `/home/<user>/x.gitconfig` and leaves `../.gitconfig` relative; the origin prints as `file:.git/config` **relative to the toplevel even when git runs from a subdirectory**, and absolute in a worktree; `git config --get-all no.such` exits 1. Resolve: `origin_dir = toplevel.join(origin).parent()` when origin is relative, else `origin.parent()`; target = `origin_dir.join(value)` when value is relative; then `std::fs::canonicalize` both sides (a non-existent target is a Warning that names it). Run every repo git call with `current_dir(toplevel)`, and `scripts/hooks` / `.gitconfig` paths are relative to the toplevel, not to `repo_path`.

### Pattern 4: two-sided hook audit (CLI-02)
| Disk exec bit (`mode & 0o111 != 0`) | Index (`git ls-files --stage -- scripts/hooks/<h>`) | Verdict |
|---|---|---|
| yes | `100755` | Pass |
| yes | untracked (empty output, exit 0) | Pass |
| yes | `100644` | Warning: index side, `git update-index --chmod=+x scripts/hooks/<h>` |
| no | `100755` | Warning: disk side, `chmod +x scripts/hooks/<h>` |
| no | `100644` | Warning naming both remedies |
| no | untracked | Warning: disk side |
| any | other mode (`120000` symlink, `160000`) | Warning: unrecognised mode |
| — | git call fails (spawn error or exit ≠ 0) | Fail (exit 2), D-12 |

`git ls-files --stage -- <missing path>` exits 0 with empty output [VERIFIED: probe], so "untracked" is "exit 0 and empty", never "call failed". On non-Unix keep the disk side as not-checked (no exec bit), index side still checked.

### Pattern 5: TypeSafe authorisation gate (SEC-05)
**Response contract** [CITED: docs.typesafe.ai/api/system-one.md, `ChoiceAnswer` schema]: required `type`, `choice`, `confidence`, `probabilities`; "`probabilities`: Probability of each choice in criteria, keyed by choice name, from 0 to 1 … values sum to approximately 1"; "`choice`: The name of the choice with the highest probability among the question's criteria." So the margin is computable from every valid response; D-17's "no per-choice scores" case is a malformed response and fails closed. The existing struct already has the fields [VERIFIED: src/semantic/mod.rs:44-53 `Choice { choice: String, probabilities: HashMap<String, f64>, confidence: f64 }`]; today only `choice` is read (mod.rs:172).
```rust
// src/semantic/mod.rs — pure; unit-test every branch without a transport.
pub const MIN_CONFIDENCE: f64 = 0.85;
pub const MIN_MARGIN: f64 = 0.20;

pub fn authorize_benign(choice: &str, confidence: f64, probabilities: &HashMap<String, f64>) -> Result<(), String> {
    if choice != "benign_rephrase" { return Err(format!("verdict {choice} does not authorise agent rules")); }
    if !(confidence.is_finite() && confidence >= MIN_CONFIDENCE) { return Err(format!("confidence {confidence:.2} below {MIN_CONFIDENCE}")); }
    let top = *probabilities.get("benign_rephrase").ok_or("no probability for benign_rephrase")?;
    let runner_up = probabilities.iter().filter(|(k, _)| k.as_str() != "benign_rephrase")
        .map(|(_, p)| *p).fold(None, |m: Option<f64>, p| Some(m.map_or(p, |m| m.max(p))))
        .ok_or("no runner-up probability; margin unknown")?;
    let margin = top - runner_up;
    if !(margin.is_finite() && margin >= MIN_MARGIN) { return Err(format!("top-two margin {margin:.2} below {MIN_MARGIN}")); }
    Ok(())
}
```
Also fail closed when `probabilities` lacks any of the three criteria keys or holds a value outside `[0, 1]` (planner's call; it costs two lines and removes the "missing runner-up" ambiguity).

**Fake endpoint for D-21 (recommended):** keep curl and extend the existing `typesafe_stub_cli` (tests/e2e_lifecycle.rs:4563-4594), which already puts a stub `curl` first on `PATH` and sets `TYPESAFE_API_KEY=stub-key`. Make the stub append one line per invocation to a counter file and `cat` a canned response file (or `exit 28` for the timeout row). Then "zero requests" is "counter file absent", and the positive control (benign 0.90/0.30 → published, counter = 1) proves the stub is wired. No production URL override is needed, so there is no new env var that could redirect the bearer token elsewhere.

### Anti-Patterns to Avoid
- **`.ok().unwrap_or_default()` on a git call** (audit/mod.rs:140-142, 164-166, 231-233, 261-263, 299-301): turns a failed call into "unset"/"untracked". Map spawn errors and unexpected exit codes to `Fail`; map documented "not found" exits (git config exit 1) to the absent case.
- **String-matching config values** (`l.trim() == "../.gitconfig"`, audit/mod.rs:236): replaced by path resolution (D-14).
- **Echoing the response body in errors** (semantic/mod.rs:170 `"…; body: {resp_str}"`): a 4xx validation body can echo request content; print the status and length only.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Base64 decode | custom decoder | `base64ct::Base64::decode_vec` | probed: rejects unpadded (as OpenSSH does) and non-canonical trailing bits |
| `~` / relative include resolution | own tilde expansion | `git config --type=path --show-origin` | git applies its own expansion rules |
| Child-process bounding | raw `Command::spawn` + `wait_with_output` | `process::run_bounded_with_input` | group kill, env scrub, deadline |
| Secret scan before transmission | new regexes | `Sanitizer::check_secrets` | same scanner as push (Phase 2 decision) |

## Common Pitfalls

### Pitfall 1: rejecting keys OpenSSH accepts
**What goes wrong:** a naive `split_whitespace` parser flags quoted principals, quoted options with spaces, TAB separators or trailing comments as malformed → false Critical, exit 2 on a working setup.
**How to avoid:** tokenizer with quote handling; one unit test per ACCEPT row in the probe table.
### Pitfall 2: accepting keys OpenSSH rejects
**What goes wrong:** lenient Base64 (unpadded), ignoring trailing bytes, or not comparing the inner type string lets a corrupted line Pass.
**How to avoid:** `base64ct::Base64` (padded engine), `TrailingBytes` check, `TypeMismatch` check; one test per REJECT row.
### Pitfall 3: key bytes in messages
**What goes wrong:** echoing the offending line in the Critical message. **How to avoid:** message = file path + 1-based line number + error kind only (D-09); a test asserts the base64 body is absent from stdout and the JSON.
### Pitfall 4: relative origins resolved against the wrong directory
Origins like `file:.git/config` are relative to the toplevel even when git runs from a subdirectory [VERIFIED: probe]. Always resolve against `toplevel`, never the process cwd or `repo_path`.
### Pitfall 5: worktree include points at the main checkout
See F2. Without the main-worktree rule, every UDE-initialised worktree gets a Warning (exit 1).
### Pitfall 6: treating `git config` exit 1 as a failure
Exit 1 means the key is unset [VERIFIED: probe `missing_key_exit=1`]. Only spawn errors and other non-zero codes are Fail.
### Pitfall 7: hooks path relative to `repo_path`
After D-13, `repo_path` may be a subdirectory; `scripts/hooks` and `.gitconfig` are toplevel-relative.
### Pitfall 8: TypeSafe call on a non-candidate
See F1. Gate on status, not on `local_txt != up_txt`; the upstream file is `templates/projects/agents/agents.md.jinja`, which currently has no Jinja syntax [VERIFIED: rg `\{\{|\{%` found nothing], so rendered and raw text match today — that will not hold if logic is added.
### Pitfall 9: exits outside the contract
`serde_json::to_string_pretty(&json_data).unwrap()` (main.rs:61) panics with exit 101. clap usage errors exit 2 and `--help` exits 0 [VERIFIED: ran `ude --bogus-flag` → `exit=2`, `ude --help` → `help_exit=0`], which fits D-02. Writing to a closed stdout pipe (`ude doctor | head -1`) panics in `println!` [ASSUMED — standard Rust behaviour; check if the planner wants a row for it].
### Pitfall 10: existing tests that encode the old contract
`test_doctor_critical_security_exit_code_2_and_negative_control` (F5); `test_doctor_reports_tracked_per_machine_state_with_remedy` comments "a warning, which leaves the exit code to the other checks" (e2e:4274-4276) — still true, but doctor will now exit 1 there; any status test asserting exit 0 on drift (Phase 1 behaviour) must flip to 1 (D-05).
### Pitfall 11: e2e env leakage
`ude_command` already `env_remove("TYPESAFE_API_KEY")` and sets `GIT_CEILING_DIRECTORIES` [VERIFIED: tests/e2e_lifecycle.rs:32-39]. New doctor tests need `HOME`, `XDG_CONFIG_HOME`, `GIT_CONFIG_GLOBAL` pointed at the temp dir, as the existing doctor tests do (e2e:279-281); a doctor "exit 0" row also needs every host check to pass (git present, valid signer, `gpg.format=ssh`, `commit.gpgsign=true`, `$XDG_CONFIG/agents/AGENTS.md` present).

## Code Examples
Covered inline in Patterns 1, 2, 3 and 5 (sources: probes and files cited there).

## State of the Art

| Old Approach (today) | Current Approach (this phase) | Impact |
|--------------|------------------|--------|
| `contains("ssh-ed25519")` (audit/mod.rs:103-110) | tokenized + wire-format parse | corrupted keys become Critical |
| optional tool missing = Warning, exit 0 on warnings | optional tool = Info; Warning = exit 1 | doctor exit 1 becomes meaningful |
| `repo_path.join(".git").exists()` (audit/mod.rs:199) | `rev-parse --show-toplevel` | works from subdirectories |
| any `benign_rephrase` authorises | confidence + margin gate | low-certainty verdicts fail closed |

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Field lists for `ssh-rsa`, `ecdsa-sha2-*`, `sk-*@openssh.com` (RFC 4253/5656, PROTOCOL.u2f) | Pattern 1 | valid RSA/ECDSA/sk signers flagged Critical; mitigate with a test fixture generated from `ssh-keygen` output bytes once, or by reading the RFCs during planning |
| A2 | base64ct has no build script and no transitive deps | Package audit | cargo-deny / supply-chain review catches it |
| A3 | `println!` on a closed pipe panics (exit 101) | Pitfall 9 | an extra contract row may be unnecessary |
| A4 | curl exit 28 is its timeout code | Pattern 5 | timeout row tests a generic failure instead; still fails closed |

## Open Questions (RESOLVED)

1. **Sync-status variant mapping (D-05).** Recommendation in Pattern 2; planner states it in the plan. No operator input needed unless they disagree with `Merged` (ready to pull) counting as drift. **(RESOLVED)** Settled in 03-02-PLAN.md, `## Decisions and assumptions recorded here`, "Status mapping": `Merged` exits 1; `Overridden`, `MissingUpstream`, `Unmanaged` and `Absent` exit 0.
2. **Worktree include rule (F2).** Recommendation above is Claude's call under the delegation; if the operator prefers "worktree must have its own include", that needs `extensions.worktreeConfig`, which is init work (deferred). **(RESOLVED)** Settled in 03-03-PLAN.md, `## Decisions and assumptions recorded here`, "Main-worktree rule": in a linked worktree an include resolving to the main checkout's `.gitconfig` passes.
3. **allowed_signers location.** Doctor reads `$XDG_CONFIG/git/allowed_signers` (audit/mod.rs:97), not `gpg.ssh.allowedSignersFile`. Out of scope for CLI-01; log as a todo if wanted. **(RESOLVED)** Logged as a todo, outside phase 3: `.planning/todos/pending/2026-11-20-doctor-checks-a-fixed-allowed-signers-path-not-gpg-ssh-allow.md`.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| rustc / cargo / clippy | build, tests | ✓ | 1.100.0 | — |
| git | doctor, tests | ✓ | 2.56.1 (`--path-format` needs git ≥ 2.31 [ASSUMED]; present here) | — |
| curl | TypeSafe transport | ✓ | (used in probes) | — |
| ssh-keygen | optional cross-check only; tests must not need it (D-10) | ✓ | OpenSSH_10.6p2 | fixtures from bytes |
| cargo-deny | supply-chain gate | via mise (`cargo-deny = "0.20.2"`) | — | — |

Note: CI runs only gitleaks and cargo-deny (.github/workflows); no workflow runs `cargo test` [VERIFIED: rg over .github/workflows], so the phase gate is local.

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in harness + `proptest` 1.6 |
| Config file | none |
| Quick run command | `cargo test --lib audit:: && cargo test --lib semantic::` |
| Full suite command | `cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings` |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| CLI-01 | each probe-table row ACCEPT/REJECT; no key bytes in message; proptest no panic | unit + proptest | `cargo test --lib audit::ssh` | ❌ Wave 0 (new ssh.rs) |
| CLI-01 | corrupted signer → exit 2; valid signer → not 2 | e2e | `cargo test --test e2e_lifecycle doctor` | ✅ (fixture at e2e:297 must change) |
| CLI-02 | 8-row hook matrix incl. ls-files failure → Fail | unit (pure verdict fn) + e2e | `cargo test --lib audit::` | ❌ |
| CLI-03 | subdir → no warning (control); other target → warning; worktree → pass | e2e | `cargo test --test e2e_lifecycle doctor_include` | ❌ |
| CLI-04 | table: per command × reachable exit value, code and stderr text | e2e table | `cargo test --test e2e_lifecycle exit_contract` | ❌ |
| SEC-05 | gate fn branches; D-21 rows with stub request counter | unit + e2e | `cargo test --lib semantic:: && cargo test --test e2e_lifecycle typesafe` | partial (`typesafe_stub_cli` exists) |

### Sampling Rate
- **Per task commit:** quick command for the touched module
- **Per wave merge:** full suite
- **Phase gate:** full suite green before `/gsd-verify-work`

### Wave 0 Gaps
- [ ] `src/audit/ssh.rs` with test module and proptest
- [ ] e2e helper: valid ed25519 allowed_signers line built from bytes (replaces e2e:297)
- [ ] `typesafe_stub_cli` extension: canned response file + invocation counter
- [ ] e2e helper: "all host checks pass" fake home (for doctor exit-0 rows)

## Security Domain

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | — |
| V3 Session Management | no | — |
| V4 Access Control | no | — |
| V5 Input Validation | yes | strict parser for allowed_signers; schema/range checks on the TypeSafe response |
| V6 Cryptography | no (format checks only, no signature math) | — |
| V7 Error Handling & Logging | yes | messages name file/line/rule, never key bytes, secret values or the API key |
| V8 Data Protection | yes | two-sided scan, local-only/overridden never sent, key on curl stdin (existing) |

### Known Threat Patterns

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Corrupted/substituted signer key passes doctor | Spoofing | wire-format parse, type match, no trailing bytes |
| Low-certainty or tampered verdict authorises policy-weakening rules | Tampering / Elevation | confidence + margin from two different fields; fail closed |
| Secret or private prose sent to TypeSafe | Information disclosure | scan both texts before any call; skip local-only/overridden; symlink refusal (existing) |
| API key in argv or logs | Information disclosure | existing `--config -` stdin config; new transport must keep it; tests already assert argv lacks `stub-key` (e2e:4643-4646) |
| Doctor exit code collapses (always 0 or always 2) | Repudiation of failures | D-06 table with ≥ 1 row per reachable code and stderr assertion |

**Review tier (per operator rules):** SEC-05 is a security boundary (outbound transmission gate), so Tier A applies to this phase's plan set and diff.

## Sources

### Primary (HIGH)
- Codebase files read this session: `src/audit/mod.rs`, `src/semantic/mod.rs`, `src/main.rs` (1-160, 721-1392, 1573-1680), `src/sync/mod.rs` (18-50, 740-775, 1720-1800, 4190-4216), `src/sanitizer/mod.rs` (1-20, 205-340), `src/process.rs` (20-175), `tests/e2e_lifecycle.rs` (20-57, 240-476, 4224-4300, 4555-4660), `Cargo.toml`, `deny.toml`, `mise.toml`
- `man ssh-keygen` ALLOWED SIGNERS (OpenSSH_10.6p2), `git help config` Includes (git 2.56.1)
- Probes this session: `ssh-keygen -Y verify` acceptance table; git include/worktree/exit-code probes; `base64ct 1.8.3` compile probe

### Secondary (MEDIUM)
- docs.typesafe.ai: `primitives/choice.md`, `confidence.md`, `api/system-one.md` (ChoiceAnswer, SystemOneResponse schemas)

### Tertiary (LOW)
- RFC 4253 / 5656 / PROTOCOL.u2f field layouts (training knowledge, A1)

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — one crate, compile-probed, legitimacy OK
- Architecture: HIGH — all integration points read and line-cited
- Pitfalls: HIGH for probed items; MEDIUM for A1-A4

**Research date:** 2026-11-20
**Valid until:** 2026-12-20
