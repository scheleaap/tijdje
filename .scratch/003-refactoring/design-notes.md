# Design notes: deepening `Day` and `App` (003-refactoring)

Branch `feature/003-refactoring` @ 78c08ba. Read-only analysis. Vocabulary: codebase-design
(deep module, interface, seam, locality, deletion test) and GLOSSARY.md.

## 0. Facts that shape both answers

- `debtmap analyze src` today: #1 CRITICAL `App::dispatch_key` (ticket 10), #2 MEDIUM
  `src/app/mod.rs` god object "46 methods, 16 fields, 9 responsibilities". Nothing in
  `src/domain` is flagged. All timesheet domain files are already <= 300 lines
  (day.rs 193, period.rs 201, consistency.rs 178, sorted.rs 89, work_until.rs 84,
  indicators.rs 86, mod.rs 103).
  -> The `Day` work (ticket 11) is a design improvement, not needed for the done criteria.
- debtmap counts App's methods across all `impl App` blocks, including the 4 render files
  (`render/mod.rs`, `day_list.rs`, `period_panel/mod.rs`, `period_panel/rows.rs`, ~16
  methods). So moving App methods into more `impl App` files (ticket 09 as written) does
  not lower the god-object metric. Only real types that take fields away do. This backs
  the user's rejection of shallow splits with a measurable reason.
- Tests reach `Day` through its public fields: 113 `.periods` accesses (`d.periods[i]`,
  `.periods.len()`), 19 `Day { regular_expected_working_time, periods: vec![..], .. }`
  literals (domain_worked_time, domain_day_balance, domain_day_note, domain_total_balance,
  store_day_note, common::day). The app also mutates `day.periods` directly
  (`get_mut` for Project/Notes, `push`/`clear` for the shown empty period).
- Spec rule: "test assertions unchanged, only `use` paths may change". Any real change to
  `Day`'s interface changes test *call expressions* (not assertions, not expected values).
  That needs the maintainer's OK; it is a deviation from the spec text.

## 1. `Day`

### 1.1 What `Day` actually is today

Public methods (24): shows_empty_period, as_shown, is_empty, set_day_note, has_content,
worked_time, duration_of, regular_expected_working_time, absence_time,
actual_expected_working_time, absence, add_period, set_from, set_to, switch_extent,
toggle_period_type, remove_period, day_balance, normalize, has_implied_break_after,
implied_break_after, work_until, period_indicators, check.
Private/crate: sorted_indices, sorted_copy, next_from_to_period, ~12 `check_*` helpers.

Dependency that decides the cut: which methods need the **regular expected working time**?
A part-of-day period's duration depends on it (`Period::duration(regular)`). So everything
that sums durations (worked time, absence time, actual expected working time, day balance,
work until, missing break time) needs the whole `Day`. Everything else needs only the
period list (+ date/today for the open-period rule).

| Method group | Needs | Users |
|---|---|---|
| add/set_from/set_to (chained times)/switch_extent/toggle_period_type/remove | periods only | app mod.rs, tests (~45 sites) |
| normalize, sorted_indices, next_from_to_period, implied_break_after | periods only | check_flow, Timesheet::tidy_all_days, render rows, tests |
| check (consistency rules) | periods + date/today | check_flow, first_inconsistent_day, SortedDay, tests (3) |
| worked/absence/actual expected/day balance, duration_of | regular expected working time | render bottom_line + columns, Timesheet balances, tests (~17) |
| work_until | durations + time order | render bottom_line, tests (26) |
| period_indicators | time order + check | render rows, tests (3) |
| shows_empty_period/as_shown | periods | App (shown empty period rule) |

### 1.2 Corrections to the first guess

1. **`Periods` is right, and it is the deepest of the four.** It owns the invariants
   that matter: chained times, "checking an absence on the only period makes it a full
   day", sort order, removing empty periods, implied breaks. None of it needs the regular
   expected working time.
2. **`Day` does not become thin.** It keeps everything that needs the regular expected
   working time (totals, work until) and the day-level judgements in the glossary
   (consistency check, period indicators, absence, empty day). The guess undercounts it.
