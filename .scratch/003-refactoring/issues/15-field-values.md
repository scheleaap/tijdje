# 15: Field values as free functions

**What to build:** Reading the focused field's text, writing an accepted value into a period and deciding how to clear a field become free functions in a `field_values` module, mapping a focus to the matching part of a period. They read the stored day, not the shown one. See `design-notes-2.md` in the spec directory, section 4; adjust where the code says otherwise.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Reading, writing and clearing a field no longer live in `App`
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] No shallow split: no extra `impl App` files, and no function or context that needs nearly all of `App`'s fields
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change

## Comments

- After the change: `src/app/mod.rs` 614 lines (was 640), `src/app/field_values.rs` 76 lines. debtmap: 4 LOW items (`FocusNavigation::handle_key`, `App` god object, `src/app/mod.rs` file size, `CheckFlow`), no MEDIUM or worse.
