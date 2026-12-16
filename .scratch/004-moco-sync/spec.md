# Moco sync

Status: ready-for-agent

## Problem Statement

I record my working time in Tijdje, but my employer needs it in Moco as activities (project + task + duration). Today I retype every day's time into Moco by hand: slow, error-prone, and hard to check afterwards whether both still agree.

## Solution

A **Moco sync** from Tijdje to Moco, started with F5 (function-key bar label "Sync"). A dialog, "Sync with Moco", lets me pick a **sync range** (selected day, selected week or selected month, relative to the day selected in the day list), immediately compares Tijdje's worked time on project "Otto" with the **booked time** in Moco per day, and lists the **sync differences**. Synchronize makes Moco match Tijdje for those days; Tijdje is the source of truth. The UI stays responsive throughout: comparing and syncing run in the background.

For now only project "Otto" is synced, always to Moco project 949153338, task 38277351. A later spec introduces managed projects mapped to 0..1 Moco tasks.

## User Stories

### Opening the dialog

1. As a consultant, I want F5 to open the "Sync with Moco" dialog, so that I can sync without leaving the keyboard.
2. As a consultant, I want the function-key bar to show "Sync" on F5, so that I can discover the feature.
3. As a consultant, I want F5 to do nothing while an input field is in edit mode, like every other function key, so that I first finish or reject my input.
4. As a consultant, I want F5 to show a global notification "Moco sync needs moco.account and moco.api_key in <config path>" when the config file or either setting is missing, so that I know how to set it up.
4a. As a consultant, I want my Moco account and API key in a config file at `$XDG_CONFIG_HOME/tijdje/config.yaml` (default `~/.config/tijdje/config.yaml`), so that I don't need environment variables.
4b. As a consultant, I want Tijdje to refuse to start, with the error, when the config file exists but can't be read or parsed, so that a broken config never goes unnoticed.
4c. As a consultant, I want Tijdje to refuse to start when the config file is accessible by group or others, telling me to `chmod 600` it, so that my API key stays private.
5. As a consultant, I want the Help window to list "F5 — Sync worked time with Moco" in its General group, so that I can look it up.

### Choosing the sync range

6. As a consultant, I want three radio buttons, Selected day, Selected week and Selected month, so that I can choose which days to sync.
7. As a consultant, I want Selected week to be chosen when the dialog opens, so that the most common case needs no extra key.
8. As a consultant, I want the ranges to be relative to the day selected in the day list, so that I can sync a past week or month by selecting a day in it first.
9. As a consultant, I want Selected week to cover Monday–Friday of the selected day's week, so that it matches Tijdje's days.
10. As a consultant, I want Selected month to cover all weekdays of the selected day's calendar month, so that a month-end check is one action.
11. As a consultant, I want future days in the range to be included, so that the range is predictable.
12. As a consultant, I want ↑/↓ in the radio group to change the range right away, so that I see its differences without an extra step.
13. As a consultant, I want hotkeys d, w and m for the three ranges, so that I can switch ranges with a single key.

### Comparing

14. As a consultant, I want the comparison to start as soon as the dialog opens, so that I don't have to ask for it.
15. As a consultant, I want the list to show a spinner and "Comparing with Moco…" while comparing, so that I know the app is working.
16. As a consultant, I want to keep using the dialog (change range, cancel) while comparing, so that a slow network never freezes the app.
17. As a consultant, I want a range change to cancel the running comparison, disable Synchronize and start a new comparison, so that the list never mixes ranges.
18. As a consultant, I want results of a canceled comparison to be ignored, so that a late answer can't overwrite the current list.
19. As a consultant, I want the comparison to use Tijdje's in-memory timesheet, including unsaved changes, so that I sync what I see.
20. As a consultant, I want only periods whose project is "Otto" (trimmed, ignoring case) to count, so that other projects are not booked on the Otto task.
21. As a consultant, I want only my own Moco activities on the Otto project and task to count as booked time, so that other tasks and colleagues are ignored.
22. As a consultant, I want worked time and booked time compared exactly, booked seconds against worked minutes × 60, with both columns in the same duration format, like `1h20m`, and the Moco column with seconds when not a whole minute, like `1h19m48s`, so that Moco matches Tijdje to the second.
23. As a consultant, I want Synchronize to be enabled once the comparison finds at least one sync difference, so that I can act on it.

### The list

