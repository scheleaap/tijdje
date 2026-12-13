# 24: Rename OpenTimesheet to Document

**What to build:** `OpenTimesheet` becomes `Document`: the contents of the open file plus what happened to them in this session (undo/redo history, changed days, unsaved changes). "Open" didn't distinguish it from `Timesheet`, and projects will later live in the same file, so a name tied to the timesheet would become inaccurate. The glossary gets an entry for **Document** that explains how it differs from **Timesheet**.

Glossary wording agreed with the maintainer:

- **Timesheet**: all recorded days, each with its periods, day note and regular expected working time. The complete time-tracking record, regardless of how it's stored or edited.
- **Document**: the contents of the open file (the timesheet, and later the projects next to it) plus what happened to them in this session: undo/redo history, changed days and unsaved changes.

**Blocked by:** 23

**Status:** done

- [x] `OpenTimesheet` is renamed to `Document` everywhere, including its module, variables, fields and doc comments
- [x] `GLOSSARY.md` has a **Document** entry, distinguishing it from **Timesheet** (add a **Timesheet** entry too; the glossary has none yet)
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass; `mise run lint` passes