3. **`DayTotals` fails the deletion test.** It is a record of four numbers that `Day`
   computes; deleting it makes no complexity reappear anywhere. It adds a type and four
   fields to the interface to remove three methods. Callers use one or two totals each
   (bottom line: worked + actual expected; day list: day balance; total balance: sum of
   day balances). Recommendation: no type; keep the four methods on `Day` (one file
   `totals.rs`). Optional only if the maintainer wants the case-class style; cost ~17 test
   call expressions (`d.worked_time()` -> `d.totals().worked_time`).
4. **`SortedDay` does not own implied breaks.** `implied_break_after` works in *screen
   order* and is used by the period panel rows (`render/period_panel/rows.rs:43,158`) and
   tests; it belongs on `Periods`. `SortedDay` is the *time-ordered view without empty
   periods that maps results back to screen indices*. Its real job is the index mapping
   for consistency failures and period warnings, plus the work-until inputs. It should
   stay private (`pub(super)`), so it changes no public interface.
5. **Missed concept: the shown empty period.** `App::edit_selected_day` pushes
   `Period::default()` on a day without periods, runs the edit, then clears the periods if
   the day is still empty (mod.rs:677-698); `as_shown`/`shows_empty_period` support it.
   That is a domain rule (glossary: empty period) leaking into `App`. It belongs behind
   `Day`: `Day::edit_as_shown(|periods| ..) -> R`.
6. Minor: the doc comment on `Day::shows_empty_period` starts with a stray line copied
   from `is_empty` (day.rs:10).

### 1.3 Proposed types and interfaces

**`Periods`** (new, public, `domain/timesheet/periods.rs`; most of day.rs + parts of
sorted.rs/work_until.rs move here)

```rust
pub struct Periods(Vec<Period>);
impl Deref for Periods { type Target = [Period]; }   // read: [i], len, iter, last, get
impl From<Vec<Period>> for Periods; impl FromIterator<Period> for Periods;
impl Periods {
    // editing, in screen order
    pub fn add(&mut self) -> usize;                       // From = last To
    pub fn set_from(&mut self, i: usize, from: Option<TimeOfDay>);
    pub fn set_to(&mut self, i: usize, to: Option<TimeOfDay>);   // chained times
    pub fn set_project(&mut self, i: usize, text: &str);  // replaces app's get_mut
    pub fn set_notes(&mut self, i: usize, text: &str);    // replaces app's get_mut
    pub fn switch_extent(&mut self, i: usize, extent: Extent);
    pub fn toggle_period_type(&mut self, i: usize, t: PeriodType);
    pub fn remove(&mut self, i: usize);
    // order
    pub fn normalize(&mut self) -> Vec<Option<usize>>;    // sort + drop empty periods
    pub(in crate::domain) fn sorted_indices(&self) -> Vec<usize>;
    // gaps
    pub fn implied_break_after(&self, i: usize) -> Option<Period>;
    pub fn has_implied_break_after(&self, i: usize) -> bool;
}
```
No `DerefMut`: all mutation goes through the operations, so the invariants have one home.
Watch out: `Deref<[Period]>` brings `is_empty()` = "no periods", while `Day::is_empty()` =
"only empty periods". Name the Periods-level predicate differently (e.g.
`has_only_empty_periods`) and keep `Day::is_empty` as the glossary term.

**`Day`** (keeps fields public so the 113 `.periods[...]` reads keep compiling)

