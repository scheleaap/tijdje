# Refactoring

Status: done

## Problem Statement

`mise run lint` shows that some modules have grown too big:

- **The app module** (about 1400 lines): `App` holds 21 fields and 67 methods across about 10 responsibilities. debtmap rates it CRITICAL as a god object.
- **Key dispatch**: the function that decides which part of the app gets a key press is the worst complexity hotspot (cyclomatic 29, cognitive 33, CRITICAL).
- **The timesheet domain module** (about 1000 lines): `Day` alone has 39 methods.
- **The rendering module** (about 1000 lines).
- **The store module** (about 450 lines).

Files this size are hard to change safely, both for me and for agents working on the code. They also make the file length check in `mise run lint` fail, which blocks turning lint into a CI gate.

## Solution

Restructure the code without changing behavior:

- Split every oversized module by responsibility.
- Pull the self-contained parts out of `App` into their own types.
- Replace the key dispatch chain with an explicit "who has the keyboard" mode.

The work is done when:

- every source file is at or below 400 lines, so the file length check in `mise run lint` passes;
- debtmap reports no CRITICAL, HIGH or MEDIUM items (LOW items may remain).

## User Stories

1. As the maintainer, I want no source file over 400 lines, so that every file is small enough to understand on its own.
2. As the maintainer, I want the file length check in `mise run lint` to pass, so that I can make lint a CI gate later.
3. As the maintainer, I want debtmap to report no CRITICAL, HIGH or MEDIUM items, so that the known complexity hotspots are gone.
4. As the maintainer, I want the app to behave exactly as before, so that the refactoring carries no user-visible risk.
5. As the maintainer, I want the existing tests to pass after every ticket, so that each step is proven safe on its own.
6. As the maintainer, I want test assertions left untouched, so that the tests still prove the same behavior; only `use` paths may change.
7. As the maintainer, I want `App` to delegate self-contained work to its own types, so that `App` stops being a god object.
8. As the maintainer, I want go-to-date to own its own state and key handling, so that its logic lives in one place.
9. As the maintainer, I want focus navigation (moving between days, periods and fields) in its own type, so that navigation rules can be read and changed in one place.
10. As the maintainer, I want the save/quit/consistency-check flow in its own type, so that "when to check and what to show" is separate from editing.
11. As the maintainer, I want clipboard copy and paste in their own part, so that clipboard behavior is not mixed with key dispatch.
12. As the maintainer, I want the rest of `App`'s methods grouped into files by responsibility, so that no single file carries all of `App`.
13. As the maintainer, I want an explicit mode that says who has the keyboard (a dialog, go-to-date, help, an active input, or the tracking view), so that key dispatch is a simple choice of handler.
14. As the maintainer, I want each mode to have its own key handler, so that adding a key touches only the relevant mode.
15. As the maintainer, I want the consistency rules in their own domain module, so that the 11 checks are easy to find and extend.
16. As the maintainer, I want the period type and absence tables in their own domain module, so that period type definitions sit together.
17. As the maintainer, I want project suggestion in its own domain module, so that it doesn't make the timesheet module bigger.
18. As the maintainer, I want the timesheet to tidy all its days on request (sort periods and remove empty periods), so that the app no longer walks through days to apply a domain rule.
19. As the maintainer, I want rendering split per screen part (day list, period panel, dialogs and notifications, help and function keys, shared styles), so that I can find the code for what I see on screen.
20. As the maintainer, I want file system access in the store split from the file format, so that disk access and the YAML layout can change independently.
21. As the maintainer, I want the store's file format (YAML layout and mapping to the domain) in its own module, so that load and save read as a short flow.
22. As an agent implementing later features, I want small modules with clear responsibilities, so that I can load only the code relevant to my task.

## Implementation Decisions

- **Pure refactoring.** No behavior change, no new features, no changes to the saved file format.
- **Domain split.** The timesheet domain module is split by responsibility into these modules:
  - the consistency rules
  - the period type and absence tables
  - project suggestion

  `Day`, `Period` and `Timesheet` stay in the timesheet module. The domain's public interface stays the same; types may move between modules as long as the domain re-exports them or test imports are updated.
- **Tidying all days moves into the domain.** `Timesheet` gets an operation that sorts every day and removes its empty periods. It reports what moved on a given day, so the app can keep the focus on the same period. Before saving and quitting, the app calls this operation instead of looping over days itself.
- **Rendering.** The rendering module becomes a module with one submodule per screen part:
  - the day list
  - the period panel
  - dialogs and notifications
  - help and function keys
  - shared styles and layout constants
- **Store.** File system access (the `FileSystem` port and the real implementation; the in-memory one stays with the test helpers) gets its own module. The file format (serde models, YAML output, mapping to the domain) gets its own module. Loading, saving, the schema version check and the error types stay in the store module.
- **App: self-contained parts get their own types.** A part that owns its own state gets its own type with that state, and `App` delegates to it. The candidates:
  - go-to-date
  - focus navigation
  - the save/quit/consistency-check flow, including the remembered inconsistent day and the highlighted periods
  - the clipboard

  The implementer may adjust this list after reading the code, but must keep the rule: state moves with the behavior that owns it.
