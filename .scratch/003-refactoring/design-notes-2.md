# Design notes 2: getting `src/app/mod.rs` to 300 lines (003-refactoring)

Branch `feature/003-refactoring` @ 42a5a58. Read-only analysis. Vocabulary: codebase-design
(deep module, interface, seam, locality, deletion test) and GLOSSARY.md.
A rough draft of the Tracking screen, used to measure its size, is in
`scratchpad/draft/tracking.rs` (377 lines; it does not compile as is: `ScreenContext`
is passed by value where `&mut` is needed).

## 0. Facts

- `src/app/mod.rs` is 640 lines. `App` has 12 fields: timesheet, flow, clipboard, clock,
  today, selected, navigation, editor, notification, edits, overlay, viewport.
- Counted by line ranges: **355 lines** of mod.rs belong to the Tracking screen (selected day,
  focus, active input, field copy/paste, period ops, tracking keys, leaving a day, undo
  restore), **285 lines** are shared or App-level (mods/uses, `Outcome`, `Overlay`, struct,
  open/new, public accessors, dispatch, dialog actions, undo/redo, check-flow glue, go-to-date).
- The tests only use `App`'s public interface: `open`, `handle_key`, `render`, `focus`,
  `selected_day`, `is_editing`, `timesheet`, `shows_help`, `has_unsaved_changes`,
  `set_clipboard`, `refresh_today`. All of it can stay on `App` (delegating where needed), so
  tests stay unchanged.
- Render: `render/day_list.rs`, `render/period_panel/mod.rs` and `rows.rs` are `impl App`
  blocks that read `selected`, `today`, `timesheet`, `viewport`, `editor`, `focus()`,
  `shown_day()`, `project_suggestion()` and `flow.inconsistent_periods()`. That is everything
  the screen owns plus the timesheet, today and the highlight.
- `CheckFlow` reaches into screen state today: `FlowContext { timesheet, navigation, selected,
  today }`. `check_leaving` and `check_all_days` call `navigation.follow_moved_periods`.
- `F2` is already reserved ("Track" in the function-key bar; `TrackingKey::of` returns `None`
  for it because there is nothing to switch to).

## 1. F31: Tracking screen split. **Recommended, with two prerequisites.**

### 1.1 Where `Edits` belongs: App level, inside a new `OpenTimesheet`

- Undo history is session-wide across days ("The accepted changes of the whole session").
  With a projects screen, Ctrl+Z must undo the last change wherever it was made. Per-screen
  undo stacks would be wrong. So `Edits` is shared, not screen state.
- But if `App` keeps `timesheet`, `edits` and `flow` loose, every edit from the screen needs
  all three (`Edits::edit` + `flow.mark_changed`), and the screen's context becomes
  `{ timesheet, edits, flow, clipboard, today }`: 5 of App's 9 remaining fields, which is
  every piece of shared data. That is the "context struct with nearly all of App" the
  maintainer rejects.
