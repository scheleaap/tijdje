# 02: Tidy all days in the domain

**What to build:** The timesheet can tidy all its days on request: sort each day's periods and remove empty periods, reporting what moved on a given day. Before saving and quitting, the app asks the timesheet to do this instead of looping over the days itself.

**Blocked by:** 01

**Status:** done

- [x] `Timesheet` has an operation that tidies all days and reports the moves on a given day
- [x] The app's save/quit consistency check uses it; the app no longer iterates over days to tidy them
- [x] The focus stays on the same period after tidying, as before
- [x] A domain test covers the operation if no existing test does
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