```rust
pub struct Day { pub regular_expected_working_time: Option<Minutes>,
                 pub day_note: Option<String>, pub periods: Periods }
impl Day {
    // note and content
    pub fn set_day_note(&mut self, text: &str);
    pub fn is_empty(&self) -> bool;           pub fn has_content(&self) -> bool;
    // the shown empty period (moved in from App)
    pub fn as_shown(&self) -> Cow<'_, Day>;   pub fn shows_empty_period(&self) -> bool;
    pub fn edit_as_shown<R>(&mut self, edit: impl FnOnce(&mut Periods) -> R) -> R;
    // durations (need the regular expected working time)
    pub fn regular_expected_working_time(&self) -> Minutes;
    pub fn duration_of(&self, p: &Period) -> Option<Minutes>;
    pub fn worked_time(&self) -> Minutes;     pub fn absence_time(&self) -> Minutes;
    pub fn actual_expected_working_time(&self) -> Minutes;
    pub fn day_balance(&self) -> Minutes;
    pub fn work_until(&self) -> Option<TimeOfDay>;
    // judgements
    pub fn absence(&self) -> Option<Absence>;
    pub fn check(&self, date: Date, today: Date) -> Option<ConsistencyProblem>;
    pub fn period_indicators(&self, date: Date, today: Date) -> Vec<Option<PeriodIndicator>>;
}
```
15 methods instead of 24, each a day-level concept from the glossary. The consistency
rules (`consistency.rs`) only read `self.periods`; they can stay `impl Day` (the glossary
says a *day* fails the check) or become `impl Periods` with `Day::check` calling it. I'd
keep them on `Day`: moving them adds a pass-through and gains nothing.

**`SortedDay`** (stays private; rename to `TimeOrderedDay` optional)

```rust
pub(super) struct SortedDay { day: Day, on_screen: Vec<usize> }
impl SortedDay {
    pub(super) fn of(day: &Day) -> Self;                              // was Day::sorted_copy
    pub(super) fn consistency_problem(&self, date, today) -> Option<ConsistencyProblem>;
    pub(super) fn period_warnings(&self) -> Vec<usize>;               // moved from indicators.rs
    pub(super) fn work_until_base(&self) -> Option<TimeOfDay>;
    pub(super) fn missing_break_time(&self) -> Minutes;
}
```
Gains locality: every "in time order, mapped back to the screen" rule is in one file;
`period_indicators` becomes a merge of three lists.

**`DayTotals`**: not recommended (see 1.2 item 3).

### 1.4 Impact on the public domain API and tests

- Re-export `Periods` from `domain`. `Day`, `Timesheet` API otherwise unchanged except
  the moved editing methods.
- Test call expressions that change (`d.op(..)` -> `d.periods.op(..)`), counted by grep:
  toggle_period_type 26, set_to 10, has_implied_break_after 7, implied_break_after 3,
  switch_extent 3, add_period 3 (-> `add`), normalize 3, set_from 2: **~57 lines**.
- Struct literals `periods: vec![..]` -> `periods: vec![..].into()`: **19 lines** (incl.
  `common::day`). Could drop to 1 line if tests build days through a helper, but that is
  itself a test edit.
- `.periods[i]`, `.periods.len()`, `.periods.last()` reads: **0 changes** (Deref).
- Expected values and assertions: unchanged.
- src: store/format.rs 1 line (`periods.into()` or collect into `Periods`), check_flow
  normalize 1, render rows 2, app mod.rs ~8 (and `edit_selected_day` shrinks by ~8).
- Alternative with zero test changes: keep the editing methods on `Day` as one-line
  forwarders to a private `Periods`. That keeps `Day`'s interface at 24 methods: shallow,
  which the maintainer rejected. Needs a decision: accept ~76 changed test lines (no
  changed assertions), or don't do ticket 11.

## 2. `App`

### 2.1 Where the 860 lines go today (mod.rs)

| Lines | What |
|---|---|
| 1-55 | mods, uses, `invalid_time_message`, `one_line`, `Outcome` |
| 56-164 | key classification types: `PeriodDefinition` 24, `EditingAction` 37, `AfterAccepting` 12, `Modifiers` 32 |
| 166-196 | struct (16 fields) |
| 198-303 | open/new, public accessors, handle_key, fit focus |
| 305-427 | `dispatch_key` 92 (CRITICAL) + `handle_tracking_key` 30 |
| 429-511 | editing keys, edit_active_input, move_after_accepting, project suggestion |
| 513-574 | focused_period, edit_or_toggle, copy, paste, focused_text |
| 576-698 | toggle/switch extent, start_editing, clear_focused_field, accept, edit_selected_day |
| 700-737 | undo, redo, notify, restore |
| 739-806 | leave_day_for, flow_with_context, carry_out, go-to-date key, go_to_day |
| 808-860 | Ctrl+Enter add period, delete period, select_day |

### 2.2 Candidates

