# 19: Global keys separate from tracking keys

**What to build:** Keys that apply regardless of the screen (save, quit, undo, redo and the like) get their own `GlobalKey` table, split out of `TrackingKey`. First add a test that Ctrl+Alt+S on a period still marks it as sick rather than saving. See `design-notes-2.md` in the spec directory, section 2 and risk R8; adjust where the code says otherwise.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] `GlobalKey` is separate from `TrackingKey`
- [x] A test proves Ctrl+Alt+S on a period still toggles sick
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] No shallow split: no extra `impl App` files, and no function or context that needs nearly all of `App`'s fields
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change
