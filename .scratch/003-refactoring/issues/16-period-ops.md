# 16: Period operations as free functions

**What to build:** Switching the extent, adding a period after the last one and deleting a period become free functions in a `period_ops` module. They take the periods and the focus and return the new focus. See `design-notes-2.md` in the spec directory, section 3; adjust where the code says otherwise.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] The period operations no longer live in `App`; each returns the new focus
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] No shallow split: no extra `impl App` files, and no function or context that needs nearly all of `App`'s fields
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change

## Comments

- Done. All three functions return the new focus (`Option<Focus>`, `Result<Option<Focus>, &str>`, `Focus`) instead of the field or index in design notes 2, section 3; `FocusNavigation::set_focus` replaces `focus_field`. `src/app/mod.rs`: 620 lines (was 640), `period_ops.rs`: 53. debtmap: 4 LOW items (`FocusNavigation::handle_key`, `App` struct, `src/app/mod.rs` file, `CheckFlow`), nothing MEDIUM or worse.
