# 20: Selected date in FocusNavigation

**What to build:** The selected date moves into `FocusNavigation`, together with selecting a day and restoring a day after undo or redo. See `design-notes-2.md` in the spec directory, section 1.5; adjust where the code says otherwise.

**Blocked by:** 18

**Status:** done

- [x] The selected date is no longer an `App` field
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] No shallow split: no extra `impl App` files, and no function or context that needs nearly all of `App`'s fields
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change

## Comments

- `src/app/mod.rs`: 597 -> 584 lines; `src/app/navigation.rs`: 217 -> 260 lines.
- debtmap (all LOW): `FocusNavigation::handle_key` 22.9 (cyclomatic 14); `App` 20.4
  (49 methods); `mod.rs` 12.2 (584 lines); `FocusNavigation` 6.85 (20 methods);
  `navigation.rs` 3.9. Total debt score 50.
