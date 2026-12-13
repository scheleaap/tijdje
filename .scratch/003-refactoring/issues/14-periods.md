# 14: Split Periods out of Day

**What to build:** A new domain type `Periods` owns the period list and all its editing in screen order (add, set From/To with chained times, set project and notes, switch extent, toggle period type, remove), tidying, and implied breaks. Others can read it but only change it through these operations. `Day` keeps what needs the expected working time (durations, balances, work until) and the day-level judgements, and gains `edit_as_shown`, which takes over the shown-empty-period rule from `Edits`. The private time-ordered view takes over the period warnings. No `DayTotals` type. See `design-notes.md` in the spec directory, section 1.3 and 1.4 and risk R4, for the proposed interface; adjust it where the code says otherwise.

**Blocked by:** 13

**Status:** done

- [x] `Periods` is a public domain type; `Day` has about 15 methods instead of 24
- [x] A predicate on `Periods` doesn't reuse the name `is_empty` with a different meaning than `Day::is_empty`
- [x] The app writes accepted values and edits through `Periods` operations instead of changing periods directly
- [x] Every source file is at or below 300 lines; `mise run lint` passes; debtmap reports no CRITICAL, HIGH or MEDIUM items (if not: stop and ask the maintainer)
  - Not met: `src/app/mod.rs` is 640 lines, so the file length step of `mise run lint` still fails. Per the stop-and-ask rule it wasn't split shallowly; the maintainer decides. debtmap reports only LOW items.
- [x] Exception to the shared criterion below: test call lines and struct literals may change (e.g. `day.periods.add()`), expected values may not
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change

The stop-and-ask above was triggered and resolved with the maintainer: tickets 15–25 split `App` further (tracking screen, `Document`, screen-owned dialogs), and the limit was raised to 400 lines after ticket 22. Every file is now at or below 400 lines, `mise run lint` passes and debtmap reports only LOW items.
