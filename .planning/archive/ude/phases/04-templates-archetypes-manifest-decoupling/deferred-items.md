## Deferred Items

- `test_typesafe_http_status_gate` (tests/e2e_lifecycle.rs) failed once in a full `cargo test` run during 04-09
  status: open
  **What:** one failure under the full parallel run on 2026-12-12. It passed when run alone and in two later full runs (`cargo test`, `cargo nextest run`). It may be timing-sensitive under load. Not caused by 04-09, which does not touch the TypeSafe gate.