24. As a consultant, I want one row per sync difference, showing the day, Tijdje's worked time and Moco's booked time, so that I see what will change.
25. As a consultant, I want the day in Tijdje's padded Dutch date format (ADR-0005), so that it looks like the day list.
26. As a consultant, I want column headers "Day │ Tijdje │ Moco" above the rows, instead of repeating the labels on every row, so that rows stay short.
27. As a consultant, I want the headers to stay in place while the rows scroll, so that I always know which column is which.
28. As a consultant, I want no headers while the list shows a spinner, an error or "No differences", so that headers only appear above day rows.
29. As a consultant, I want days with a consistency failure or an open period listed with that reason instead of times, and left out of the sync, so that unreliable worked time never reaches Moco.
30. As a consultant, I want "No differences" when Tijdje and Moco agree on every day of the range, with Synchronize disabled, so that I know there is nothing to do.
31. As a consultant, I want the list to be about 8–9 rows high and scrollable, with its columns spread over the dialog's width, so that a month is easy to scan.
32. As a consultant, I want to focus the list and move through it with ↑/↓, so that I can inspect each day.
33. As a consultant, I want Tab to skip the list when it has no day rows, so that focus never lands on nothing.
34. As a consultant, I want the selected row shown in the selection colors only while the list has focus, so that there is one visible focus.
35. As a consultant, I want Enter on a day row to close the dialog without syncing and select that day, so that I can fix it in Tijdje.

### Errors while comparing

36. As a consultant, I want a failed comparison (no network, invalid key, rate limit) to show one short error row, with the full reason wrapped below the table, so that I know what went wrong.
37. As a consultant, I want a Retry button in place of Synchronize after a failed comparison, so that I can try again without changing the range.

### Synchronizing

38. As a consultant, I want Synchronize to write all sync differences of the list to Moco without comparing again first, so that what I saw is what gets synced.
39. As a consultant, I want a day without booked time to get one new activity with its worked time, so that Moco catches up.
40. As a consultant, I want a day with booked time to have its first activity updated to the worked time and any further activities on the task deleted, so that Moco has exactly one activity per day.
41. As a consultant, I want a day with no Otto worked time in Tijdje to have its activities on the task deleted, so that Tijdje stays the source of truth.
42. As a consultant, I want no descriptions written, and existing descriptions left untouched, so that what I typed in Moco stays.
43. As a consultant, I want each row to show a spinner while its day is synced, then ✓ or ✗, with Moco's full message for the selected row wrapped below the table, so that I see progress and failures per day.
44. As a consultant, I want a day Moco refuses (e.g. locked or billed, 422) to show ✗ and not be retried automatically, so that the sync never loops.
45. As a consultant, I want the range, Synchronize and Enter on the list to be locked during the sync, so that nothing changes under a running sync.
45a. As a consultant, I want to change the range again once the sync is done, and to re-choose the same range to compare again, so that I can check the result or sync a larger range without reopening the dialog.
46. As a consultant, I want Esc or Cancel during the sync to stop after the current day, with the dialog open until that day shows its ✓ or ✗, so that I can interrupt safely and see how far the sync got.
47. As a consultant, I want Cancel to become Close when the sync is done, so that the label says what happens.
48. As a consultant, I want Esc to work like Cancel/Close at all times, so that Esc always gets me out.
49. As a consultant, I want hotkeys s for Synchronize, r for Retry and c for Cancel/Close, without Alt, so that the dialog follows the UI guidelines for dialogs without input fields.

## Implementation Decisions

### Domain

- **Sync range**: computed from the selected day and the chosen kind (day, week, month); yields the weekdays in it.
- **Worked time on a project**: a day's worked time restricted to work periods whose project matches (trimmed, case-insensitive). The fixed project name "Otto" is a hard-coded constant for now, as are Moco project ID 949153338 and task ID 38277351; a later spec moves them into the timesheet YAML.
- **Sync difference**: a day of the range whose worked time on the project differs from its booked time, to the second. Days with a consistency failure or an open period are reported as excluded, with the reason, and never synced.
- **Reconcile rule** (pure): given a day's target minutes and its existing Moco activities on the task, decide the writes:
  - target 0 → delete every activity;
  - no activities → create one with the target duration and no description;
  - otherwise → update the first activity's duration (description untouched) and delete the others.
- Moco activities are seen by the domain only as (ID, date, duration); nothing Moco-specific beyond that leaks in.

### Moco port and adapter

