**Verdict: approve with one fix.** I found no definite regression in the diff as shown, but the status-gate test loses an assertion it does not need to lose (item 1). This is from reading the diff only; nothing was compiled or run, and several points depend on code outside the hunks.

## Regressions / weakened checks (introduced by this PR)

1. **Status gate no longer fails on a wrong-path or wrong-method request** — `tests/e2e_lifecycle.rs:11267-11269`, helper at `11207-11213`.
   - The old code panicked on a `read_line` error and asserted `POST /systemone `. Now anything else, including `POST /wrong`, a read error or a timeout, gets a 404 and `continue`.
   - This is a likely false pass: for rows that expect a non-2xx rejection, the fixture's own 404 looks the same as the intended status.
   - Fix: skip only non-`POST` lines, and keep the hard assert for `POST` with another path. That matches what `serve` already does by counting POSTs to any path.

2. **"Skipped call" rows only detect POSTs** — `tests/e2e_lifecycle.rs:11380-11383`.
   - The old count was every accepted connection. A CLI that contacts the endpoint with GET, PUT or HEAD now counts as 0 and the row passes.
   - Some of this is inherent to ignoring stray GETs, but it could be narrowed to "anything that is not GET/HEAD/empty" counts.
   - Partial lines such as `POST /sys` followed by a timeout are still counted, because `read_line` keeps the partial bytes. That part is fine.

3. **Tighter timing in the curl fixture** — `src/semantic/mod.rs:664`, `:653`.
   - Each connection now gets 1s in total (it was 5s per read), and there is a 5s accept deadline that starts before curl is spawned (it was unbounded).
   - Connections are handled one at a time, so five silent stray connections use up the whole budget.
   - The failure mode is a spurious failure with a clear `TimedOut`, not a false pass.

4. **A POST without `Content-Length` is no longer accepted** — `src/semantic/mod.rs:695-703`.
   - The old code used `unwrap_or(0)`; the new code waits 1s, drops the connection and eventually times out. This is stricter and correct for this test.
   - Related: non-UTF-8 bytes or a request over 16 KiB (`:667`, `:692`) now also end in a timeout rather than a parse error. That is a diagnostic loss only.

## Cannot verify from the diff

- **`continue` at `e2e_lifecycle.rs:11268`:** if the enclosing loop has a fixed number of iterations, the queued GET uses up a slot and a real call is skipped. It is safe only if the loop runs until stopped or until a deadline.
- **Preflight race at `e2e_lifecycle.rs:11429-11430`:** `done.send(())` fires immediately after `serve`. If `serve` checks the stop signal before `accept` and not only on `WouldBlock`, the `POST /alternate → 1` case is flaky or fails.
- **Let-chain at `mod.rs:692-693`:** `if let … && let …` needs the 2024 edition (Rust 1.88 or later).
- **Scope and imports:** the helpers are `#[cfg(unix)]`, but the cfg on `test_typesafe_skips_project_only_agent_rules` is not shown. `peer.write_all` at `:11427` also needs `Write` in scope there.

## Pre-existing risks (not from this PR)

- The `Content-Length: ` header match is case-sensitive in both fixtures.
- The e2e fixtures handle connections one at a time with a 5s read timeout, so a silent stray connection stalls them for 5s.
- The curl test depends on a system `curl`.

## Checked and fine

- **Timeout test** (`mod.rs:710-722`): correctly proves that `POST /alternate` cannot satisfy the fixture. It does not cover `POST /` without `Content-Length`.
- **Stray GET before curl:** handled; it gets a 404 and the loop continues.
- **Curl flags:** `--fail` and `--max-time 15` bound hangs and turn a 404 into a failure.
- **Assertion order:** joining the server before asserting on curl's status gives better diagnostics.
- **Arithmetic:** `request.len() - split - 4` cannot underflow.
