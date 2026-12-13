# 13: Explicit keyboard mode for key dispatch

**What to build:** An explicit mode says who has the keyboard. The open dialog, go-to-date and help become one `Overlay` enum instead of three optional fields; together with the `FieldEditor` and the tracking view, that is the mode. Each mode has its own key handler, and key tables in the `keys` module map keys to intents. The dispatcher only picks the handler; the steps that run before and after every key (refreshing today, clearing the notification and highlights, fitting the focus) stay in the dispatcher. See `design-notes.md` in the spec directory, section 2.2 A5 and section 4 (R2, R3, R7), for the proposed interface; adjust it where the code says otherwise.

**Blocked by:** 12

**Status:** done

- [x] Key dispatch picks a handler by mode instead of a chain of checks
- [x] Dialog, go-to-date and help are one `Overlay` value
- [x] Keys that work across modes keep today's per-mode differences (e.g. Ctrl+Q/Z/Y/S are ignored while editing; F1/F2/Esc close help)
- [x] debtmap no longer reports key dispatch as CRITICAL
- [x] If `src/app/mod.rs` is still over 300 lines or debtmap still reports MEDIUM or worse: stop and ask the maintainer; don't split shallowly
  - Triggered: `src/app/mod.rs` is 639 lines after this ticket (debtmap: all LOW). Not split further; for the maintainer to decide.
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
- [x] Report `src/app/mod.rs` line count and debtmap's findings after the change

The stop-and-ask above was triggered and resolved with the maintainer: tickets 15–25 split `App` further (tracking screen, `Document`, screen-owned dialogs), and the limit was raised to 400 lines after ticket 22. Every file is now at or below 400 lines, `mise run lint` passes and debtmap reports only LOW items.