- A new port, **`Moco`**, injected into `App` like `Clock` and `Clipboard`. It is request-only: each call (fetch the booked activities for a date range; apply one day's writes) takes a request ID and returns immediately. Results arrive later as events through a new public **`App::handle_event`**.
- The real adapter runs each request on a background thread (ADR-0004) with a blocking HTTP client (ureq) and short timeouts, and posts the result into the app's event queue.
- Adapter details: base URL `https://{moco.account}.mocoapp.com/api/v1`; header `Authorization: Token token={moco.api_key}` (a user API key); the user ID from `GET /session`; activities from `GET /activities` filtered by `from`, `to`, `user_id`, `project_id` and `task_id`, following pagination; writes with `POST /activities` (`date`, `project_id`, `task_id`, `seconds`), `PUT /activities/{id}` (`seconds` only) and `DELETE /activities/{id}`.
- Errors are mapped to a message per request: 401/403 (key), 422 (Moco's message, e.g. locked or billed), 429 (rate limit), network/timeout.
- Credentials come only from the config file (YAML): `moco.account` and `moco.api_key` in `$XDG_CONFIG_HOME/tijdje/config.yaml`, falling back to `~/.config/tijdje/config.yaml`. No environment variables; nothing is written to the timesheet.
- A missing config file or `moco` section only disables the Moco sync (F5 shows the notification). A config file that can't be read or parsed, or whose permissions allow group or others any access (`mode & 0o077 != 0`, as ssh checks), stops Tijdje at startup with the error; for permissions: `tijdje: <path> is accessible by others; run: chmod 600 <path>`.

### Event loop (ADR-0004)

- The main loop takes everything from one event queue: key events from a reader thread, background job results, and ticks (the existing clock check and, while a job runs, a faster tick that animates spinners).
- Cancellation is cooperative: the dialog tags each request with an ID and ignores results whose ID is no longer current. An in-flight request runs to completion or timeout.

### The Sync dialog

- An app-wide overlay like the existing dialogs, in the window colors, titled "Sync with Moco".
- Elements in screen order: the radio group (Selected **d**ay / Selected **w**eek / Selected **m**onth, week preselected), the table (about 8–9 rows, scrollable, columns spread over the dialog's width, headers "Day │ Tijdje │ Moco" only above day rows), and the buttons **S**ynchronize (default) and **C**ancel.
- Initial focus: the radio group.
- States:
  - comparing: spinner row, Synchronize disabled;
  - compared with differences: day rows, Synchronize enabled;
  - no differences: message row, Synchronize disabled;
  - comparison failed: a short error row, the full error wrapped below the table, **R**etry in place of Synchronize;
  - syncing: per-row spinner/✓/✗, the full error of the selected row wrapped below the table, the range, Synchronize and Enter on the list locked;
  - synced: Cancel becomes Close; the ✓/✗ rows stay until the range is chosen again (also the same range), which starts a new comparison and turns Close back into Cancel.
- The dialog writes days in sequence, one day's writes at a time, so stopping after the current request is well-defined.
- Enter on a day row (not during the sync) closes the dialog and selects that day, as Go to date does.

### UI guidelines and docs

- The UI guidelines already have the rules for hotkeys, table colors and scrolling, and focus in dialogs. Add:
  - a Radio buttons section: `(•)` chosen and `( )` not chosen, one per row, hotkey in blue; with focus, the chosen row is in the selection colors, otherwise all rows are in the window colors;
  - a disabled button state: normal button colors with faint text, no blue hotkey.
- Help: one line in the General group, "F5 — Sync worked time with Moco". Dialog keys stay out of Help, as for the other dialogs.
- arc42: update Section 3 (Moco as an external system, HTTPS/JSON interface) and Section 5 (the Moco port and adapter, the event queue); use the `arc42-section-03` and `arc42-section-05` skills.
- Glossary terms used: Moco sync, Booked time, Sync range, Sync difference (already in the glossary).

## Testing Decisions

- Good tests check external behavior: what the screen shows and what requests the app makes in response to keys and events. They do not check internal state or private functions.
- **App level (main seam)**: drive `App` with `handle_key` and `handle_event`, render to a `TestBackend`, and inject a fake `Moco` that records requests; the test answers them through `handle_event`. This covers:
  - F5 opening the dialog, and being ignored in edit mode;
  - the notification for missing credentials;
  - the default range and changing ranges;
  - the spinner, stale results being ignored, the list, headers and "No differences";
  - excluded days, the error and Retry;
  - the sync's ✓/✗ rows, locking, stopping with Esc, Cancel→Close, and Enter jumping to a day.

  Prior art: the `tests/app_*.rs` tests, e.g. Go to date and Help, with ports faked as in the shared test helpers.
- **Domain level**: sync range, worked time on a project, sync differences and excluded days, and the reconcile rule, as pure functions. Prior art: the `tests/domain_*.rs` tests, e.g. worked time and day balance.
- **Adapter level**: the HTTP adapter against an in-process stub server (`httpmock`, dev-dependency only), with fixtures taken from the examples in Moco's OpenAPI spec. This covers headers, query parameters, pagination, JSON mapping, the calls made per reconcile decision, and error mapping (401, 422, 429, timeout).
- No tests against a real Moco account. No Prism/OpenAPI-generated mock server for now.

## Out of Scope

- Managed projects and a project → Moco task mapping (next spec); any project other than "Otto".
- Activity descriptions (period notes, day notes).
- Syncing absences (schedules) or presences.
- Syncing from Moco to Tijdje.
- Automatic or scheduled syncs, and storing Moco activity IDs in the timesheet.
- Moco rounding (the account doesn't round).
- Dialog keys in the Help window.
- Tests against a real Moco account; Prism.

## Further Notes

- Research: `docs/research/moco.md`. The account books activities, doesn't round, and doesn't require descriptions.
- Rate limit: 120 requests / 2 minutes. A month sync stays well below it, but a 429 is shown as an error, not retried.
- Open questions from the research that may surface in real use: the exact required fields of `POST /activities` (OAS vs. legacy docs), and what `PUT` returns for billed or locked activities. Both surface as ✗ with Moco's message.
- Decisions: ADR-0004 (background work on threads with one event queue), ADR-0005 (Dutch date format).
