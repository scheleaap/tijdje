# MOCO API research (for "sync worked time to MOCO")

Researched 2026-11-26. No live API calls were made.

## Sources

MOCO has two official API references. The OpenAPI spec is the current one; the GitHub Pages docs label themselves "outdated" and point to it ([legacy index][L-index]).

| Label | URL | Notes |
|---|---|---|
| [OAS] | https://docs.mocoapp.com/api/docs/v1 | Current reference (Scalar UI), titled "MOCO API v1 (beta)", version 1.0.0 |
| [OAS-yaml] | https://docs.mocoapp.com/api/docs/v1.yaml | Raw spec the UI loads; all field-level claims below come from it |
| [L-*] | https://github.com/everii-group/mocoapp-api-docs (published at https://everii-group.github.io/mocoapp-api-docs/) | Legacy docs; the old `hundertzehn/mocoapp-api-docs` repo now only redirects here |
| [H-*] | mocoapp.com feature/help pages | Product behavior (locks, rounding, working time) |

When the two API references disagree, both are cited and the conflict is listed under [Open questions](#open-questions).

## 1. Domain

| MOCO entity (German UI term) | Meaning | Key relations |
|---|---|---|
| Company ("Firmen, Kunden") | `type`: `customer`, `supplier` or `organization` ([OAS#companies][OAS-companies]) | Has many projects (`projects[]` in company payload) |
| Project ("Projekte") | Billable or internal job; `active`, `billable`, `billing_variant` (`project`/`task`/`user`), `archived_on` ([OAS#projects][OAS-projects]) | `customer` is a required field of the project response, so every project belongs to one company; has `tasks[]` and `contracts[]` |
| Task ("Leistungen", service) | "Project tasks defining billable activities within a project"; `active`, `billable`, `hourly_rate` ([OAS#tasks][OAS-tasks]) | Belongs to one project (`/projects/{project_id}/tasks`) |
| Contract ("Projekte / Personal") | "Assigning staff to a project is defined in Moco as a 'contract'" ([L-contracts]); `user_id`, `active`, `billable`, `hourly_rate` | Joins user and project (many-to-many) |
| User ("Personen") | Staff member ([OAS#users][OAS-users]) | Belongs to a unit (team) per `/profile` `unit` ([OAS#profile][OAS-profile]) |
| Activity ("Zeiteinträge", "Projektzeit") | A time entry: date + duration on a project task ([OAS#activities][OAS-activities]) | One project, one task, one user, derived customer; optional `deal`, `invoice_id` |
| Presence ("Arbeitszeiten") | "Time clock entries recording actual presence hours": date + `from`/`to` (HH:MM) ([OAS#userpresences][OAS-presences]) | One user; no project |
| Schedule ("Abwesenheiten") | "Schedules are used for absences only"; per date with `am`/`pm` half-day flags and an `assignment` (absence type) ([OAS#schedules][OAS-schedules]) | One user |
| Absence request | Vacation/sickness/other request with `status` `pending`/`approved` and `days[]` with `am`/`pm` ([OAS#userabsencerequests][OAS-absreq]) | One user, approver |
| Employment ("Wochenmodelle, Soll") | `weekly_target_hours`, `pattern` (`am`/`pm` arrays), `from`/`to` ([OAS#useremployments][OAS-employments]) | One user; defines expected hours |
| User holiday ("Urlaubskonto") | Per-year entry with `days`, `hours`, `title` ([OAS#userholidays][OAS-holidays]); synonyms suggest vacation entitlement, not public holidays (unconfirmed) | One user |
| Work time adjustment ("Korrekturen, Zeitkonto") | Manual `hours` correction on a `date` ([OAS#userworktimeadjustments][OAS-wta]) | One user |
| Planning entry | Resource planning; references a project or a deal ([OAS#planningentries][OAS-planning]) | Not relevant to time sync |
| Offers, invoices, deals | Sales/billing. Billed activities get `billed: true` and `invoice_id` ([OAS#activities][OAS-activities]) | Only relevant because billing locks activities |

```mermaid
erDiagram
    COMPANY ||--o{ PROJECT : "customer of"
    PROJECT ||--o{ TASK : "has (Leistungen)"
    PROJECT ||--o{ CONTRACT : "staffed by"
    USER ||--o{ CONTRACT : "assigned via"
    UNIT ||--o{ USER : "team"
    USER ||--o{ ACTIVITY : "books"
    PROJECT ||--o{ ACTIVITY : "on"
    TASK ||--o{ ACTIVITY : "on"
    INVOICE |o--o{ ACTIVITY : "bills (invoice_id)"
    DEAL |o--o{ ACTIVITY : "optional"
    USER ||--o{ PRESENCE : "clocks (from-to)"
    USER ||--o{ SCHEDULE : "absent (am/pm)"
    USER ||--o{ ABSENCE_REQUEST : "requests"
    USER ||--o{ EMPLOYMENT : "target hours"
    USER ||--o{ WORK_TIME_ADJUSTMENT : "corrections"
```

### Relation to tijdje terms (GLOSSARY.md)

| tijdje | Closest MOCO concept | Fit |
|---|---|---|
| Work period (with project) | Activity | Activity has a duration only, no from/to times ([OAS#activities][OAS-activities]) |
| Project (free text) | Project **and** task | MOCO needs both a project and a task (legacy marks both mandatory, [L-activities]) |
| Notes | Activity `description` | Direct |
| From–to periods, breaks, implied breaks | Presence (`from`/`to`) | Presences record start/end; "Working time tracking documents work sequences and automatically calculates breaks" ([H-time-tracking]) |
| Worked time | Either sum of activity durations or sum of presences | Account setting decides which one feeds the target–actual comparison ([H-settings]) |
| Vacation / sick / holiday period | Schedule (absence) with `absence_code` 4 / 3 / 2 | `am`/`pm` maps to Part of day (1st/2nd half) ([OAS#schedules][OAS-schedules]) |
| Free period | No documented equivalent | — |
| Regular expected working time | Employment `weekly_target_hours` + `pattern` | Read-only input, not something to sync |
| Total balance | `/profile/performance_report` `variation` | Read-only comparison ([OAS#profile][OAS-profile]) |
| Day note | No documented equivalent | — |

## 2. API basics

| Topic | Finding | Source |
|---|---|---|
| Base URL | `https://{account}.mocoapp.com/api/v1` (account = subdomain) | [OAS-yaml] `servers` |
| Versioning | Only `v1` exists; spec is titled "v1 (beta)", version 1.0.0; no deprecation/versioning policy documented | [OAS] |
| Auth keys | **User API key** (profile › "Integrations" tab) or **Account API key** (Settings › Extensions › API & Webhooks; read-only or full access on all endpoints) | [OAS], [L-auth] |
| Auth header | `Authorization: Token token=KEY` or `Authorization: Bearer KEY`; both accept both key kinds | [OAS-yaml] `securitySchemes` |
| Key check | `GET /session` → `200 {id, uuid}` or `401`; `POST /session` with email+password returns a user key | [OAS#session][OAS-session], [L-auth] |
| Scope | Requests are scoped to the key's user. Activities and presences are always created for that user; to act for someone else, send `X-IMPERSONATE-USER-ID: <id>` (needs *Staff* permission) | [OAS] "Impersonation" |
| Content type | JSON bodies with mandatory `Content-Type: application/json`; responses JSON | [OAS] "General" |
| Rate limit | 120 requests / 2 min (~1/s); "unlimited plan" 1200 / 2 min; over the limit → `429` | [OAS] "Rate Limiting" |
| Pagination | Default 100 per page; `page` (≥1), `per_page` (1–100); headers `X-Page`, `X-Per-Page`, `X-Total`, `Link` with `rel="next"` (absent on last page) | [OAS] "Pagination", [OAS-yaml] `/activities` params |
| Sorting | `sort_by=<field> [asc\|desc]` | [OAS] "Sorting" |
| Global filters | `ids=1,2,3`; `updated_after=<ISO 8601 UTC>` on almost all list endpoints | [OAS], [L-entities] |
| Errors | `401`, `403` (auth/permission), `404`, `422` (validation), `429`. `422` body is `{"errors": [..] }` or `{"errors": {..}}` or `{"message": ".."}`; `400` body `{"message": ".."}`; bulk can return `415` | [OAS] "Errors", [OAS-yaml] `/activities` responses |
| Dates | `YYYY-MM-DD` | [OAS-yaml] `/activities` `from`/`to` |
| Timestamps | `created_at`/`updated_at` in UTC, ISO 8601 (e.g. `2026-01-31T14:30:00Z`) | [OAS] "General" |
| Presence times | `from`/`to` as `"HH:MM"` strings, local time, no time zone | [L-presences] |
| Client libraries | None official; unofficial Python/PHP/Ruby wrappers listed | [L-index] |

## 3. Time entries (Activities)

### Endpoints ([OAS#activities][OAS-activities])

| Method | Path | Notes |
|---|---|---|
| GET | `/activities` | Activities visible to the current user. Filters: `from`, `to` (dates), `user_id`, `project_id`, `task_id`, `company_id`, `deal_id`, `billable`, `billed`, `term` (searches tag, description, remote_id per [L-activities]), `tag` (comma list), `remote_id` (comma list), plus `ids`, `updated_after`, paging |
| GET | `/activities/{id}` | 404 if gone |
| POST | `/activities` | Creates one, for the key's user (or impersonated user); `200` with the activity, `422` on validation errors |
| POST | `/activities/bulk` | Body `{"activities": [...]}`, max 100 items; `400`/`415`/`422`. All-or-nothing behavior is **not documented** |
| PUT / PATCH | `/activities/{id}` | Same fields as create |
| DELETE | `/activities/{id}` | "Only possible if the activity has not yet been billed or locked" |
| PATCH | `/activities/{id}/start_timer` | Only if not running, activity date is today, and the activity is editable; else `422` |
| PATCH | `/activities/{id}/stop_timer` | Writes the tracked duration back |
| PATCH | `/activities/{id}/billable_seconds` | Project leaders only (`403` otherwise); changes billable `seconds` independent of `worked_seconds` |
| POST | `/activities/disregard` | Marks activities as "already billed" (billing workflow; not for sync) |

### Write fields ([OAS-yaml] `POST /activities`)

| Field | Type | Notes |
|---|---|---|
| `date` | date | Legacy marks mandatory ([L-activities]); OAS marks nothing required |
| `project_id` | int | "Mapped internally to assignment"; legacy: mandatory |
| `task_id` | int | Legacy: mandatory |
| `company_id` | int | "Optional company/customer ID shortcut" (semantics not explained) |
| `seconds` | int | Duration; use this |
| `hours` | number | **Deprecated**, converted to seconds |
| `description` | string | May be mandatory per account setting ([H-settings]) |
| `billable` | bool | Default `true` or per project configuration ([L-activities]) |
| `tag` | string | Free string, e.g. `"RMT-123"`; filterable via `tag` |
| `remote_service` | enum | `""`, `trello`, `jira`, `asana`, `basecamp`, `wunderlist`, `basecamp2`, `basecamp3`, `toggl`, `mite`, `github`, `youtrack` — no generic/custom value |
| `remote_id` | string | "External identifier of linked remote item"; filterable via `remote_id` |
| `remote_url` | string | Link to the external item |
| `stop_timer` | bool | Stops a running timer first so `seconds` can be changed |

### Read-only fields ([OAS-yaml] `GET /activities`)

`id`, `hours` (decimal), `seconds` ("billable seconds" per tag description), `worked_seconds` ("seconds counted towards the user's actual hours", "including rounding logic"), `billed`, `invoice_id`, `billable`, `hourly_rate`, `timer_started_at` (only one running timer per user), nested `project {id, identifier, name, billable}`, `task {id, name, billable}`, `customer {id, name}`, `user`, `deal`, `created_at`, `updated_at`.

There is **no** `locked` field in the activity schema.

`remote_*` fields "are set by the MOCO Browser extension and represent a ticket in an external system (Trello, Jira, etc.)" ([L-activities]), i.e. they model the *source ticket*, not the syncing tool.

### Validation, locking, rounding

- Period lock: "No changes can be made to the time tracking before the selected date"; a person can request a temporary release ([H-settings]). Overrides appear as webhook target `User::PeriodLockOverride` ([OAS-yaml] web hooks).
- Billed or locked activities cannot be deleted ([OAS#activities][OAS-activities]). What PUT returns for them is **not documented** (likely `422`, unconfirmed).
- Tasks can be locked per project; "Lock services" locks a whole project for time tracking ([H-settings]). How this surfaces in the API (task `active: false`?) is **not documented**.
- Optional account-wide rounding: quarter-hour or 5-minute, round up/down or up only; "Entries under 15 or 5 minutes are always rounded up" ([H-settings]). Rounding probably explains `seconds` vs `worked_seconds` differences (inferred, unconfirmed).
- Description can be made mandatory per account ([H-settings]).
- Timer: UI stopwatch stops after 8 hours ([H-project-time]).

### Which projects/tasks a user may book on

- `GET /projects/assigned` ("projects where the current user has an active assignment"), filter `active`; returns `id`, `identifier`, `name`, `active`, `billable`, `customer`, `tasks[] {id, name, active, billable}`, `contract {user_id, active}` ([OAS#projects][OAS-projects]). This is the natural source for a project/task picker.
- MOCO's help implies staff must be added to a project to book on it ("New employees are not automatically added") ([H-blog-637]); the exact server-side rule (contract active? project active? task active?) is **not documented**.

### Presences vs. activities: which one is "worked time"

- Presences are "time clock entries recording actual presence hours", German "Arbeitszeiten" ([OAS#userpresences][OAS-presences]). Fields: `date`, `from`, `to` (nullable = still open), `is_home_office`.
- Working-time tracking "is independent of regular (project) time tracking", "optional and is generally used as a supplement to project time tracking due to legal obligations" ([H-time-tracking], [H-settings]).
- The target–actual comparison uses project time (activities) by default; an account-wide setting can switch it to working hours (presences) ([H-settings]).
- UI can fill the gap between project time and work hours "with a single click" ([H-time-tracking]).
- Presence endpoints: `GET/POST /users/presences`, `GET/PUT/PATCH/DELETE /users/presences/{id}`, `POST /users/presences/touch` (clock in/out; `423` when it overlaps an existing entry; same-minute start/stop is discarded) ([OAS#userpresences][OAS-presences], [L-presences]).

So tijdje's **worked time** corresponds to the sum of activities in MOCO by default, or to presences if the account is configured so; tijdje's from–to periods themselves correspond to presences.

## 4. Safe, idempotent syncing

- **No idempotency key** header or upsert endpoint is documented anywhere in [OAS-yaml].
- **Finding previously synced entries**:
  - Best: store MOCO's activity `id` locally after create, then `GET /activities/{id}` / `PUT` / `DELETE` by id.
  - Lookup fallbacks: `GET /activities?from=&to=&user_id=` (and `project_id`) then match; `remote_id=` filter (comma list); `tag=` filter; `term=` text search ([OAS-yaml] `/activities`).
  - `remote_service` is a closed enum without a "custom" value; whether `remote_id` may be set with `remote_service` empty is **not documented**.
- **Change detection**: `updated_after=<UTC ISO 8601>` returns entities created or updated after the timestamp; deletions are not returned — "Combine with delete webhooks for full synchronization" ([OAS-yaml] `UpdatedAfter` param, [L-entities]). Alternative without webhooks: re-list a date range and diff.
- **Webhooks**: managed via `/account/web_hooks` (`target`, `event` = `create`/`update`/`delete`, `hook` URL). Targets include `Activity`, `Presence`, `Schedule`, `Project`, `Task`, `Contract`, `User::PeriodLockOverride`. Delivery: HTTPS POST, HMAC-SHA256 signature in `X-Moco-Signature`, `X-Moco-Origin: api` for API-made changes, unordered, 10 s timeout, retries with backoff, auto-disabled after 500 consecutive failures; delete payloads contain only `id` ([OAS] "WebHooks", [L-webhooks]). Needs a public HTTPS receiver, so unsuitable for a local TUI.
- **Rate limits**: 120 req / 2 min; bulk create (100 per call) helps for first syncs ([OAS]).
- **Optimistic concurrency** (ETag / If-Match / version field): **not documented**.

## Implications for syncing tijdje

1. Project is free text in tijdje; sync needs a mapping `tijdje project → (MOCO project_id, task_id)`, seeded from `GET /projects/assigned`.
2. Activities carry no times, only `seconds`. Choose: one activity per work period, or one per (day, project, notes). Per (day, project) is closer to how MOCO is used; per period keeps a 1:1 link.
3. Persist the returned MOCO `id` per synced unit in tijdje's YAML (or a sidecar file) and update/delete by id; do not rely on `remote_*` for identity (closed enum, meant for tickets).
4. Before writing, fetch existing activities for the date range and user, to detect manual edits in MOCO (`updated_at` newer than last sync) and entries deleted in MOCO (id missing / 404).
5. Expect `422` on period-locked dates and billed entries; surface them as non-fatal per-entry failures and never retry blindly.
6. Rounding may change `seconds`/`worked_seconds` after write; compare against MOCO's stored value, not tijdje's raw duration, to avoid endless "changed" loops.
7. Presences (from–to, breaks) are a separate, optional sync target; only relevant if the account uses working hours.
8. Absences (vacation/sick) map to schedules with `am`/`pm`, but in MOCO they normally go through absence requests and approval; syncing them is a separate decision.
9. Use a user API key (books as that user, no impersonation needed); the account key is broader than necessary.

## Open questions

1. Which fields are actually required on `POST /activities`? Legacy: `date`, `project_id`, `task_id`; OAS marks none required.
2. Is `POST /activities/bulk` atomic, and how are per-item errors reported?
3. What does `PUT /activities/{id}` return for billed or period-locked activities?
4. Can `remote_id` be set without `remote_service`, and is `remote_id` unique or indexed?
5. Exact server rule for bookable project/task (contract active, project active, task active, lock services)?
6. `seconds` vs `worked_seconds`: OAS calls `seconds` both "billable seconds" and "tracked seconds"; which one does a `seconds` write set when rounding is on?
7. `POST /users/presences/touch` `override`: legacy says string `"YYYY-MM-DD HH:MM"`, OAS says boolean query param.
8. Does the employer's MOCO account use project time or working hours for the target–actual comparison? Only visible in MOCO settings. **Answered:** the account books activities (project + task + duration + description); the user does not record presences. tijdje syncs activities only.
9. `absence_code` 4 is labeled "holiday" in the OAS; is that vacation ("Urlaub") or public holiday (code 2)? Can a regular user create schedules directly, or only absence requests?
10. Does `updated_after` on `/activities` include changes caused by billing/locking (e.g. `billed` flipping)?
11. Is there any limit on how far in the past/future activities can be booked, apart from the period lock?

[OAS]: https://docs.mocoapp.com/api/docs/v1
[OAS-yaml]: https://docs.mocoapp.com/api/docs/v1.yaml
[OAS-activities]: https://docs.mocoapp.com/api/docs/v1#tag/activities
[OAS-presences]: https://docs.mocoapp.com/api/docs/v1#tag/userpresences
[OAS-projects]: https://docs.mocoapp.com/api/docs/v1#tag/projects
[OAS-tasks]: https://docs.mocoapp.com/api/docs/v1#tag/tasks
[OAS-companies]: https://docs.mocoapp.com/api/docs/v1#tag/companies
[OAS-users]: https://docs.mocoapp.com/api/docs/v1#tag/users
[OAS-profile]: https://docs.mocoapp.com/api/docs/v1#tag/profile
[OAS-session]: https://docs.mocoapp.com/api/docs/v1#tag/session
[OAS-schedules]: https://docs.mocoapp.com/api/docs/v1#tag/schedules
[OAS-absreq]: https://docs.mocoapp.com/api/docs/v1#tag/userabsencerequests
[OAS-employments]: https://docs.mocoapp.com/api/docs/v1#tag/useremployments
[OAS-holidays]: https://docs.mocoapp.com/api/docs/v1#tag/userholidays
[OAS-wta]: https://docs.mocoapp.com/api/docs/v1#tag/userworktimeadjustments
[OAS-planning]: https://docs.mocoapp.com/api/docs/v1#tag/planningentries
[L-index]: https://github.com/everii-group/mocoapp-api-docs/blob/master/index.md
[L-auth]: https://github.com/everii-group/mocoapp-api-docs/blob/master/authentication.md
[L-entities]: https://github.com/everii-group/mocoapp-api-docs/blob/master/entities.md
[L-activities]: https://github.com/everii-group/mocoapp-api-docs/blob/master/sections/activities.md
[L-presences]: https://github.com/everii-group/mocoapp-api-docs/blob/master/sections/presences.md
[L-contracts]: https://github.com/everii-group/mocoapp-api-docs/blob/master/sections/project_contracts.md
[L-webhooks]: https://github.com/everii-group/mocoapp-api-docs/blob/master/webhooks.md
[H-settings]: https://www.mocoapp.com/en/features/1-settings/content/42-time-tracking
[H-time-tracking]: https://mocoapp.com/en/features/2-time-tracking/content/57-time-tracking
[H-project-time]: https://www.mocoapp.com/en/features/2-time-tracking/content/8-project-time-tracking
[H-blog-637]: https://www.mocoapp.com/en/blog/637-add-all-personnel-for-time-tracking-with-a-single-click
