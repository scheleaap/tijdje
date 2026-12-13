# Design notes 3: cutting `src/app/tracking.rs` (361 lines) to <= 300

Branch `feature/003-refactoring` at e0f0063. Read-only analysis. Line counts are estimates
(raw lines incl. doc comments and blanks), rustfmt wrapping included roughly.

## 0. Where the 361 lines are

| Block | Lines |
|---|---|
| header, uses | 19 |
| struct + `new` | 22 |
| accessors `selected_day`, `focus`, `is_editing` | 12 |
| pass-throughs `clear_highlight`, `fit_focus_to_period`, `follow_moved_periods` | 14 |
| `handle_key`, `handle_screen_key`, `handle_tracking_key` | 70 |
| accepting: `finish_editing`, `move_after_accepting`, `accept`, `write_focused_field` | 40 |
| `edit_or_toggle_focused_field`, `clear_focused_field` | 30 |
| period edits: `toggle_period_type`, `switch_extent`, `edit_selected_periods` | 30 |
| `move_down_or_add_period` | 18 |
| delete: `ask_to_delete_focused_period`, `delete_focused_period` | 26 |
| days: `show_restored`, `leave_day_for`, `show_problem`, `highlight`, `go_to_day`, `select_day` | 51 |

Key dispatch (70) and the day/leave logic (51) touch every field plus the doc; they are the
screen's own job and can't leave without becoming a shallow split.

## 1. Candidates

### C1 `period_ops::PeriodOp` + `apply(day, op)`: real (moderately deep). ~30-40 lines out.

Interface: `enum PeriodOp { Toggle(usize, PeriodType), SwitchExtent(usize, Extent),
Delete(FieldFocus), AddAfterTheLast }` and
`fn apply(day: &mut Day, op: PeriodOp) -> Result<Option<Focus>, &'static str>`.
Every op runs inside `edit_as_shown` itself (as `add_after_the_last` already does) and
returns the focus after it, or why it can't run. `PeriodDefinition` gets `fn on(period) ->
PeriodOp` (keys.rs or period_ops).

Screen keeps one method:

```rust
fn run(&mut self, op: PeriodOp, cx: &mut ScreenContext) {
    match cx.doc.edit_day(self.selected_day(), |day| period_ops::apply(day, op)) {
        Ok(Some(focus)) => self.navigation.set_focus(focus),
        Ok(None) => {}
        Err(text) => cx.notify(text),
    }
}
```

- Removed: `toggle_period_type` 11, `switch_extent` 10, `edit_selected_periods` 9.
- Shrunk: `Define` branch 8 -> 1, `move_down_or_add_period` 18 -> ~8, `delete_focused_period`
  9 -> ~6. Added `run` ~10.
- Net tracking.rs ~-40; with the closure variant (no enum, uniform `&mut Day -> Result<Option
  <Focus>, _>` functions plus a generic `edit_periods` helper) ~-30.
- period_ops.rs 60 -> ~95. mod.rs +1 (delete needs `tracking_with_context`): 292 -> 293.
- Why real: one uniform result ("focus after, or why not") replaces five ad-hoc
  post-processing paths; testable on a `Day` alone. Deletion test: focus/notify handling
  reappears at 5 call sites.
- Caveat: the enum is a dispatcher. design-notes-2 section 2 rejected a key `Command` enum;
  this differs (one consumer, uniform outcome, ops not keys), but the closure variant is the
  safer, slightly smaller cut.

### C2 Delete question as a free function: real. ~9 lines out.

`fn delete_question(day: &Day, focus: Focus) -> Option<Dialog>` (in period_ops, or
`Dialog::delete_period_at(day, focus)`). Holds "the empty period of a day without periods
and the day note can't be deleted" plus the label. Pure, narrow, testable.
`ask_to_delete_focused_period` 17 -> ~7.

### C3 `Viewport` resets the period scroll itself on a day change: real. ~6-8 lines out.

`first_period_row` gets the shown day (`selected: Date`); the viewport remembers the day it
last laid out and scrolls to the top when it differs. Removes `select_day` (5; 2 call sites
call `navigation.select` directly), `show_restored`'s bool handling, and
`FocusNavigation::restored`'s bool return. The scroll rule moves next to the scroll state
(locality), testable in viewport.rs.
- Behavior check: selecting the same day again (go to date = selected day, `show_problem` on
  the selected day) no longer resets the scroll. Focus goes to From of period 0, which
  `first_period_row` scrolls into view anyway; with a highlight, the first highlighted period
  is scrolled into view instead of starting from the top. Needs the maintainer's OK.

### C4 `OpenTimesheet::tidy_and_check(date, today)`: real, small. ~4-5 lines out.

`-> (Vec<Option<usize>>, Option<ConsistencyProblem>)`: tidies and checks only if the day
was changed in this session. Narrow, testable without the screen. `leave_day_for` 18 -> ~13.
open_timesheet.rs 93 -> ~105.

### C5 Inline single-use private wrappers: legitimate, not a unit. ~8 lines out.

`accept` (used once, in `Define`) and `write_focused_field` (used once, in `finish_editing`)
inline into their callers. Removes indirection, no new module.

### C6 `Clearing` returns a `PeriodOp` (needs C1): real, ~2-3 lines out.

`Clearing::Op(PeriodOp) | Empty | Nothing`; `clear_focused_field` loses one arm.

### Rejected

- R1 Highlight type (`Highlight { periods }` with `show`/`clear`/`first`/`contains`): shallow,
  a `Vec` wrapper; ~0-5 lines out, ~30 lines new file. Deletion test: nothing reappears.
- R2 Leaving / going to a day in `FocusNavigation` (+ viewport): needs doc (was_changed,
  tidy, check), today, notification, highlight, viewport. That is the whole screen: shallow
  split in disguise.
- R3 Leave/highlight into `CheckFlow` (F-b of notes 2): same problem, needs navigation,
  viewport and highlight.
- R4 Deeper accept in `FieldEditor` (editor writes the value and moves focus itself): needs
  doc, date and navigation, i.e. nearly all fields. Shallow in disguise.
- R5 `FocusNavigation::after_accepting(then, timesheet)`: `Down` still needs the add-period
  path in the screen; ~3 lines saved, +8 in navigation. Borderline shallow.
- R6 App calls `tracking.navigation.fit_to_period` etc. directly to drop the pass-throughs:
  ~13 lines, but App reaches into screen internals; weakens the screen's interface. Opposite
  of deepening.
- R7 Moving key dispatch to keys.rs: needs everything; notes 2 section 2 rejected it.

## 2. Totals

| Candidate | Lines out | Kind |
|---|---|---|
| C1 PeriodOp / apply | 30-40 | real (moderate; closure variant 30) |
| C2 delete question | ~9 | real |
| C3 Viewport day-change reset | 6-8 | real (small behavior change) |
| C4 tidy_and_check | 4-5 | real, small |
| C6 Clearing -> PeriodOp | 2-3 | real, needs C1 |
| C5 inline wrappers | ~8 | simplification, not a unit |

Real units: ~51-65, midpoint ~55. With C5: ~59-73. Resulting tracking.rs: ~295-310
(real units only), ~290-302 with C5.

## 3. Verdict

Borderline, not reliably under 300. It only lands at <= 300 if C1 is done as the enum
variant and every estimate hits its upper end, and C1's enum is the one piece that leans
toward a dispatcher. Recommendation: raise the limit to 400. C1 (closure or enum variant),
C2 and C4 are still worth doing on merit (uniform period-op outcome, pure delete rule,
narrow leave check); C3 only with the maintainer's OK on the scroll edge case.
