# 25: Screen-owned dialogs

**What to build:** A screen owns the dialogs that belong to it: their state, keys and drawing, built with the shared `Dialog` widget. For the tracking screen that means the "delete this period?" dialog and go-to-date. `App` keeps only app-wide dialogs (save before quitting, inconsistent day when saving or quitting) and help, so it no longer knows about deleting periods or going to a date. While a screen has a dialog open, it tells `App`, which then doesn't apply global keys (as today: e.g. Ctrl+Q does nothing in the delete dialog). The screen's dialogs live in their own module under `tracking/`, since the screen file is near the line limit.

**Blocked by:** 24

**Status:** done

- [x] `App` has no reference to deleting periods or to go-to-date
- [x] The delete-period dialog and go-to-date live in the tracking screen, in their own module
- [x] Global keys stay blocked while a screen dialog is open; existing tests for this pass unchanged
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass; `mise run lint` passes
- [x] No shallow split: no extra `impl` files for `App` or `TrackingScreen`, and no context that needs nearly all of their fields

## Comments

- How the screen "tells" `App`: its open dialog takes every key first, so the screen never returns `ScreenOutcome::Global` while one is open. No extra flag was needed. Characterization tests added first: Ctrl+Q/S/Z in go-to-date, Ctrl+S/Z in the delete dialog.
