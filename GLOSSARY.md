# Time tracking

Recording the working time of a consultant, per weekday, assigned to projects.

## Language

**Timesheet**:
All recorded days, each with its periods, day note and regular expected working time. The complete time-tracking record, regardless of how it's stored or edited.

**Document**:
The contents of the timesheet file: the timesheet and, later, the projects. What is saved and loaded.

**Session**:
What happened to the document since it was opened: undo/redo history, changed days and unsaved changes.

**Day**:
A weekday (Monday–Friday) for which periods can be recorded.

**Period**:
A span of a day, from a start time to an end time or as a part of day. A work period needs a project; a non-working period has none.
_Avoid_: Entry, block, slot

**Part of day**:
A period's extent given as a share of the regular expected working time instead of times: full day, 1st half or 2nd half.

**Day note**:
A remark attached to a day as a whole.

**Project**:
The work a period is attributed to, e.g. a customer engagement or internal work.

**Project suggestion**:
The earlier project shown as dimmed ghost text while a project is typed; → takes it and keeps editing, Tab/Shift+Tab, Ctrl+Enter and Ctrl+Shift+Enter take it, accept and move on.

**Empty period**:
A period without any values: no start or end time, no part of day, no project or notes, and not marked as a non-working period.

**Open period**:
A from–to period whose end time is not yet known, because it is still running. A part-of-day period is never open.

**Work period**:
A period during which the consultant works on a project.

**Non-working period**:
A period that is a break, free period, vacation period, sick period or holiday period.

**Free period**:
A non-working period in which the consultant works less on purpose, using overtime; it is not an absence.

**Break**:
A non-working period that is not worked and does not reduce the actual expected working time.

**Implied break**:
A gap between two consecutive from–to periods on the same day.

**Vacation period**:
A period during which the consultant is on vacation.

**Sick period**:
A period during which the consultant is sick.

**Holiday period**:
A period that falls on a public holiday.

**Unusual time**:
A period that starts before 06:00 or ends after 20:00.

**Absence**:
A vacation, sick or holiday period: a non-working period that reduces the actual expected working time.

**Regular expected working time**:
The time the consultant is expected to work on a day without vacation, sick or holiday periods.
_Avoid_: Expected working time (without "regular" or "actual")

**Actual expected working time**:
A day's regular expected working time minus the duration of its vacation, sick and holiday periods.
_Avoid_: Expected working time (without "regular" or "actual")

**Worked time**:
The total duration of a day's work periods.
_Avoid_: Worked hours

**Day balance**:
A day's worked time minus its actual expected working time.

**Total balance**:
The sum of all day balances from the first recorded day up to and including a given day.

**Chained times**:
Changing a period's end time also changes the start time of the next from–to period on screen, if that was equal to the old end time.

**Consistency check**:
The rules a day's periods must follow, e.g. no overlaps and From before To.

**Period warning**:
The ❗ indicator for a period that is allowed but likely a mistake: an unusual time or a needless split from the previous period.

**Consistency failure**:
A violation of the consistency check, shown as ⚠️.

**Day warning**:
The ⚠️ indicator in the day list for a day with a consistency failure or an empty past weekday.

**Day indicator**:
The one symbol per day in the day list: the day warning, else the **absence indicator**, else 🆓 if the day has a **free period**, else nothing.

**Absence indicator**:
The emoji for a day's absence in the day list: 🤒 > 🏖️ > 🎄, at most one per day; free periods have none.

**Field**:
Anything in the right panel that can have focus: an input field, a checkbox or the part-of-day field.

**Input field**:
A field you type a value into, e.g. From, Project or the day note.

**Active input**:
Text typed into an input field that has not yet been accepted or rejected.

**Bottom line**:
The last line of the right panel, showing the selected day's worked time against its actual expected working time and the time to work until.

**Work until**:
The time until which to work on a day to reach 8h worked, given its periods as they are, including the missing break time.

**Missing break time**:
The part of the 1h minimum break not yet taken on a day as explicit or implied breaks; free periods don't count.

**Global notification**:
A short message centered over the screen, shown until the next key press.

**Dialog**:
A window that asks for a decision or input, with buttons, e.g. Delete period, Quit, File changed, Consistency or Go to date. Global notifications and the Help window are not dialogs.
_Avoid_: Popup

**Moco sync**:
Making the time booked in Moco for a project match Tijdje's worked time on that project, per day in a sync range, by creating, updating or deleting Moco activities; Tijdje is the source of truth.

**Booked time**:
The total duration of a day's Moco activities on a project's task.

**Sync range**:
The days a Moco sync covers: the selected day, or the weekdays of the selected week or selected month.

**Sync difference**:
A day in the sync range whose worked time on a project differs from its booked time.
