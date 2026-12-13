# 05: Pull go-to-date out of App

**What to build:** Go-to-date owns its own state and key handling in its own type; `App` delegates to it. Also the first `App` extraction, so it sets the pattern: state moves with the behavior that owns it.

**Blocked by:** 03

**Status:** done

- [x] Go-to-date state no longer lives as loose `App` fields
- [x] Go-to-date keys are handled by the go-to-date type
- [x] `app_go_to_date` tests pass unchanged
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
