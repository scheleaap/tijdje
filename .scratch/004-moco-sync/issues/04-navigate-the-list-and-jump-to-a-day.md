# 04: Navigate the list and jump to a day

**What to build:** The table of sync differences can be focused and navigated, and Enter on a day row closes the dialog and selects that day.

**Blocked by:** 03

**Status:** done

- [x] Tab/Shift+Tab include the table only when it has day rows
- [x] ↑/↓ move the selection; the table scrolls to keep it in view, with the headers in place
- [x] The selected row shows in the selection colors only while the table has focus
- [x] Enter on a day row closes the dialog without syncing and selects that day in the day list
- [x] App tests cover the above

## Comments

- 2026-12-15: If a range change (d/w/m) empties the table while it has focus, focus must move to the radio group, not to the first enabled button. To be fixed in the code-review round.
