# 36: Gather the period type definitions

**What to build:** A refactor without behavior change: everything that defines a period type lives in one table per layer, so adding a type is one entry instead of ~9 scattered edits.

**Blocked by:** none

**Status:** ready-for-agent

- [ ] The per-type facts are gathered: in the domain, the stored name (`type:` value) and whether it is an absence; in the app, the checkbox field and its place in the field order, the Alt key, the emoji and the column header
- [ ] Each layer has at most one place that lists the period types; the scattered matches (`Field::ALL`, `Field::CHECKBOXES`, `Field::period_type`, the Alt-key mapping, the emoji, the field geometry, the field text, `PERIOD_TYPE_NAMES`, the absence) derive from it
- [ ] No behavior change: the existing tests pass without changes to what they assert
- [ ] A short note in the code, at the table, says what adding a period type takes

Spec: `.scratch/time-tracking/spec.md`
