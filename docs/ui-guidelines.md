# UI guidelines

## General

### Colors

The application uses a small set of color pairs, each with a fixed role. Colors are ANSI color names (with their number); the terminal theme sets the actual color.

| Role | Foreground | Background | Example |
|---|---|---|---|
| Base | white (7) | blue (4) | ![Base colors](ui-guidelines-resources/color-base.svg) |
| Heading | yellow (3) | blue (4) | ![Heading colors](ui-guidelines-resources/color-heading.svg) |
| Selection, focus | black (0) | cyan (6) | ![Selection, focus colors](ui-guidelines-resources/color-selection.svg) |
| Field | black (0) | white (7) | ![Field colors](ui-guidelines-resources/color-field.svg) |
| Ghost text | black (0), faint* | cyan (6) | ![Ghost text colors](ui-guidelines-resources/color-ghost-text.svg) |
| Error highlight | bright white (15) | red (1) | ![Error highlight colors](ui-guidelines-resources/color-error-highlight.svg) |
| Window | black (0) | white (7) | ![Window colors](ui-guidelines-resources/color-window.svg) |

\* Faint is the terminal's reduced-intensity text attribute (SGR 2).

### Padding

Content keeps a little distance from frames.

* Frames have 1 cell of horizontal padding inside.

### Main layout

The UI consists of screens and a function-key bar. Notifications can be shown on top.

**Screens**

* A screen fills all rows but the last.
* Exactly one screen is shown at a time.

**Function-key bar**

* The last row: ten slots, stretched evenly over the full width.
* Each slot shows the key number (bright white on black) and its label (selection colors).
* Each screen has a function key.

**Global notifications**

* A one-line message, centered on the third row from the bottom, in the selection colors, with 1 cell of base color on each side.
* Shown until the next key.

### Focus and keys

The keyboard drives the whole application.

* One window or screen is active: the top-most open window, otherwise the screen. Keys go to it.
* Within each window or screen, exactly one element has focus. Keys go to the focused element of the active one.
* Behind a window, the screen keeps showing its focused element.
* A key the focused element doesn't handle bubbles up to its container.
* A key combination triggers only on its exact modifiers: no more and no fewer. Exception: a typed character, without Ctrl or Alt, ignores Shift (case).
* Tab/Shift+Tab move focus through the focusable elements in screen order, wrapping around.
* Esc cancels or closes.
* Keys without a meaning in the current context are ignored. A key whose action can't be done right now may show a notification saying why.

### Text

* Text that doesn't fit is cut with `…`.

## Windows

A window shows content over the screen.

![A window with the title "Window" and its shadow](ui-guidelines-resources/window.svg)

**Parts**

* A single-line frame with the title centered in it.
* A black shadow, offset 2 columns and 1 row.

**Behavior**

* While a window is open, keys outside it are ignored.

### Dialogs

A dialog asks the user to confirm, choose or enter something.

![A "Remove bookmark" dialog with the Remove button selected](ui-guidelines-resources/dialog.svg)

![A "Rename file" dialog with an input field in edit mode](ui-guidelines-resources/dialog-with-input.svg)

**Parts**

* A window in the window colors, with the title in blue.
* A margin of 2 columns and 1 row around the frame.
* The message, wrapped.
* Optionally, other elements below the message: input fields, radio groups, tables.
* Buttons, centered below a blank line: the main action first, Cancel last. One button is the default.

**Button labels**

Button labels follow Material Design's guidelines for dialog button labels: each label says what happens when it is pressed, so the user can choose without re-reading the message.

* Good: `Save`, `Don't save`, `Today`.
* Avoid `Yes`, `No` and `OK`: they only make sense together with the question.

**Behavior**

Buttons:

* ←/→ move between buttons; Enter presses the selected one.
* A button's hotkey presses it. If several buttons share the hotkey, it moves the selection between them without pressing.
* Esc cancels, like the Cancel button: the dialog closes without acting.

Other elements:

* Tab/Shift+Tab move focus through the focusable elements (input fields, radio groups, tables and buttons) in screen order, wrapping around.
* Elements that can't act are skipped by Tab/Shift+Tab and ←/→: a table without rows, a disabled button. A disabled button's hotkey does nothing.
* A radio group is one Tab stop; ↑/↓ change its choice; Enter presses the default button.
* A table is one Tab stop; ↑/↓ move its selection; Enter acts on the selected row, as the dialog defines.

With input fields:

* All input fields have edit on focus.
* With an input field focused, Alt+hotkey presses a button, and Enter presses the default button.
* Without input fields, hotkeys work without Alt.

### Help window

A help window shows help for the application.

![A help window with two groups and a scroll hint in the bottom frame](ui-guidelines-resources/help-window.svg)

**Parts**

* A window in bright white on cyan, with the title and headings in yellow.
* When not all lines fit, the bottom frame shows how to scroll.

**Behavior**

* ↑/↓ scroll a line, PgUp/PgDn a page, Home/End to the top/bottom.
* Esc, F1 or a screen's function key closes it.

## Panels

A panel is a framed area of a screen with a title.

![A "Notes" panel with three lines of text](ui-guidelines-resources/panel.svg)

**Parts**

* A single-line frame in the base colors.
* A title in the frame, without highlight.
* 1 cell of padding on the left and right inside the frame. A panel may override this if that fits its design better.

## Tables

A table shows items in rows and columns.

![A table of books with column headers, a selected row and a highlighted row](ui-guidelines-resources/table.svg)

