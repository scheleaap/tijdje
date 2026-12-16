# 12: Extract PeriodEditing from TrackingScreen

**What to build:** Refactor (no behavior change), boy-scout rule: ticket 10 pushed the Tracking screen's module over the file length limit, and the fix then spread `impl TrackingScreen` over another file instead of refactoring. Extract a deep `PeriodEditing` module that owns the field editor and everything about applying accepted edits to the selected day's periods; `TrackingScreen` keeps key routing, the dialog, the viewport and rendering.

**Blocked by:** None (can start immediately).

**Status:** ready-for-agent

- [ ] `PeriodEditing` owns the field editor and has a small interface (about: handle a key while editing, copy, paste, define a period, edit or toggle, clear, delete the focused period, down or add a period), taking focus navigation and the screen context explicitly
- [ ] It absorbs the field-change methods (today in `field_changes.rs`), finishing an edit, moving after accepting, and defining a period; what happens after accepting stays internal
- [ ] No `impl TrackingScreen` remains for editing outside the Tracking screen's own module; no file is split just to fit the length limit (see `docs/workflow.md`)
- [ ] Out of scope: a separate day-selection type, and the render methods
- [ ] `App`'s public API doesn't change; all existing tests pass unchanged; `mise run lint` passes
