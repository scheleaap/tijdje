# 09: Pull key classification into a keys module

**What to build:** The key classification types that now live in the app module by accident (modifiers, the Alt period definitions, the one-line helper) move into their own `keys` module. Other app parts already use them. See `design-notes.md` in the spec directory, section 2.2 A1, for the proposed interface; adjust it where the code says otherwise.

**Blocked by:** 08

**Status:** done

- [x] Key classification lives in its own module, testable without `App`
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change