- **App: no shallow splits.** Spreading `App`'s methods over extra `impl App` files only to meet the line limit is rejected: it doesn't make `App` smaller, and debtmap still counts it as one god object. Instead, these further types own their state:
  - a `keys` module for key classification
  - a `FieldEditor` that owns the active input
  - `Edits`, deepening undo/redo
  - a `Viewport` that owns the scroll state

  The design notes in the spec directory have the details.
- **App: second round (tickets 15–23).** After ticket 14, `src/app/mod.rs` was still 640 lines, and 355 of them were tracking-view code. The second design notes in the spec directory have the details.
  - **Tracking screen.** A `TrackingScreen` owns the tracking view, and `App` keeps only what all screens share. This prepares for the planned projects and statistics screens.
  - **`Document`.** A new type (named `OpenTimesheet` until ticket 24 renamed it) bundles the timesheet, `Edits`, the changed days and the unsaved flag. Undo stays session-wide, one history for the whole file, because projects will live in the same file.
  - **Free-function modules.** Logic without state of its own may live in a module of free functions with narrow parameters, such as `field_values` and `period_ops`. A function or context that needs nearly all of `App`'s fields is a shallow split in disguise, and is not allowed.
  - **Screen-owned dialogs (ticket 25).** A screen owns its own dialogs; `App` keeps only app-wide dialogs and help, and blocks global keys while a screen dialog is open.
  - **No separate commands layer.** `keys.rs` already maps keys to intents. Only the global keys get their own table.
- **Day: split out `Periods`.** A domain type `Periods` owns the period list and its editing, tidying and implied breaks. `Day` keeps what needs the expected working time and the day-level judgements, and gains `edit_as_shown`. Spreading `Day` over topic files (as ticket 01 did) is shallow, so this replaces it. There is no `DayTotals` type: a record of four numbers would add nothing.
- **Key dispatch.** An explicit mode decides which handler gets a key:
  - an open dialog
  - go-to-date
  - help
  - an active input
  - the tracking view

  The open dialog, go-to-date and help become one `Overlay` enum instead of three separate optional fields. Keys that work across modes (such as save, undo, redo and quit) are handled in one place, keeping today's per-mode differences. The dispatcher only picks the handler.
- **Done criteria.**
  - Every source file is at or below 400 lines.
  - `mise run lint` passes.
  - debtmap reports no CRITICAL, HIGH or MEDIUM items.

  If, after the real extractions, `src/app/mod.rs` is still over 400 lines or debtmap still rates something MEDIUM or worse, stop and ask the maintainer. Don't fall back to a shallow split.

## Testing Decisions

- **Good tests check external behavior only:** key presses in and the rendered screen out, domain results, and file contents. Implementation details aren't tested. That is why the existing tests can stay as they are through a refactoring.
- **Seams (all existing, no new ones):**
  - `App`, driven by key presses and checked through the rendered screen (the `app_*` integration tests). These cover the app split, key dispatch and rendering.
  - The domain's public interface (the `domain_*` tests). These cover the domain split and the tidy-all-days operation.
  - The store's load and save with an in-memory file system (the `store_*` tests). These cover the store split.
- Test assertions don't change. Only `use` paths may change. One exception: the `Periods` split may change test call lines and struct literals (e.g. `day.periods.add()`), but never expected values.
- New tests are added only where a moved piece turns out to have no coverage. The tidy-all-days operation is one candidate; the `app_consistency` tests already cover it indirectly.
- Every ticket ends with `cargo test`, `cargo clippy` and `mise run lint` (apart from the file length check, until the last oversized file is split) all green.

## Out of Scope

- A file length limit for the integration tests, many of which are also over 300 lines.
- Making `mise run lint` a CI gate. That comes after this spec.
- Any behavior, UI or file format change.
- LOW-priority debtmap items.

## Further Notes

- Ticket order: the timesheet domain, then rendering, then the store, then the `App` split (several tickets, one per part pulled out), then key dispatch, then the `Periods` split. Key dispatch is easier once the parts it dispatches to exist.
- The limit was raised from 300 to 400 lines after ticket 22: the tracking screen ended at 361 lines, and the third design notes found no real cuts large enough to get it under 300.
- Second round, in order: field values, period operations, `Document` (renamed from `OpenTimesheet` in ticket 24), check flow without the focus, global keys, the selected date in navigation, copy and paste in the field editor, the tracking screen, then the tracking folder.
- The `App` and `Day` designs were revised mid-implementation, after tickets 01–08, because the planned `impl App` split was shallow. The analysis is in the design notes in the spec directory.
- The consistency rules already live in the domain. The app only decides when to check and how to show the result, and that split is intentional.
