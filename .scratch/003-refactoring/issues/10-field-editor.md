# 10: Pull the active input into a FieldEditor

**What to build:** A `FieldEditor` owns the active input: starting to edit, handling editing keys, project suggestion, parsing an accepted value (including the invalid-time message), and the active-input half of copy and paste. It returns an outcome (still editing, rejected, accepted with a value and what to do next, or invalid with a message); `App` writes the accepted value into the day and moves the focus. See `design-notes.md` in the spec directory, section 2.2 A2, for the proposed interface; adjust it where the code says otherwise.

**Blocked by:** 09

**Status:** done

- [x] The active input is no longer an `App` field
- [x] An invalid time keeps the active input and shows the message, as before
- [x] A failed paste keeps the previous input, as before
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change
