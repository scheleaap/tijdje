# Background work on threads with one event queue

Talking to Moco must not block the UI. Background work runs on plain `std::thread`s with blocking I/O, and the main loop takes everything from one event queue: key events from a reader thread, results from background jobs, and ticks for animations. External services sit behind synchronous ports (e.g. a Moco client trait), so tests use fakes. Heavy async use is unlikely, so an async runtime would add weight and spread `async` through the code for little gain.

## Considered Options

- tokio with `reqwest`: real cancellation by dropping futures and structured concurrency, but a large runtime dependency, and the main loop would need an async event stream or a bridge to sync code anyway.

## Consequences

- Cancellation is cooperative: an in-flight request runs until it completes or times out, and its result is ignored. Requests therefore need short timeouts.
- Switching to async later only touches the adapters behind the ports.
