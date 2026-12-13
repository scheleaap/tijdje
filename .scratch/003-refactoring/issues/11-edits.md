# 11: Deepen undo/redo into Edits

**What to build:** `History` becomes `Edits`: it runs an edit on the day as shown, records it if something changed, and restores days on undo and redo. `App` only marks the day as changed, moves the focus or shows "nothing to undo". The shown-empty-period rule moves from `App` into `Edits` for now (ticket 14 moves it into the domain). See `design-notes.md` in the spec directory, section 2.2 A3, for the proposed interface; adjust it where the code says otherwise.

**Blocked by:** 10

**Status:** done

- [x] Recording, comparing and restoring edits live in `Edits`, not in `App`
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change