- Fix: one App-level type that owns the timesheet, its undo/redo and the change bookkeeping
  that `CheckFlow` holds today (`changed_days`, `has_unsaved_changes`). Working name
  `OpenTimesheet` (needs the maintainer's choice; no glossary term exists).

```rust
pub(super) struct OpenTimesheet {
    timesheet: Timesheet,
    edits: Edits,                 // edits.rs stays as the internal undo/redo stacks
    changed_days: HashSet<Date>,  // moved from CheckFlow
    has_unsaved_changes: bool,    // moved from CheckFlow
}
impl OpenTimesheet {
    pub(super) fn new(timesheet: Timesheet) -> Self;
    pub(super) fn timesheet(&self) -> &Timesheet;
    /// Accepted change: recorded for undo, unsaved, its day marked changed.
    pub(super) fn edit_day<R>(&mut self, date: Date, edit: impl FnOnce(&mut Day) -> R) -> R;
    pub(super) fn undo(&mut self) -> Option<Date>;   // marks the day changed
    pub(super) fn redo(&mut self) -> Option<Date>;
    pub(super) fn was_changed(&self, date: Date) -> bool;  // in this session
    pub(super) fn has_unsaved_changes(&self) -> bool;
    pub(super) fn mark_saved(&mut self);
    /// Not an undo step, not an unsaved change.
    pub(super) fn tidy_day(&mut self, date: Date) -> Vec<Option<usize>>;
    pub(super) fn tidy_all_days(&mut self, selected: Date) -> Vec<Option<usize>>;
}
```

Deletion test: without it, "every accepted change is recorded, unsaved and marks its day"
is spread over `App::edit_selected_day`, `App::restored` and `CheckFlow`. Depth is
moderate (10 methods, ~110 lines), but the invariant gets one home.

### 1.2 `CheckFlow` stops borrowing focus

- The tidy-all-days step is the first thing `request_save` and `request_quit` do. `App` can
  do it before calling the step: `let moved = doc.tidy_all_days(tracking.selected_day());
  tracking.follow_moved_periods(&moved);`. Then `CheckFlow` only needs `(&mut OpenTimesheet,
  today)`, and `FlowContext` goes away.
- The check when leaving a day and the highlighted periods are the Tracking screen's
  ("periods of the selected day that failed the check; cleared at the next key press").
  They move to the screen. `FlowOutcome::GoTo(Date, String)` becomes
  `GoTo(Date, ConsistencyProblem)`. `App` asks the screen to select the day and highlight it.
- Alternative: keep `check_leaving` and the highlight in `CheckFlow` and give it
  `&mut FocusNavigation` (with the date, see 1.5). That is closer to the spec's "CheckFlow
  decides when to check and how to show it", but render then needs `flow`, and the screen
  must hand its navigation to App. I prefer the move; it is a judgment call.

### 1.3 Interface of `TrackingScreen` towards `App`

```rust
// src/app/screen.rs: what every screen shares with App (~35 lines)
pub(super) struct ScreenContext<'a> {
    pub doc: &'a mut OpenTimesheet,
    pub clipboard: &'a mut FieldClipboard,
    pub today: Date,
}
pub(super) enum ScreenOutcome {
    Continue,
    Notify(String),
    Ask(Dialog),          // e.g. "Delete period?"
    GoToDate,             // open the overlay
    Global(GlobalKey),    // Quit, Save, Undo, Redo, Help (later: switch screen)
}

// src/app/tracking.rs
pub(super) struct TrackingScreen {
    selected: Date,               // or inside FocusNavigation, see 1.5
    navigation: FocusNavigation,
    editor: FieldEditor,
    viewport: Viewport,
    highlighted: Vec<usize>,      // from CheckFlow
}
impl TrackingScreen {
    pub(super) fn new(today: Date, timesheet: &Timesheet) -> Self;
    // read, for App's public accessors and the check flow
    pub(super) fn selected_day(&self) -> Date;
    pub(super) fn focus(&self) -> Focus;
    pub(super) fn is_editing(&self) -> bool;
    // keys
    pub(super) fn handle_key(&mut self, key: KeyEvent, cx: &mut ScreenContext) -> ScreenOutcome;
    pub(super) fn clear_highlight(&mut self);                         // before every key
    pub(super) fn fit_focus_to_period(&mut self, timesheet: &Timesheet); // after every key
    // requests back from App
    pub(super) fn delete_focused_period(&mut self, doc: &mut OpenTimesheet); // dialog confirmed
    pub(super) fn go_to_day(&mut self, date: Date, cx: &mut ScreenContext) -> ScreenOutcome;
    pub(super) fn show_restored(&mut self, date: Date, timesheet: &Timesheet); // undo/redo
    pub(super) fn show_problem(&mut self, date: Date, p: ConsistencyProblem) -> String;
    pub(super) fn follow_moved_periods(&mut self, moved: &[Option<usize>]);
    // drawing (render/day_list.rs, render/period_panel/*: `impl App` -> `impl TrackingScreen`)
    pub(super) fn render(&mut self, frame: &mut Frame, area: Rect, timesheet: &Timesheet, today: Date);
}
```

No signature here needs more than 3 of App's 8 fields (doc, clipboard, today). `App` keeps:
doc, flow, clipboard, clock, today, notification, overlay, tracking.

Key order inside `handle_key` stays exactly as today: `ScreenKey` (Alt period definitions,
Ctrl+C/V) first, then the active input while editing, then `GlobalKey`, then `TrackingKey`,
then field navigation. The screen returns `Global(..)` instead of acting; `App` carries it out.
Alternative: a two-phase interface (`handle_priority_key` -> `Option`, App checks global keys,
then `handle_key`). That puts the global-key rule in App once, but doubles the interface. A
single method is enough until a second screen shows otherwise.

### 1.4 How a second screen plugs in

- `ProjectsScreen` with the same shape: `handle_key(key, &mut ScreenContext) -> ScreenOutcome`,
  `render(frame, area, &Timesheet, today)`, plus its own requests.
- `App` gets `active: ScreenId` and one field per screen (state persists while switching).
  `GlobalKey` gains `Screen(ScreenId)` for F2/F3; `App` switches `active`. Dispatch becomes
  `match self.active`. The function-key bar takes its labels from the screens.
- No `Screen` trait yet: one adapter is a hypothetical seam. Add the trait with the second
  screen, when two adapters exist.
- Open questions for then: does Undo on the projects screen switch to the Tracking screen?
  Which screen gets a dialog action back (today `DialogAction::DeletePeriod` goes to the
  Tracking screen by type)?
- Risk: each screen adds ~10-20 lines of dispatch to `App`. Keep the per-screen glue on the
  screens, or `App` drifts back over 300.

### 1.5 Size: the screen itself lands over 300 without three more cuts

Measured with the draft: with `field_values` and `period_ops` (sections 3, 4) already pulled
out, `tracking.rs` is **377 lines**. Needed cuts, each a deepening, not a shallow split:

| Cut | Lines out of tracking.rs | Where it goes |
|---|---|---|
| `ScreenContext`, `ScreenOutcome` in `screen.rs` (they are the seam every screen uses) | ~22 | screen.rs ~35 |
| Selected date into `FocusNavigation` (`select`, `restored`, methods take `&Timesheet` and look up the shown day themselves; spec story 9 already says navigation covers moving between days) | ~15-25 | navigation.rs 218 -> ~255 |
| Copy/paste into `FieldEditor` (`copy(&self, clipboard, focus, current)`, `paste(&mut self, clipboard, focus) -> Result<EditorOutcome, String>`) | ~10-15 | field_editor.rs 245 -> ~265 |
| rustfmt wrapping | +~8 | |

Result: **tracking.rs ~300-330**. Not guaranteed under 300. Fallbacks, if still over:
- F-a: pass the notification as a sink in `ScreenContext` instead of `ScreenOutcome::Notify`
  (-~15 lines). But that makes the context 4 of App's 8 fields.
- F-b: leave `check_leaving` and the highlight in `CheckFlow` (1.2 alternative, -~30 lines),
  with the screen returning `ScreenOutcome::Leave(date)`.
- F-c: stop and ask again.

### 1.6 Risks

- R8 **Ctrl+Alt+S** on a period toggles Sick today, because `ScreenKey` comes before
  `TrackingKey::Save`. If `App` checks global keys before the screen, it saves instead. No
  test covers it (grep: only Ctrl+Alt+Enter is tested). Keep the order, and add a test,
  since this piece has no coverage (the spec allows that).
- R9 Order of side effects per key: refresh today, clear the notification and the highlight
  before any handler; fit focus after every key, including overlay keys (Delete period dialog,
  Go to date, undo). `App::handle_key` must keep calling `tracking.fit_focus_to_period`.
- R10 Ctrl+Q/S/Z/Y are ignored while editing. `GlobalKey` must only be checked on the
  not-editing path.
- R11 Notifications become returned values. A path that today notifies and then does more must
  not lose either. In the draft every notifying path ends right after it, but check each.
- R12 Borrows: `App` must build `ScreenContext` from fields disjoint from `self.tracking`
  (a helper returning `(&mut TrackingScreen, ScreenContext)`, like `flow_with_context` today).
- R13 `OpenTimesheet` moves `changed_days`/`has_unsaved_changes` out of `CheckFlow`; `save`
  must call `mark_saved` and must not clear the changed days (it doesn't today).
- R14 Tidy before save/quit moves from `CheckFlow` to `App`; it must stay the first step of
  `request_save` and `request_quit` only, not of dialog actions like "Save anyway".
- R15 debtmap: `TrackingScreen` with the render methods has ~35 methods. Likely still LOW
  (App had more), but check after the ticket.

## 2. O20 `commands`: **Not recommended as a new module.**

- `keys.rs` already is the pure mapping from key (and mode) to an intent: `ScreenKey::of(key,
  on_period)`, `TrackingKey::of(key)`, `PeriodDefinition::of_alt_key`, `Modifiers::of`. The
  mode is chosen by `Overlay` + `is_editing`. The other modes own their tables next to their
  handler: `EditingAction::of` in field_editor.rs, `Dialog::handle_key`, `HelpWindow::handle_key`,
  `GoToDate`, `FocusNavigation::handle_key`.
- One `Command` enum for all modes gives each variant exactly one consumer: the dispatcher
  would match on mode, then on command, then call the same handler. Shallow, and it moves key
  tables away from the handlers that need them (worse locality).
- Lines out of mod.rs: ~0 (the `match tracking_key` stays wherever the tracking keys are carried
  out).
- What is useful: split `GlobalKey { Quit, Save, Undo, Redo, Help }` out of `TrackingKey`. That
  is the part a second screen shares, and F2/F3 go there later. keys.rs 162 -> ~180.

## 3. `period_ops`: **Recommended, small.** Free functions, narrow parameters.

```rust
// src/app/period_ops.rs (~60 lines)
/// Switches the period to `extent`; returns the field focus moves to, if any
/// (part of day -> PartOfDay; from–to -> From if it had a part of day).
pub(super) fn switch_extent(periods: &mut Periods, period: usize, extent: Extent) -> Option<Field>;
/// Ctrl+Enter in the last period: adds a period and returns it; `Ok(None)` on the shown
/// empty period of a day without periods; `Err` if the last period is still open.
pub(super) fn add_after_the_last(day: &mut Day) -> Result<Option<usize>, &'static str>;
/// Removes the focused period; returns the focus that takes its place.
pub(super) fn delete(periods: &mut Periods, focus: FieldFocus) -> Focus;
```

- Toggle needs no function (`Periods::toggle_period_type` is already the operation).
- Runs inside `edit_day`/`edit_periods`, so `Edits` records them as before. `add_after_the_last`
  takes `&mut Day` because it needs `shows_empty_period`; an unchanged day records nothing,
  same as today.
- `FocusNavigation` needs `set_focus(Focus)` (or the caller matches the returned focus).
- Lines out of mod.rs: ~25. Deletion test: modest; it puts the "where focus goes after a
  period op" rules in one place and makes them testable without `App`.

## 4. `field_values`: **Recommended.** Free functions, narrow parameters.

```rust
// src/app/field_values.rs (~70 lines)
/// The input field's value at `focus`, as shown; "" for checkboxes and empty values.
pub(super) fn text(day: &Day, focus: Focus) -> String;
/// Writes an accepted value into the field at `focus`.
pub(super) fn write(day: &mut Day, focus: Focus, value: FieldValue);
/// What Del does on the field at `focus`.
pub(super) enum Clearing { ResetExtent(usize), Uncheck(usize, PeriodType), Empty, Nothing }
pub(super) fn clearing(day: &Day, focus: Focus) -> Clearing;
```

- Lines out of mod.rs: ~35 (`focused_text`, the match in `write_focused_field`, the decision in
  `clear_focused_field`).
- Risk: today `focused_text` and the "is it checked" test in Del read the stored day, not the
  shown day. Pass `timesheet.day(selected)`, not `as_shown()`. (The shown empty period gives
  the same result, but don't rely on it.)
- Alternative home: methods on `Focus` in focus.rs (192 -> ~230), next to `Field::text_in`.
  Same locality; a separate file keeps `Focus` about focus.

## 5. O21 "selected-day editing" (date + focus + `Edits`): **Not recommended.**

- With the screen split, the date and the focus are screen state, and `Edits` is shared
  (inside `OpenTimesheet`). Bundling them would give each screen its own undo stack or make
  the bundle the screen again.
- The useful remnant is the date going into `FocusNavigation` (1.5), without `Edits`.

## 6. Estimated line counts after tickets 15-22

| File | Now | After |
|---|---|---|
| src/app/mod.rs | 640 | ~295 (±15) |
| src/app/tracking.rs | – | ~300-330 (see 1.5) |
| src/app/screen.rs | – | ~35 |
| src/app/open_timesheet.rs | – | ~110 |
| src/app/field_values.rs | – | ~70 |
| src/app/period_ops.rs | – | ~60 |
| src/app/edits.rs | 70 | 70 |
| src/app/check_flow.rs | 232 | ~185 |
| src/app/navigation.rs | 218 | ~255 |
| src/app/field_editor.rs | 245 | ~265 |
| src/app/keys.rs | 162 | ~180 |
| render/day_list.rs, period_panel/mod.rs, rows.rs | 140/184/176 | +~3-5 each (params) |

`App` after the split: mods/uses ~35, `Outcome`/`Overlay` 14, struct ~16, open/new ~35, public
accessors ~40, handle_key/dispatch ~35, dialog actions ~12, carrying out `ScreenOutcome` and
global keys ~30, undo/redo ~15, check-flow glue ~30, go-to-date ~20, context helper ~10.

## 7. Tickets (dependency order)

- **15 Field values as free functions** (section 4). Blocked by: none. App -~35.
- **16 Period operations as free functions** (section 3). Blocked by: none. App -~25.
- **17 `OpenTimesheet`**: timesheet + `Edits` + changed days + unsaved flag; `CheckFlow` and
  `App` use it (1.1). Blocked by: none. App -~10, check_flow -~15.
- **18 Check flow without focus**: tidy before save/quit moves to `App`; the leaving check and
  the highlight move to `App` (later the screen); `FlowContext` goes; `GoTo` carries the
  problem (1.2). Blocked by: 17. App +~10, check_flow -~30.
- **19 Global keys**: `GlobalKey` split out of `TrackingKey` (section 2). Blocked by: none.
  Add the Ctrl+Alt+S test (R8).
- **20 Selected date in `FocusNavigation`** (1.5). Blocked by: 18. App -~15.
- **21 Copy and paste in `FieldEditor`** (1.5). Blocked by: 15. App -~10.
- **22 Tracking screen**: `TrackingScreen` + `screen.rs`; day list and period panel draw from
  it; `App` keeps the shared state and the overlay (1.3). Blocked by: 15-21. App -> ~295.
- Optional 23: move the Tracking-only modules (navigation, field_editor, active_input, viewport,
  field_values, period_ops, render day list/period panel) under `src/app/tracking/`. Pure move;
  worth it once a second screen exists.

Each ticket: behavior-preserving, tests unchanged except `use` paths (plus the one new test in
19), `cargo test`, `cargo clippy --all-targets -- -D warnings`, `mise run lint` (file length
only from 22 on), report mod.rs lines and debtmap.

## 8. Open questions for the maintainer

- Name for `OpenTimesheet`.
- Leaving check and highlight: in the screen (recommended) or in `CheckFlow` (1.2 alternative)?
- If `tracking.rs` still lands at 301-330 after 22: fallback F-a, F-b, or accept / stop?