**A1. `keys` module (key -> intent tables). Recommended.**
- State: none (free types). `Modifiers` is already used by `navigation.rs`,
  `active_input.rs` and `go_to_date.rs` via `super::Modifiers`; `one_line` by `focus.rs`
  and `go_to_date.rs`. They live in mod.rs only by accident.
- Interface: `Modifiers::of(key)`, `PeriodDefinition::of_alt_key(code)`, and for ticket 10
  `TrackingKey::of(code, modifiers) -> Option<TrackingIntent>` and
  `GlobalKey::of(key) -> Option<GlobalIntent>`, same pattern as `EditingAction::of`.
- Moves: ~60 now (Modifiers, PeriodDefinition, one_line); ~40 more in ticket 10 (the
  tracking/global key tables). Not shallow: these are separate types with their own
  behaviour, testable without `App`.

**A2. `FieldEditor` (the active input). Recommended, biggest win.**
- State: `Option<ActiveInput>` (moves from App).
- Behaviour that moves: `EditingAction`, `AfterAccepting`, `handle_editing_key`,
  `edit_active_input`, `take_project_suggestion`, `project_suggestion`, `start_editing`,
  the parse half of `accept` (time parsing, `invalid_time_message`), Enter-to-start-editing
  on a text field, and the active-input half of copy/paste.
- Interface towards App (returns results, no side effects on the timesheet):
  ```rust
  impl FieldEditor {
      fn is_editing(&self) -> bool;
      fn start(&mut self, focus: Focus, first: Option<char>, current: &str);
      fn handle_key(&mut self, key, focus, suggest: impl Fn(&str) -> Option<String>)
          -> EditorOutcome;
      fn accept_pasted(&mut self, focus, text: String) -> EditorOutcome;  // keeps old input on failure
      fn text_to_copy(&self) -> Option<String>;
      fn visible(&mut self, width) -> (String, usize);                   // for render
  }
  enum EditorOutcome { Editing, Rejected, Accepted { value: FieldValue, then: AfterAccepting },
                       Invalid(String) }
  enum FieldValue { Text(String), Time(Option<TimeOfDay>) }
  ```
  `App` writes the `FieldValue` into the day (one match, ~15 lines, using the new
  `Periods::set_*` ops) and moves focus by `then`.
- Moves: ~150 lines out of mod.rs; `field_editor.rs` ~200 lines. App loses 1 field.
- It is the "active input" mode of ticket 10, so ticket 10 just calls `editor.handle_key`.
- Risk: the invalid-time path must keep the active input and notify (today `accept`
  returns false); paste must restore the previous input on failure (mod.rs:559-562);
  Alt period definitions accept first and do nothing if that fails (mod.rs:344). Covered
  by app_editing/app_clipboard/app_period_types tests.

**A3. `Edits` (accepted changes + undo/redo; deepens `History`). Recommended.**
- Today `History` (44 lines) is a shallow two-stack; `App` does the clone, compare,
  record, mark-unsaved, restore, "Nothing to undo" notification, and the shown-empty-period
  rule (`edit_selected_day`, undo/redo/restore_or_notify/restore_day, ~70 lines).
- State: the undo/redo stacks.
- Interface:
  ```rust
  impl Edits {
      /// Runs `edit` on the day as shown; records it if it changed something.
      fn edit<R>(&mut self, ts: &mut Timesheet, date: Date,
                 edit: impl FnOnce(&mut Periods) -> R) -> (R, bool /*changed*/);
      fn edit_day_note(..)   // or edit takes &mut Day; see risk
      fn undo(&mut self, ts: &mut Timesheet) -> Option<Date>;   // date restored
      fn redo(&mut self, ts: &mut Timesheet) -> Option<Date>;
  }
  ```
  App: on `changed`, `flow.mark_changed(date)`; on undo/redo `Some(date)` keep focus
  within or select the day; on `None` notify.
- Moves: ~45 lines out of mod.rs, history.rs grows to ~100. With `Day::edit_as_shown`
  (1.3) the empty-period rule leaves the app entirely.
