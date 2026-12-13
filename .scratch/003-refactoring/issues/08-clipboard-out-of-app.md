# 08: Pull the clipboard out of App

**What to build:** Copying and pasting a field's text becomes its own part instead of being mixed into `App`'s key handling.

**Blocked by:** 07

**Status:** done

- [x] Clipboard copy and paste live in their own part
- [x] `app_clipboard` tests pass unchanged
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
