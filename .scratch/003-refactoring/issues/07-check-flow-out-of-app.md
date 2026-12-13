# 07: Pull the save/quit/check flow out of App

**What to build:** The flow that decides when to run consistency checks and how to show the result (notification, highlighted periods, the "Go to day" dialog with the remembered inconsistent day), together with save and quit, becomes its own part; `App` delegates to it. The checks themselves stay in the domain.

**Blocked by:** 02, 06

**Status:** done

- [x] The remembered inconsistent day and the highlighted periods live with the flow, not as loose `App` fields
- [x] `app_consistency` and `app_saving` tests pass unchanged
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
