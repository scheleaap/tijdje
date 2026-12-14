# 07: Synchronize

**What to build:** Synchronize makes Moco's booked time match Tijdje's worked time for every sync difference in the list, without comparing again first, showing progress per day. Days are written one at a time through the `Moco` port; this ticket uses a fake in tests only.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] Domain: the reconcile rule. Target 0 → delete every activity; no activities → create one with the target duration and no description; otherwise update the first activity's duration (description untouched) and delete the others
- [ ] The `Moco` port: apply one day's writes, tagged with a request ID; it returns immediately
- [ ] During the sync, each row shows a spinner while its day is written, then ✓, or ✗ with the message; excluded days are not written
- [ ] A refused day (e.g. 422) gets ✗ and is not retried; the sync continues with the next day
- [ ] During the sync, the radio group, Synchronize and Enter on the table are locked
- [ ] Esc or Cancel during the sync stops after the current day; results that arrive after that are ignored
- [ ] When the sync ends, Cancel becomes **C**lose; no new comparison runs
- [ ] Domain tests for the reconcile rule; app tests with a fake `Moco`
