# 18: Check flow without focus

**What to build:** `CheckFlow` stops borrowing the focus. Tidying before saving or quitting moves to `App`; the check when leaving a day and the highlighted periods move to `App` too (later to the tracking screen); `FlowContext` goes away; going to an inconsistent day carries the problem. See `design-notes-2.md` in the spec directory, section 1.2; adjust where the code says otherwise.

**Blocked by:** 17

**Status:** done

- [x] `CheckFlow` has no access to the focus
- [x] `FlowContext` no longer exists
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] No shallow split: no extra `impl App` files, and no function or context that needs nearly all of `App`'s fields
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change
