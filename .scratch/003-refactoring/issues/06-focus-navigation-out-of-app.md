# 06: Pull focus navigation out of App

**What to build:** Moving between days, periods and fields (vertical movement, movement within a period, tab order) becomes its own type that owns the focus state; `App` delegates to it.

**Blocked by:** 05

**Status:** done

- [x] Focus navigation lives in its own type, owning the focus state
- [x] Navigation-related app tests pass unchanged
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
