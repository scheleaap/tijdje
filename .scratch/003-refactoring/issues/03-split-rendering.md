# 03: Split rendering per screen part

**What to build:** Rendering becomes a module with one submodule per screen part: the day list, the period panel, dialogs and notifications, help and function keys, and shared styles and layout constants.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] One submodule per screen part listed above
- [x] Every resulting rendering file is at or below 300 lines
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
