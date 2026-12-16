# 10: Split Document into Session and Document

**What to build:** Refactor (no behavior change) to match the glossary: **Document** is the contents of the timesheet file (the timesheet, later the projects): what is saved and loaded. **Session** is what happened to the document since it was opened: undo/redo history, changed days and unsaved changes. Today one type, `Document`, holds both.

**Blocked by:** None (can start immediately).

**Status:** ready-for-agent

- [ ] A `Document` type holds only what is saved and loaded (the timesheet)
- [ ] A `Session` type holds the document plus undo/redo history, changed days and unsaved changes; the App holds a `Session`
- [ ] Names in code, docs and comments follow the glossary (Document, Session)
- [ ] All existing tests pass; `mise run lint` passes
- [ ] arc42 Section 5 (App's purpose) is updated if it mentions the document or undo history
