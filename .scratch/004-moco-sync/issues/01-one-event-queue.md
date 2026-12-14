# 01: One event queue for the main loop

**What to build:** Prefactor for the Moco sync (ADR-0004). The main loop takes everything from one event queue instead of polling the terminal: key events from a reader thread, clock ticks (replacing the current clock check interval), and, from later tickets, background job results. `App` gets a public `handle_event` that accepts these events; `handle_key` stays for tests and is used by it. The app behaves exactly as before.

**Blocked by:** None (can start immediately).

**Status:** ready-for-agent

- [ ] Key events reach `App` through the event queue, read on a separate thread
- [ ] Clock ticks arrive as events and keep today's date current, as the clock check does now
- [ ] `App::handle_event` is public and handles key and tick events
- [ ] Ticks can be made faster while a background job runs (needed for spinners), and slow otherwise
- [ ] All existing tests pass unchanged; `mise run lint` passes
- [ ] Quitting still restores the terminal, also when the reader thread is blocked waiting for input
