# 01: Split the timesheet domain module

**What to build:** The timesheet domain module is split by responsibility: the consistency rules, the period type and absence tables, and project suggestion each move to their own domain module. `Day`, `Period` and `Timesheet` stay in the timesheet module.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Consistency rules live in their own domain module
- [x] Period type and absence tables live in their own domain module
- [x] Project suggestion lives in its own domain module
- [x] Every resulting domain file is at or below 300 lines
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
