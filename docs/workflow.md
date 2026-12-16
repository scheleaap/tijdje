# Development workflow

## General

### Commits

Use [Conventional Commits](https://www.conventionalcommits.org/).
The description should start with a capital: `feat: Add the free period type`.

### Branches

* All changes must go through a feature branch: `feature/<slug>`.
* Feature branches must be merged into `main` by squash merge only. The squash commit body must include the main parts of the change.
* Feature branches can have as many commits as desired.
* Exception: some changes (e.g. docs, CI/CD) may be committed directly on `main`.

### Linting

Run `mise run lint` to run linting checks.

The file length check (at most 400 lines per file in `src/`) is a signal to refactor, not a target. When a file comes near the limit, refactor it, for example by splitting it by responsibility into deeper modules. Don't trim or shuffle lines to get just under 400.

<!-- In the future, replace with:
Run `mise run lint` before squash merging.
-->

## AI-driven development

This is the rough workflow:

1. `/grill-with-docs`
2. `/to-spec`, with spec slug `MMM-<description>`: the next free three-digit number, e.g. `002-moco-sync`
3. `/to-tickets`
4. `/implement-spec` on `feature/<spec slug>`
5. Manually review the implementation on the feature branch
6. Set the spec's `Status: done`, then squash-merge into `main`

* Steps 1-3 should happen within one context window.
* Use one spec per design round: don't reopen a finished spec, but write a new one.
* The squash commit message's subject must end with `(<spec slug>)`: `feat: Add Moco sync (002-moco-sync)`.
* The squash commit must include the spec updates and the tickets marked done.
