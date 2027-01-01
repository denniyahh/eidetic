# External review of PR #43

Round one reviewed 510fed07ae43c75acfeefdeac71111a632bc8d77. Round two reviewed d604caaf90bac39fa9cb64008298a12dfbb50ef8. Lanes claude (Fable 5.2), codex (GPT-6.3 Astra) and agy (Gemini 4 Neon) completed both rounds. No lane reported a blocking defect.

## Fixed after round one

- Empty test groups left the job green. A guard step now checks named groups.
- In-source property tests ran with 128 cases, below the proptest default. They now run with 256.
- cargo-nextest in `mise.toml` was installed by unrelated tasks. It is now pinned in the workflow.
- Comments about `src/init.rs`, ignored tests and the time budget were wrong.

## Accepted from round two

- The guard searches every test binary, so a module of the same name in an integration test could satisfy it. The fix limits it to the main binary. It lands after the reviewed commit and is not reviewed again.

## Left as is

- Timeout of 20 minutes. Operator denniyahh approved it on 2027-01-01, replacing the request in #35 to keep the limit.
- Scheduled runs use 1,024 cases and may exceed 20 minutes. They have never run, because `main` has no workflows. Noted on #35.
- `rust-analyzer` and `rust-src` stay in the pinned toolchain so editors work. CI downloads them without using them.
- No `mise.lock`. Adding one later needs special handling for the nextest job.
- The ignored gitleaks parity test does not run in CI.
- claude suspected that `mise exec` would install the scanners. agy tested mise 2026.10.3 and found that it does not.
