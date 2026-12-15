# 07: Synchronize

**What to build:** Synchronize makes Moco's booked time match Tijdje's worked time for every sync difference in the list, without comparing again first, showing progress per day. Days are written one at a time through the `Moco` port; this ticket uses a fake in tests only.

**Blocked by:** 03

**Status:** done

- [x] Domain: the reconcile rule. Target 0 → delete every activity; no activities → create one with the target duration and no description; otherwise update the first activity's duration (description untouched) and delete the others
- [x] The `Moco` port: apply one day's writes, tagged with a request ID; it returns immediately
- [x] During the sync, each row shows a spinner while its day is written, then ✓, or ✗ with the message; excluded days are not written
- [x] A refused day (e.g. 422) gets ✗ and is not retried; the sync continues with the next day
- [x] During the sync, the radio group, Synchronize and Enter on the table are locked
- [x] Esc or Cancel during the sync stops after the current day; the dialog stays open until that day shows its ✓ or ✗, then offers Close
- [x] When the sync ends, Cancel becomes **C**lose; no new comparison runs
- [x] Domain tests for the reconcile rule; app tests with a fake `Moco`

## Comments

- 2026-12-15: Esc/Cancel during the sync must not close the dialog right away (Q43). The dialog stays open until the current day's write finishes, shows its ✓/✗, writes no further days, and then offers Close. Resolved in the code-review round.
