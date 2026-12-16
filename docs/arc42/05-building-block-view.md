# 5. Building Block View

<!-- Detail level: ESSENTIAL -->

This section describes the static decomposition of the system into building blocks, as currently implemented.

## Overview

Tijdje is a single Rust program. Its core is a pure domain with no I/O; everything that touches the outside world (the terminal, the timesheet file, the clipboard, the clock and Moco) sits at the edges. The App defines the ports it needs (`Clock`, `Clipboard`, `Moco`); adapters implement them and are injected by the Entry point, the composition root, so tests can replace them with fakes.

## 5.1 Whitebox Overall System

### Structure Diagram

```mermaid
flowchart LR
    user(["User"])
    subgraph tijdje["Tijdje"]
        entry["Entry point"]
        app["App"]
        domain["Domain"]
        store["Store"]
        terminal["Terminal"]
        adapters["System adapters"]
        events["Event queue"]
        moco["Moco client"]
    end
    mocoext(["Moco"])
    user -- "IF-01" --> entry
    entry --> app & terminal & store & adapters & events & moco
    app --> domain & store
    store --> domain
    adapters --> app
    moco --> app & domain & events
    moco -- "IF-02" --> mocoext
```

### Contained Building Blocks

| Name | Responsibility | Interfaces |
|------|----------------|------------|
| Entry point | The composition root: parses the command line, builds the adapters, injects them into the App and runs the event loop | IF-01 |
| App | Holds the interactive state, handles events and draws the screens; defines the ports it needs | — |
| Domain | Pure timesheet rules, without I/O | — |
| Store | Loads and saves the timesheet file | — |
| Terminal | Sets up and restores the terminal and draws wide symbols reliably | — |
| System adapters | Implement the App's clipboard and clock ports | — |
| Event queue | Delivers events and ticks to the event loop, one at a time; knows nothing about their content | — |
| Moco client | Implements the App's Moco port: reads and writes the user's Moco activities in the background | IF-02 |

### Decomposition Rationale

The domain is kept free of I/O so its rules can be tested directly. I/O is split by what it touches. Adapters depend on the App's ports, never the other way around, so the App can be tested with fakes and the dependencies have no cycles; only the Entry point knows the concrete adapters. Background work runs on threads and reports back through the event queue, so the App stays single-threaded (ADR-0004). The Store still defines its own `FileSystem` trait, from before this pattern.

---

### Entry point — Black-box

**Purpose:** Starts the application and is its composition root: the only block that knows the concrete adapters. It handles `--help` and `--version`, reads the Moco credentials from the config file (`$XDG_CONFIG_HOME/tijdje/config.yaml`; it refuses to start when the file can't be read or parsed, or is accessible by others), checks that the terminal supports the Kitty keyboard protocol, opens the timesheet, builds the adapters (file system, clipboard, clock, and the Moco client when the config file has its credentials) and injects them into the App, and runs the event loop: draw a frame, take the next event from the event queue (a key, a tick or a Moco result) and pass it to the App, until the App says to quit. Ticks come every minute, to notice a new day, or faster while the App animates a spinner.

| ID | Description | Type | Technology |
|----|-------------|------|------------|
| IF-01 | The user's command line and key presses; the drawn screens | Provided | Command line, terminal (crossterm) |
| — | Opening the timesheet, handling keys and drawing the screens | Required | Rust functions |
| — | Terminal setup, restore and drawing | Required | Rust functions |
| — | The real file system, clipboard and clock | Required | Rust types |
| — | The config file with the Moco credentials | Required | YAML file |
| — | Events to handle | Required | Event queue |
| — | The Moco client | Required | Rust types |

**Source location:** `src/main.rs`, `src/cli.rs`, `src/config.rs`

### App — Black-box

**Purpose:** The interactive application: the selected day, focus, fields being edited, dialogs, the Help window and the session (the document, the timesheet, with its undo/redo history, changed days and unsaved changes). It turns key presses into changes to the document, saves through the Store, runs the Moco sync (a sync controller that owns the Sync dialog, the `Moco` port and its requests), and draws the current state. It defines the events it handles (`AppEvent`) and its ports.

| ID | Description | Type | Technology |
|----|-------------|------|------------|
| — | Opening the timesheet, handling events and drawing the screens | Provided | Rust functions |
| — | Events it handles (`AppEvent`) | Provided | Rust types |
| — | Ports: reading and writing Moco activities (`Moco`), clipboard (`Clipboard`), today's date (`Clock`) | Provided (implemented by adapters, injected) | Rust traits |
| — | Timesheet model and rules | Required | Domain |
| — | Loading and saving the timesheet (`FileSystem`, injectable) | Required | Store |

**Source location:** `src/app/`, `src/words.rs`

### Domain — Black-box

**Purpose:** The timesheet model and its rules: days, periods and their types, times and durations, worked time and balances, consistency checks, weekday navigation and date formatting, and the Moco sync rules: sync ranges, sync differences and how to reconcile a day's booked time.

| ID | Description | Type | Technology |
|----|-------------|------|------------|
| — | Timesheet model and rules | Provided | Rust types, functions |

**Source location:** `src/domain/`

### Store — Black-box

**Purpose:** Loads the timesheet from its YAML file and saves it back. It detects changes made outside the application, can keep a `.bak` of the replaced file, and checks the file's schema version.

| ID | Description | Type | Technology |
|----|-------------|------|------------|
| — | Loading and saving the timesheet | Provided | Rust functions |
| — | File access (`FileSystem`, injectable) | Provided | Rust trait |
| — | Timesheet model | Required | Domain |

**Source location:** `src/store/`

### Terminal — Black-box

**Purpose:** Checks for and enables the Kitty keyboard protocol, restores the terminal on exit and on a panic (ADR-0003), and draws wide symbols such as emoji so they look right in every supported terminal (ADR-0001).

| ID | Description | Type | Technology |
|----|-------------|------|------------|
| — | Terminal setup, restore and drawing | Provided | Rust functions |

**Source location:** `src/terminal.rs`, `src/wide_symbols.rs`

### System adapters — Black-box

**Purpose:** Implement the App's `Clipboard` and `Clock` ports with the system clipboard and clock.

| ID | Description | Type | Technology |
|----|-------------|------|------------|
| — | The App's `Clipboard` and `Clock` ports | Required (implemented) | Rust traits, arboard |

**Source location:** `src/clipboard.rs`, `src/clock.rs`

### Event queue — Black-box

**Purpose:** The single source of events for the event loop (ADR-0004). It is generic over the event type and depends on no other block. A reader thread sends terminal events, converted by a function the Entry point passes in; background work such as the Moco client sends its results through a sender; ticks come at the rate the loop asks for.

| ID | Description | Type | Technology |
|----|-------------|------|------------|
| — | Events and ticks, one at a time; a sender for background work | Provided | Rust generics, std threads and channels |

**Source location:** `src/events.rs`

### Moco client — Black-box

**Purpose:** Implements the App's `Moco` port: fetches the user's booked activities on the synced task for a date range, and applies one day's creates, updates and deletes. Each request runs on its own thread with a blocking HTTP client and a short timeout, and its result goes back through the event queue, tagged with the request's ID.

| ID | Description | Type | Technology |
|----|-------------|------|------------|
| IF-02 | Moco's activities API | Required | HTTPS, JSON (ureq) |
| — | The App's `Moco` port and its events | Required (implemented) | Rust trait, App |
| — | Sending results of requests | Required | Event queue |
| — | Sync ranges, booked activities and writes | Required | Domain |

**Source location:** `src/moco.rs`, `src/moco/`