- Variant considered and rejected: also putting the period operations
  (toggle/switch/add/delete, ~100 lines) into `Edits` behind an `Edit` command enum
  (`apply(Edit, cx) -> outcome`). It would hit the 300 target more surely, but those
  operations are glue between `Day`, `Edits` and `FocusNavigation` and own no state; the
  type would need a context borrow of timesheet + navigation + selected (a second
  `FlowContext`). Borderline shallow; offer it only as a fallback (see 2.4).

**A4. `Viewport` (day list and period panel scrolling). Recommended, small.**
- State: `first_visible_day`, `last_visible_day`, `first_visible_period_row` (3 fields).
- Behaviour: render's first-day layout (`render/day_list.rs:88-105`), last visible day
  (`day_list.rs:38`), period row scrolling (`render/period_panel/mod.rs:136-147`),
  `go_to_day`'s "is it visible" test and relayout, `select_day`'s reset.
- Interface: `shows_day(date) -> bool`, `relayout_days()`, `reset_periods()`,
  `first_day(selected, height, line_of) -> Date`, `first_period_row(row, height) -> usize`.
- Moves: ~10 lines out of mod.rs, ~30 out of render, 2 fields fewer. Also takes render
  methods off `App`, which helps the debtmap method count.

**A5. Notifications and dialogs. Partly: fold into ticket 10's mode, not a separate type.**
- `notification: Option<String>` alone fails the deletion test (set, clear at key press,
  draw). Keep it a field.
- `dialog`, `go_to_date`, `help` are mutually exclusive in practice (keys go to the first
  open one; none of their handlers opens another). Ticket 10 should replace the three
  `Option` fields with one `enum Overlay { None, Dialog(Dialog), GoToDate(GoToDate),
  Help(HelpWindow) }` (plus "editing" from `FieldEditor::is_editing`). That *is* the
  keyboard mode; making it a separate ticket would do ticket 10 twice.
- Moves: ~10 lines; 2 fields fewer.

**A6. Period operations (add/delete/toggle/switch extent) as their own type. Not recommended.**
- No state of their own. Each is "edit the selected day as an accepted change, then move
  focus": `Edits` + `Periods` + `FocusNavigation` glue. As a type it needs a borrow
  bundle and has an interface as wide as its implementation. Better: deepen what they
  call: `Periods::remove` and `Periods::add` already return what focus needs; with A3 and
  `Day::edit_as_shown` each operation shrinks to ~5-8 lines in App.

**A7. Tracking-key handling as its own type. Not recommended.**
- It touches nearly all of App (navigation, editor, dialog, go-to-date, edits, flow).
  A type would be App again. Do it as ticket 10 intends: `TrackingKey::of` (A1) maps the
  key, App carries out the intent.

**A8. `Selection` (selected date + `FocusNavigation`). Optional.**
- `FlowContext { timesheet, navigation, selected, today }` exists only because these are
  loose App fields. A `Selection { date, navigation }` with `select(date)` (focus start,
  reset period scroll), `focus()`, `shown_day(&Timesheet)` would shorten `FlowContext`
  and remove `select_day`, `shown_day`, `shows_empty_period`, `fit_focus_to_period`,
  `focused_period` from App (~35 lines). Value is moderate; consider it if 2.4 shows
  App still above 300.

### 2.3 What `App` is left with (A1-A5 done, ticket 10 done)

Fields (~12): timesheet, flow, edits, editor, clipboard, clock, today, selected,
navigation, overlay, notification, viewport.

Methods: open/new; public accessors for tests and main (selected_day, focus, is_editing,
timesheet, shows_help, set_clipboard, refresh_today, has_unsaved_changes); handle_key with
the mode dispatch; carrying out tracking/global intents; copy/paste glue; writing an
accepted `FieldValue`; period ops glue (toggle, switch extent + focus, clear field, add
after last, delete); the check-flow glue (leave_day_for, flow_with_context, carry_out,
go_to_day, select_day).

Estimate (lines, incl. doc comments as the code base writes them):

| Part | Lines |
|---|---|
| mods + uses + Outcome | ~45 |
| struct | ~30 |
| open/new | ~40 |
| public accessors | ~45 |
| handle_key + mode dispatch + global intents | ~45 |
| tracking intents | ~30 |
| copy/paste + focused text/period | ~40 |
| apply FieldValue + move after accepting | ~35 |
| period ops glue | ~55 |
| undo/redo glue | ~15 |
| check-flow glue | ~60 |
| **total** | **~440** |

