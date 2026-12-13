# 21: Copy and paste in FieldEditor

**What to build:** Copying and pasting a field moves into `FieldEditor`, which takes the clipboard as a parameter. See `design-notes-2.md` in the spec directory, section 1.5; adjust where the code says otherwise.

**Blocked by:** 15

**Status:** done

- [x] `App` no longer contains the copy and paste logic
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] No shallow split: no extra `impl App` files, and no function or context that needs nearly all of `App`'s fields
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change (mod.rs 593 lines; debtmap: 4 LOW findings, total score 52)
