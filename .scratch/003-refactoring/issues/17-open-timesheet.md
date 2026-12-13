# 17: OpenTimesheet: the timesheet with its edits

**What to build:** A new `OpenTimesheet` holds the timesheet, `Edits` (undo/redo, which stays session-wide because projects will live in the same file), the changed days and the unsaved flag. `CheckFlow` and `App` use it instead of separate fields. See `design-notes-2.md` in the spec directory, section 1.1; adjust where the code says otherwise.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Timesheet, `Edits`, changed days and the unsaved flag live in `OpenTimesheet`
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] No shallow split: no extra `impl App` files, and no function or context that needs nearly all of `App`'s fields
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change

## Comments

- After the change: `src/app/mod.rs` 635 lines (600 after merging tickets 15, 16 and 19), `src/app/open_timesheet.rs` 93 lines. debtmap (all LOW): `FocusNavigation::handle_key` (cyclomatic 14), `App` god object (48 methods, 11 fields), `src/app/mod.rs` file size, `CheckFlow` (cyclomatic 29).
- `FlowContext` stays (it now holds `doc: &mut OpenTimesheet`); ticket 18 removes it.
- Undo/redo still mark their day as changed, but no test can see it: an undone day was always edited earlier in the session, and changed days are never cleared.
