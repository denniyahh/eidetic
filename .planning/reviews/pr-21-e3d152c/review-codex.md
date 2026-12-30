## Review verdict

**Request changes.** The patch correctly filters ordinary `GET /` probes, but introduces an unbounded wait and weakens the negative TypeSafe test.

### Findings

| Severity | Location | Finding |
|---|---|---|
| **High** | `src/semantic/mod.rs:658–670` | The curl fixture can wait indefinitely for a matching POST. |
| **Medium** | `tests/e2e_lifecycle.rs:11207–11213, 11380–11383` | Unexpected TypeSafe requests can escape the zero-request assertion. |
| **Medium** | `src/semantic/mod.rs:665`, `tests/e2e_lifecycle.rs:11207` | A slow or unterminated request line can monopolize either fixture. |

### 1. High — Unbounded curl fixture wait

The new loop calls blocking `listener.accept()` until it receives a matching request. Neither socket timeout applies to `accept()`.

**Reproduction:** Configure curl to use an HTTP proxy that intercepts localhost traffic, or otherwise prevent the expected POST from reaching the listener. The fixture rejects the injected GET and blocks on its next `accept()`.

Curl's new `--max-time 15` bounds the client only. If the test joins the server thread after curl exits, it hangs indefinitely.

**Recommendation:** Give the server an absolute deadline and use nonblocking acceptance with bounded waiting. Return a diagnostic failure when the expected request never arrives.

**Uncertainty:** The thread join and child-exit handling are outside the supplied diff. The unbounded server wait is definite. Whether it hangs the entire test depends on that omitted code.

### 2. Medium — False negative in the project-only rules test

The counter now increments exclusively for requests beginning with `POST /systemone `.

**Reproduction:** Introduce a regression that sends `POST /systemone/ HTTP/1.1` or `POST /wrong-endpoint HTTP/1.1` during the project-only operation. The fixture responds with 404 and leaves `connections` at zero.

If the CLI tolerates the failed request, the negative assertion passes despite an outbound POST.

**Recommendation:** Ignore unrelated GET probes explicitly. Count or fail unexpected POST requests in the negative test, while retaining strict endpoint validation in the positive test.

**Uncertainty:** Whether the complete test passes also depends on CLI error handling and assertions outside the patch.

### 3. Medium — Slow probes can stall both fixtures

Both fixtures read an unbounded request line synchronously. The five-second socket timeout applies to individual reads.

**Reproduction:** Connect first and send `GET /` followed by one additional byte every four seconds, without a newline. Each read can succeed before its timeout, preventing the fixture from accepting the legitimate POST. Memory consumption also grows with the request line.

**Recommendation:** Bound request-line length and enforce an absolute deadline across reads. Apply the deadline to rejected connections as well.

**Pre-existing distinction:** The lifecycle fixture already used unbounded `read_line`. The semantic fixture introduces `read_until` in this patch.

### Cross-platform assessment

- **No definite platform-specific compilation regression identified.** The lifecycle helpers retain `#[cfg(unix)]`.
- The semantic fixture uses portable standard-library networking APIs.
- Writing a 404 after the injected client disconnects can produce platform-dependent socket errors. The patch deliberately ignores those errors, so this alone is not a demonstrated failure.
- **Pre-existing exposure:** The semantic curl invocation shown lacks explicit proxy bypass and curl configuration isolation. The new acceptance loop increases the consequences of that exposure.

### Expected behavior

| Scenario | Assessment |
|---|---|
| Ordinary GET before legitimate POST | Correctly filtered |
| GET counted as a TypeSafe request | Prevented |
| GET consumes the curl success response | Prevented |
| Unexpected outbound POST during skip test | Potential false negative |
| Expected POST never arrives | Unbounded server wait |
| Slowly transmitted GET | Potential indefinite stall |

Review limited to the supplied patch at `e3d152cf821a5b437ca4ea5f8c924cd9178f366e`. Reproduction scenarios are based on static analysis. No commands were run or files modified.
