# 22: Tracking screen

**What to build:** A `TrackingScreen` owns the tracking view: the focus and selected date, the `Viewport`, the `FieldEditor`, the tracking keys and the drawing of the day list and period panel. `App` keeps what all screens share (the `OpenTimesheet`, `CheckFlow`, the overlay, the notification and global keys) and passes keys to the screen through a small `screen.rs` interface, ready for future screens such as projects and statistics. No trait until a second screen exists. See `design-notes-2.md` in the spec directory, sections 1.3 to 1.6; adjust where the code says otherwise.

**Blocked by:** 15, 16, 17, 18, 19, 20, 21

**Status:** done

- [x] `App` holds no tracking-specific state
- [x] The screen's context needs only a few of `App`'s fields
- [x] Every source file is at or below 300 lines and `mise run lint` passes; if `src/app/mod.rs` or the tracking screen is still over 300: stop and ask the maintainer
  - Not met: `src/app/tracking.rs` is 361 lines (`src/app/mod.rs` 292). Stopped to ask the maintainer instead of splitting shallowly. The context carries the notification (fallback F-a), so it has 4 of `App`'s 8 fields.
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] No shallow split: no extra `impl App` files, and no function or context that needs nearly all of `App`'s fields
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change

The line limit was raised from 300 to 400 after this ticket (`tracking.rs` is 361 lines; no real cuts of 61 lines were found, see `design-notes-3.md`), so the criterion above is met under the new limit.
