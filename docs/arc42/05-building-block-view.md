# 5. Building Block View

<!-- Detail level: ESSENTIAL -->

This section describes the static decomposition of the system into building blocks, as currently implemented.

## Overview

Tijdje is a single Rust program. Its core is a pure domain with no I/O; everything that touches the outside world (the terminal, the timesheet file, the clipboard and the clock) sits at the edges, behind adapters that are injected so tests can replace them with fakes.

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
    end
    user -- "IF-01" --> entry
    entry --> app & terminal & store & adapters
    app --> domain & store & adapters
    store --> domain
```

### Contained Building Blocks

| Name | Responsibility | Interfaces |
|------|----------------|------------|
| Entry point | Parses the command line, wires the parts together and runs the event loop: reads keys and draws frames | IF-01 |
| App | Holds the interactive state, handles keys and draws the screens | — |
| Domain | Pure timesheet rules, without I/O | — |
| Store | Loads and saves the timesheet file | — |
| Terminal | Sets up and restores the terminal and draws wide symbols reliably | — |
| System adapters | Give access to the system clipboard and clock | — |

### Decomposition Rationale

The domain is kept free of I/O so its rules can be tested directly. I/O is split by what it touches, and each adapter is injected so the App can be tested with fakes.

---

### Entry point — Black-box

**Purpose:** Starts the application. It handles `--help` and `--version`, checks that the terminal supports the Kitty keyboard protocol, opens the timesheet and runs the event loop: draw a frame, wait for a key (or a minute, to notice a new day) and pass it to the App, until the App says to quit.

| ID | Description | Type | Technology |
|----|-------------|------|------------|
| IF-01 | The user's command line and key presses; the drawn screens | Provided | Command line, terminal (crossterm) |
| — | Opening the timesheet, handling keys and drawing the screens | Required | Rust functions |
| — | Terminal setup, restore and drawing | Required | Rust functions |
| — | The real file system, clipboard and clock | Required | Rust types |

**Source location:** `src/main.rs`, `src/cli.rs`

### App — Black-box

**Purpose:** The interactive application: the selected day, focus, fields being edited, dialogs, the Help window and undo/redo history. It turns key presses into changes to the timesheet, saves through the Store, and draws the current state.

| ID | Description | Type | Technology |
|----|-------------|------|------------|
| — | Opening the timesheet, handling keys and drawing the screens | Provided | Rust functions |
| — | Timesheet model and rules | Required | Domain |
| — | Loading and saving the timesheet (`FileSystem`, injectable) | Required | Rust functions, trait |
| — | Clipboard and today's date (`Clipboard`, `Clock`, injectable) | Required | Rust traits |

**Source location:** `src/app/`, `src/words.rs`

### Domain — Black-box

**Purpose:** The timesheet model and its rules: days, periods and their types, times and durations, worked time and balances, consistency checks, and weekday navigation and date formatting.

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

**Source location:** `src/store.rs`

### Terminal — Black-box

**Purpose:** Checks for and enables the Kitty keyboard protocol, restores the terminal on exit and on a panic (ADR-0003), and draws wide symbols such as emoji so they look right in every supported terminal (ADR-0001).

| ID | Description | Type | Technology |
|----|-------------|------|------------|
| — | Terminal setup, restore and drawing | Provided | Rust functions |

**Source location:** `src/terminal.rs`, `src/wide_symbols.rs`

### System adapters — Black-box

**Purpose:** Give the App access to the system clipboard and to today's date, injected so tests can use fakes.

| ID | Description | Type | Technology |
|----|-------------|------|------------|
| — | Clipboard access (`Clipboard`, injectable) | Provided | Rust trait (arboard) |
| — | Today's date (`Clock`, injectable) | Provided | Rust trait |

**Source location:** `src/clipboard.rs`, `src/clock.rs`
