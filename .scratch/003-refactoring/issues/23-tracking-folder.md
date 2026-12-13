# 23: Tracking-only modules under one folder

**What to build:** The modules used only by the tracking screen (navigation, field editor, active input, viewport, field values, period operations, and the day list and period panel rendering) move under a `tracking` folder in the app. Pure move. See `design-notes-2.md` in the spec directory, section 7; adjust where the code says otherwise.

**Blocked by:** 22

**Status:** done

- [x] Tracking-only modules live under one folder
  `active_input` stays in `src/app/`: the Go to date dialog shares it. The moved modules needed wider visibility in a few places (`render::style`, `invalid_time_message`, `render_days`, `render_periods`).
- [x] Every source file is at or below 400 lines; `mise run lint` passes; debtmap reports no CRITICAL, HIGH or MEDIUM items
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] No shallow split: no extra `impl App` files, and no function or context that needs nearly all of `App`'s fields
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change

## Comments

After the move: `src/app/mod.rs` is 287 lines. debtmap reports 7 items, all LOW: `FocusNavigation::handle_key` (22.9), `TrackingScreen` (17.2), `App` (12.0), `FocusNavigation` (6.85), `tracking/mod.rs` (6.1), `tracking/navigation.rs` (3.9), `app/mod.rs` (3.2).