### 2.4 Can mod.rs reach 300 without shallow splitting? Honest answer

Probably not with A1-A5 alone: my estimate lands around 400-450 (uncertainty +-50; I did
not prototype it). What remains is App's actual job as the composition root: wiring key
intents to `Edits`, `FieldEditor`, `FocusNavigation`, `CheckFlow`. Options to close the gap:

- O-a: A8 `Selection` (-35) and moving copy/paste fully into `FieldEditor` +
  `FieldClipboard` (-20). Still ~380.
- O-b: the `Edit` command enum variant of A3 (period ops into `Edits`, -60 to -80). Lands
  ~300-320. Borderline shallow (context borrow, no own state for that part).
- O-c: one cohesive `impl App` file for "leaving the day" (leave_day_for, carry_out,
  go_to_day, select_day, flow_with_context, ~70). It is a distinct responsibility, but it
  is exactly the kind of split the maintainer rejected, and it does not lower debtmap's
  god-object count.
- O-d: ask the maintainer to accept mod.rs above 300 or to apply the "stop and ask" rule.

Also, independent of mod.rs length: the debtmap god-object item counts the ~16 render
methods on `App`. Even with mod.rs at 300, debtmap may still say MEDIUM. A4 helps; a
render view struct (render takes `&AppView` instead of `impl App`) would help more but is
out of this question's scope. Check debtmap after each ticket rather than at the end.

## 3. Recommended order

Given: ticket 10 (keyboard mode) follows the App work; ticket 11 (`Day`) is last.

1. **A1 `keys` module** (move `Modifiers`, `PeriodDefinition`, `one_line`). Pure move of
   existing types, unblocks the others, zero risk.
2. **A2 `FieldEditor`**. Largest cut; defines the "active input" mode ticket 10 needs.
   Write accepted values with the existing `Day` methods and `periods.get_mut` for now.
3. **A3 `Edits`** (deepen `History`). Independent of A2 apart from `accept` calling it.
   Keep the shown-empty-period rule inside `Edits` for now; it moves to
   `Day::edit_as_shown` in ticket 11.
4. **A4 `Viewport`**. Small, touches render; independent.
5. Measure mod.rs and debtmap. Decide O-a / O-b / O-d with the maintainer *before*
   ticket 10, so ticket 10 is not blamed for the remainder.
6. **Ticket 10**: `Overlay` enum (A5) + intent tables (A1) + one handler per mode;
   global keys in one place.
7. **Ticket 11 `Day`**: `Periods` with editing/order/implied breaks; `Day::edit_as_shown`;
   private `SortedDay` with period warnings; then simplify App's field writing and
   `Edits` to use them. Needs the maintainer's OK for ~76 changed test lines.

Ticket 09 as written ("group remaining App methods into impl App files") should be
rewritten to A1-A4, since `impl App` files don't change debtmap's god-object score.

## 4. Risks

- R1 Spec text: ticket 11 changes ~57 test call lines + 19 struct literals (no
  assertions). Needs explicit approval.
- R2 "Global keys" are not uniform today: Ctrl+Q/Z/Y/S are ignored while editing; Ctrl+C/V
  and Alt period definitions work while editing (Alt accepts first, does nothing if that
  fails). Ticket 10's "global keys in one place" must keep these per-mode differences.
- R3 F1/F2/Esc close help; F2 does nothing in tracking. Easy to lose in a mode rewrite.
- R4 `Deref<[Period]>` on `Periods` makes `periods.is_empty()` mean "no periods", unlike
  `Day::is_empty()`. Name clash invites bugs.
- R5 mod.rs likely ends ~400+ after the real extractions; reaching 300 needs one
  borderline step (O-b or O-c) or the maintainer's acceptance.
- R6 debtmap's god-object metric includes render's `impl App` methods; it may stay MEDIUM.
- R7 Order of side effects in `dispatch_key` (refresh today, clear notification, clear
  highlight before any handler; fit focus after) must stay at the top of the dispatcher.
