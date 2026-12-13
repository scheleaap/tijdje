# 12: Pull scrolling into a Viewport

**What to build:** A `Viewport` owns the scroll state of the day list and the period panel, together with the scroll logic that now sits in rendering and in `App` (is a day visible, first visible day, first visible period row, reset on selecting a day). See `design-notes.md` in the spec directory, section 2.2 A4, for the proposed interface; adjust it where the code says otherwise.

**Blocked by:** 11

**Status:** done

- [x] The three scroll fields are no longer `App` fields
- [x] Rendering asks the `Viewport` instead of computing scroll positions itself
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change
