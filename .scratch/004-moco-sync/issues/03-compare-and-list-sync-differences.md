# 03: Compare and list sync differences

**What to build:** When the dialog opens, and whenever the sync range changes, the app compares Tijdje's worked time on project "Otto" with Moco's booked time per day of the sync range and lists the sync differences. It talks to Moco through a new, request-only `Moco` port (results come back through `App::handle_event`); this ticket uses a fake in tests only.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Domain: the sync range (selected day; Mon–Fri of the selected week; weekdays of the selected month), relative to the day selected in the day list, future days included
- [ ] Domain: worked time on a project counts work periods whose project equals "Otto" after trimming, ignoring case; uses the in-memory timesheet, unsaved changes included
- [ ] Domain: a sync difference is a day whose worked time on the project differs from its booked time in whole minutes; days with a consistency failure or an open period are excluded, with the reason
- [ ] "Otto", project 949153338 and task 38277351 are hard-coded constants
- [ ] The `Moco` port: fetch the booked activities (ID, date, duration) for a date range, tagged with a request ID; it returns immediately
- [ ] While comparing, the table shows a spinner and "Comparing with Moco…", without headers; the spinner animates
- [ ] Results show one row per sync difference (padded Dutch date, Tijdje, Moco) below the headers "Day │ Tijdje │ Moco"; excluded days show their reason in place of the times
- [ ] Without differences, the table shows "No differences" without headers, and Synchronize stays disabled
- [ ] With at least one sync difference, Synchronize is enabled
- [ ] A range change disables Synchronize and starts a new comparison; results of the earlier one are ignored
- [ ] Domain tests for the range, worked time on a project and sync differences; app tests with a fake `Moco`
