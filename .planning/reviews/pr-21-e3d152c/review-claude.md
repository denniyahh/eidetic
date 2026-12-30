## Scope

The working directory contains only `pr21.patch`, with no checkout of `e3d152c`. Everything below is from reading the diff; nothing was run. Line numbers are new-file lines computed from the hunk headers, and anything that depends on code outside the hunks is marked **unverified**.

The patch does fix the stated case: a complete `GET /` probe queued before the real request is answered with a 404 and no longer consumes the fixture response or hits the old `unwrap`/`assert!`. The findings concern what it weakens or leaves open.

## Findings

### 1. Medium — the connection count now misses real Eidetic contact (false negative)
`tests/e2e_lifecycle.rs:11380-11383`, with the old `connections += 1` removed near 11371.

- `serve` used to count every accepted connection. It now counts only requests whose first line starts with `POST /systemone `.
- `test_typesafe_skips_project_only_agent_rules` appears to assert on that count (assertion not in the diff, **unverified**). A "must not contact TypeSafe" assertion is now satisfied by any contact that isn't byte-exact.
- Examples that now get a silent 404 and count as zero:
  - `POST /systemone/` or `POST /systemone?x=1`
  - an absolute-form URI
  - a connect-then-stall
  - a request line slower than the 5 s read timeout
- Suggested fix: keep counting unrelated connections separately and assert that count equals exactly the one injected probe. Matching on the fixture-key header would be stronger than the request line.

### 2. Medium — the status-gate test trades a hard assertion for a 404 that is itself a gated status (false pass)
`tests/e2e_lifecycle.rs:11267-11269` and `11207-11213`.

- Previously a wrong request line failed `assert!(line.starts_with("POST /systemone "))`. Now it gets `404 Not Found` and the loop continues.
- In a test about HTTP status gating, 404 is a non-2xx. If Eidetic sends a malformed or wrong-path request, every "non-200 is rejected" case can still pass, driven by the fixture's 404 rather than the intended status.
- This is only caught if the surrounding code asserts that the server handled exactly one real request per case. **Unverified.**
- The same silent path applies to any `read_line` error on the real request (timeout, invalid UTF-8), which used to panic through `.unwrap()`.

### 3. Low/Medium — unbounded accept loop in the unit test can turn a failure into a hang
`src/semantic/mod.rs:658-671`, with `--max-time 15` at 699-700.

- The old code accepted once, so the server thread always finished. The new loop calls blocking `listener.accept().unwrap()` with no deadline or attempt cap.
- If curl's connection is rejected or abandoned, the thread blocks in `accept()` forever. This happens if curl hits `--max-time` first, or if its first line is not read within 5 s.
- `--max-time` bounds curl but not the server. If the test joins the server thread (join not in the diff, **unverified**), the test hangs instead of failing.
- Probes are handled serially at up to 5 s each, so three idle connect-only probes ahead of curl exhaust the 15 s budget.
- Suggested fix: a non-blocking accept with an overall deadline, or a cap on rejected connections.

### 4. Low — only one probe shape is exercised
`src/semantic/mod.rs:651-655`, `tests/e2e_lifecycle.rs:11191-11198`, `11231`, `11425`.

- The injected probe is always a complete `GET /`, already closed, and queued before the real request.
- Not covered:
  - a connect-only idle probe, which costs a 5 s stall per probe in all three servers and delays the stop-signal check in `serve`
  - a probe arriving between or after real requests
  - a probe that holds the socket open
  - a first line with no newline: `read_line`/`read_until` are uncapped and the timeout is per read, so a trickling peer can hold the single-threaded fixture indefinitely

### 5. Low — an unrelated `POST` still counts (false positive)
`src/semantic/mod.rs:665`, `tests/e2e_lifecycle.rs:11207`.

A foreign `POST / ` (unit test) or `POST /systemone ` (e2e) is accepted as the real request, consuming the fixture response or incrementing the count. The title says "GET probes", so this is arguably out of scope. The status-gate test already tracks a `fixture_key`; `serve` in the diff does not check it before counting.

### 6. Low, cross-platform, unverified — non-blocking inheritance on macOS/BSD
`tests/e2e_lifecycle.rs:11264-11267`.

- Both listeners are non-blocking, and on macOS/BSD accepted sockets inherit that. `serve` visibly calls `stream.set_nonblocking(false)` (11371); the status-gate hunk doesn't show the equivalent.
- If it is missing (a pre-existing issue), `read_line` returns `WouldBlock` whenever curl's bytes haven't arrived. That used to be a loud panic; now the real request gets a silent 404, which feeds finding 2.
- Linux is unaffected.

### 7. Pre-existing — `accept().unwrap()` on a reset connection
`src/semantic/mod.rs:659`.

A probe that resets before `accept` can return `ECONNABORTED` on BSD/macOS and panic the server thread. The patch does not introduce this, but it is now inside a loop meant to tolerate probes. The e2e `serve` has the same shape (`Err(error) => panic!`, line 11369).

## Checked and found fine

- **No lost bytes in the unit test:** the first line is carried into `request`, and later reads go through the same `BufReader`; only the writes use `get_mut()`.
- **Writing the 404 to the already-closed probe:** the error is ignored and cannot raise SIGPIPE in a Rust test binary.
- **Binary or TLS probes in the e2e:** `read_line` returns `InvalidData`, which leads to a 404 rather than a panic.
- **`cfg(unix)` gating:** both new helpers are gated the same way as their only callers, so there are no dead-code warnings or Windows build breaks.
- **`--max-time 15`:** an integer value is accepted by every curl version, including Windows `curl.exe`.

## Still to verify against the checkout

- What `continue` at 11268 targets. If the status-gate server is not an accept loop, it may skip a case or fail to compile.
- Whether the accept loops have deadlines.
- Whether the server threads are joined, and whether handled-request counts are asserted.
- Whether Eidetic's own curl invocation has a timeout shorter than the 5 s per-probe stall.
