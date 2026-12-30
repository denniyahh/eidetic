# Eidetic PR #21 review

Reviewed draft head `e3d152cf821a5b437ca4ea5f8c924cd9178f366e` against `08cbaacfb805355ddcec8c483d4ece5e69556c6e`. GitHub reported the same head after verification.

[auto] Reviewed only the two-file diff to limit source disclosure. Gitleaks reported zero findings on the 6,518-byte patch with SHA-256 `8b94953598abb15e2f91c899fd03aa52c722530d42c74e06fabda1f98f9dd6a1`.

## Confirmed blocker

Both reviewers independently identified the unbounded server wait.

- **High. The curl round-trip test can hang indefinitely** (`src/semantic/mod.rs:658–670, 717–718`). The server rejects a POST with a different request target, then blocks in `accept()`. Curl can exit successfully after a 404, so the test joins the server thread indefinitely. Extracted the exact Rust fixtures and curl config helpers from both commits and ran them in a private loopback namespace. With a temporary curl config setting `request-target = "/alternate"`, the base passed and the PR head hit the four-second outer timeout. The PR head passed with the setting removed. [Reproduction results](repro.txt)

## Additional observations

- The project-only test now counts only `POST /systemone` (`tests/e2e_lifecycle.rs:11207, 11380–11383`). A POST to another path is excluded from the count. Whether that makes the full test pass incorrectly remains unverified because it also checks command output, exit status, and the ordinary file update.
- The semantic fixture can wait on an unterminated request line (`src/semantic/mod.rs:665`). The lifecycle fixtures already read lines without a size limit. A sustained slow-input case was not run.

## Findings resolved against the source

- A fixture-generated 404 alone cannot pass the HTTP status test. The test asserts exactly one accepted TypeSafe request with the expected payload before checking the CLI exit code (`tests/e2e_lifecycle.rs:11301–11315`).
- The HTTP status fixture puts accepted sockets in blocking mode before reading, as does the project-only fixture (`tests/e2e_lifecycle.rs:11258, 11371`). The reported concern about inherited nonblocking mode does not apply.
- Both filters still accept an unrelated POST with the expected path. The patch targets unrelated GET probes. Reset-on-accept handling predates this patch and was not reproduced on BSD or macOS.

## Reviewer results

- GPT-6.3 Astra completed its [review](review-codex.md).
- Claude Fable 5.2 completed its [independent review](review-claude.md) after the operator explicitly authorized the transfer of the verified 6,518-byte patch.
- Gemini 4 Neon returned no findings. The CLI could not open its local loopback socket in the sandbox.

PR #21 remains a draft. No review note was published.

## Follow-up at 20a6ca9

[auto] Bound the curl fixture's accept loop and each connection, disable ambient curl configuration and proxy use, and count non-GET contacts in the project-only fixture. This keeps the reported GET probes out of the assertion while an unexpected POST still fails a zero-contact row.

- The curl round-trip passed with the same temporary curl config that hung the reviewed head. The timeout regression passed in 100 ms with an unrelated POST. Removing only the server deadline caused the same test to hit its two-second outer timeout.
- The contact regression counted one unexpected POST alongside an ignored GET. Substituting the old counter returned zero and failed the assertion.
- Formatting, Clippy, cargo-machete, and offline cargo-deny passed. Cargo-deny reported existing duplicate and yanked dependency warnings. The lockfile was unchanged.
- The isolated full suite at `20a6ca9` passed 1,034 tests with one skipped. The signed commit passed the pre-push gates and was pushed to the existing draft branch.
- GitHub reported six passing checks on the new draft head. The property test job, hygiene job, and both supply-chain runs passed.

## Follow-up at 67ddf9b

[auto] Count POSTs to any path and exercise each connection separately so an unrelated probe cannot mask a missed POST. The old counter failed on an empty connection. The new counter passed the empty, GET, HEAD, and alternate-path POST controls.

The isolated full suite passed 1,034 tests with one skipped. Pre-push gates passed, and all six GitHub checks succeeded on draft head `67ddf9b`.