**Parts**

* Column headers in the heading color of the containing screen or window.
* Rows, one per item; at least 1 cell between columns.
* Optionally, a selection: then exactly one row is selected at all times.

**States** (per row)

| State | Colors |
|---|---|
| Normal | those of the containing screen or window (base on a screen, window in a dialog) |
| Selected (only in a table with a selection) | selection |
| Highlighted (error) | error highlight |

In a dialog, the selected row shows in the selection colors only while the table has focus; otherwise it looks like a normal row.

**Behavior**

* When not all rows fit, the table scrolls to keep the selected row in view; the column headers stay in place.

## Buttons

A button performs an action in a dialog.

**Parts**

* The label, with 1 cell of padding on both sides; 2 cells between buttons.
* One letter of the label is the hotkey, in blue: by default the first letter.

**States**

| State | Colors | Example |
|---|---|---|
| Normal | black on bright white | ![A normal "Cancel" button](ui-guidelines-resources/button-normal.svg) |
| Selected | selection | ![A selected "Save" button](ui-guidelines-resources/button-selected.svg) |
| Disabled | normal, with faint text and no blue hotkey | ![A disabled "Synchronize" button](ui-guidelines-resources/button-disabled.svg) |

A disabled button can't act: it is never selected, and its hotkey does nothing.

## Fields

### Input fields

An input field lets the user enter or change a short text, such as a time or a project name.

**Parts**

* A one-row box with the value. Text that doesn't fit is cut with `…`.

**States**

| State | Colors | Shows | Example |
|---|---|---|---|
| View mode, not focused | field | the value | ![A normal input field with its text cut with …](ui-guidelines-resources/input-field-normal.svg) |
| View mode, focused | selection | the value | ![A focused input field](ui-guidelines-resources/input-field-focused.svg) |
| Edit mode | selection | the active input around the cursor, without `…` | ![An input field in edit mode with the cursor](ui-guidelines-resources/input-field-editing.svg) |

**Behavior**

An input field:

* has focus or not
* is in *view mode* or in *edit mode*
* can have its view mode disabled by enabling the *edit on focus* property

In view mode, the field shows its value. In edit mode the user can change the *active input* and the value only changes if the active input is *accepted*.

Without focus, an input field is always in view mode.

*With edit on focus*

* Getting focus starts edit mode with the value as the active input, and the cursor at the end.
* Keys work as in edit mode below, except:
  * Enter and Esc bubble up to the containing window or screen.
* Losing focus accepts the active input. If it's invalid, the container decides what happens.

*Without edit on focus*

In view mode, with focus:

* Enter starts edit mode with the value as the active input, cursor at the end.
* Typing starts edit mode with the typed character as the active input.
* Del clears the value.
* Ctrl+C copies the value; Ctrl+V replaces the value with the clipboard text.

In edit mode:

* Enter accepts the active input. If it's invalid, the field stays in edit mode and shows a notification.
* Esc rejects the active input; the value stays as it was.
* Tab/Shift+Tab accept the active input and move focus.
* Shell-like editing keys:
  * ←/→: move the cursor
  * Home/Ctrl+A, End/Ctrl+E: start/end
  * Ctrl+←/→: previous/next word
  * Backspace/Del: delete a character
  * Ctrl+Backspace/Ctrl+W: delete the previous word
  * Ctrl+U/Ctrl+K: delete to the start/end
* Ctrl+C copies the active input.

#### Time input fields

A time input field takes a time of day.

![Time input fields, left to right: normal, editing](ui-guidelines-resources/time-input-fields.svg)

* Edit mode accepts digits only, at most 4.
* Paste accepts `HHMM`, `HH:MM` and `H:MM`.

#### Input fields with autosuggest

An input field with autosuggest suggests a value that was used before.

![An input field in edit mode with "Lon" typed and "don" suggested as ghost text](ui-guidelines-resources/input-fields-with-autosuggest.svg)

* In edit mode, the suggestion shows as ghost text after the active input, only while the cursor is at the end and after a change.
* → fills in the suggestion and stays in edit mode.
* Tab/Shift+Tab and Ctrl+Enter take the suggestion, accept and move on.
* Enter accepts only the typed text.

### Checkboxes

A checkbox lets the user switch an option on or off.

**Parts**

* A box showing ✓ when checked.

**States**

| State | Colors | Example |
|---|---|---|
| Normal | field | ![Two normal checkboxes: unchecked and checked](ui-guidelines-resources/checkbox-normal.svg) |
| Focused | selection | ![A focused, checked checkbox](ui-guidelines-resources/checkbox-focused.svg) |

**Behavior**

* Enter toggles.
* Del unchecks.
* Typing does nothing.

### Radio buttons

A radio group lets the user choose exactly one of a few options.

**Parts**

* One radio button per row: `(•)` if chosen, `( )` if not, then the label.
* One letter of each label is its hotkey, in blue.

**States**

| State | Colors | Example |
|---|---|---|
| Group not focused | all radio buttons in the window colors | ![A radio group without focus, "Selected week" chosen](ui-guidelines-resources/radio-group-normal.svg) |
| Group focused | the chosen radio button in the selection colors, the others in the window colors | ![A focused radio group, "Selected week" chosen and highlighted](ui-guidelines-resources/radio-group-focused.svg) |

**Behavior**

* The group is one Tab stop.
* ↑/↓ choose the option above/below, stopping at the first and the last.
* A radio button's hotkey chooses it, also while the group has no focus.
