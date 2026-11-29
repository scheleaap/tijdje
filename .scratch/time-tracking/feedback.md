# Feedback and open issues

Running list of user feedback and known open points that aren't covered by a ticket's acceptance criteria yet. Turn items into tickets (or fold them into one) when they're picked up.

## Open

- **Other terminals unverified** (ADR-0001, ADR-0003): emoji rendering is only checked in Ptyxis, which ADR-0003 drops. Ghostty (now the main terminal), kitty, foot and Alacritty are still to be checked.
- **Projects screen** (user note, ticket 09): a future "Projects" screen will let projects be defined. Until then, project suggestions come from the projects anywhere in the timesheet.
- **Total balance performance** (review of ticket 02): the total balance is recalculated from the first recorded day for every visible row. Fine for now; may need caching after years of data.

## Done

- **Scattered period type definitions** (review of ticket 20): adding a period type takes ~9 scattered edits (`Field`, `Field::ALL`, `Field::CHECKBOXES`, `Field::period_type`, the alt key, the emoji, the field geometry, the field text, `PERIOD_TYPE_NAMES`, the absence). One table per `PeriodType` would gather them. Planned in ticket 36.
- **Left panel border breaks when scrolling** (user bug report, 2026-11-20, after tickets 14/17): after scrolling the day list, the left panel's right border is missing on rows that scrolled in. Reproduced in a screen model (`tests/terminal_output.rs`) for terminals that advance two cells after an emoji with a variation selector (Ghostty, kitty, foot): ratatui writes the cell covered by 🏖️/⚠️ right after it without moving the cursor, when that cell held a separator line before, so the rest of the row shifts one cell right over the border. Fixed in `wide_symbols::draw` by skipping the covered cells; checked by hand in Ghostty.
- **Drop panel focus**: planned in ticket 15.
- **No "0h" for durations under an hour**: planned in ticket 22.
- **Empty field on a day without periods**: planned in ticket 15.
- **Alt+1/2/3 fill a day fraction**: superseded by part of day (ticket 21).
- **Remaining time**: superseded by the new bottom line (ticket 22).
- **`--help` argument**: planned in ticket 12.
- **Clock port**: planned in ticket 13.
- **Notes keeps its text when typing**: done after ticket 11. Typing in Notes adds to the text; Enter edits any field with its text; Alt+Enter/Alt+Del add/delete periods; Enter toggles checkboxes. Superseded by the second design round (see the spec).
- **←/→ between fields**: done after ticket 11 (stops at the period's edges).
- **Shift+arrows change the day**: done after ticket 11, with Alt instead of Shift (Ptyxis uses Shift+PgUp/PgDn for scrollback); Alt+↑/↓/PgUp/PgDn replace Ctrl+↑/↓. Superseded by the second design round (see the spec).
- **Cursor shows up in the left panel while editing**: fixed after ticket 11 (the wide-symbol repaint saves and restores the cursor).
- **Text hard to read**: done in ticket 11 (Midnight Commander palette).
- **Year in the year separator**: done in ticket 11.
- **Input field background**: done in ticket 11 (light gray fields, cyan when focused).
- **Selected day colors**: done in ticket 11 (inactive panel: cyan text, no bar). Superseded by the second design round (see the spec).
- **Empty row between periods**: done in ticket 11.
- **Warning for 0h00m periods**: done in ticket 11.
- **Implied break as its own row**: done in ticket 11.
- **Period warning left of From**: done in ticket 11.
- **Checkboxes right of Project**: done in ticket 11.
- **Yellow selection color**: decided against in ticket 11: yellow is used for column headers.
- **Year in the left panel title**: done in ticket 11 (`Days: 2026`).
- **No padding in the right panel title**: done in ticket 07 (dialogs too).
- **To before From fails the check**: done in ticket 07.
- **No new period after an open last period**: done after ticket 04.
- **No new period after an empty last period**: done in ticket 04.
- **Ctrl+Del** reaches the application in Ptyxis (checked by the user after ticket 04).
- **Negative durations** (review of ticket 01): fixed in ticket 02.

## Rejected

- **Tab for switching panels** (user idea, 2026-11-15, after ticket 03): with ←/→ moving between fields, Tab could switch panels instead.
- **Repository history**: commit 73cad6f still mentions the employer in the README, and the prototype branch commit doesn't follow Conventional Commits.
