## Agent skills

### Issue tracker

Issues live as local markdown files under `.scratch/<feature>/`. See `docs/agents/issue-tracker.md`.

### Domain docs

Single-context: one `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.

### Architecture docs

The architecture is documented in arc42 in `docs/arc42/`. If the architecture changes, update it. The documentation is descriptive, not prescriptive: it describes the application as it currently is, unless a passage explicitly states intent.

## Workflow

### Merging a ticket

Squash-merge each ticket into one commit on `main`, keeping history linear:

- Subject: the ticket's main change as a Conventional Commit, ending with `(<spec slug> #<ticket number>)`, e.g. `feat: Add the free period type (time-tracking #29)`. The spec slug is the `.scratch/<feature-slug>/` directory name.
- Body: the main parts of the change.
- Contents: everything for the ticket, including tests, review fixes, spec updates and marking the ticket done.

Ticket branches may keep small commits; they exist for the reviews.
