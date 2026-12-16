# 13: Larger dialog, spread columns, and compare again after a sync

**What to build:** The Sync dialog is about 50% wider and taller, its table columns fill the frame's width, and after a completed sync the range can be chosen again to compare again (spec User Stories 31 and 45a; decisions Q66–Q69).

**Blocked by:** None (can start immediately).

**Status:** ready-for-agent

- [ ] The dialog is about 50% wider (54 → about 80 cells) and the table about 50% taller (about 8–9 rows); both still shrink to fit a small terminal
- [ ] Table columns: Day fixed (9) on the left; a fixed status column at the right edge for the spinner, ✓ or ✗; Tijdje and Moco share the rest evenly, values and their headers right-aligned; an excluded day's reason spans both time columns
- [ ] After a completed sync, the radio group and d/w/m are unlocked; choosing a range, also the one already chosen, starts a new comparison, and Close turns back into Cancel
- [ ] Until then, the ✓/✗ rows stay visible
- [ ] Choosing the same range before or during a sync still does nothing, as now
- [ ] App tests cover the above; `cargo test` and `mise run lint` pass
