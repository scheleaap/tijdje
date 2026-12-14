# 08: Moco HTTP adapter: writing

**What to build:** The production implementation of the `Moco` port's day writes, so that Synchronize in the running app updates the user's own Moco data. Tested only against an in-process stub server; never against a real Moco account.

**Blocked by:** 06, 07

**Status:** ready-for-agent

- [ ] Create: `POST /activities` with `date`, `project_id`, `task_id` and `seconds`, without a description
- [ ] Update: `PUT /activities/{id}` with `seconds` only
- [ ] Delete: `DELETE /activities/{id}`
- [ ] A day's writes stop at the first failure, and the day reports it
- [ ] 422 responses are mapped to Moco's message, whichever of the documented body shapes it has (`errors` array or object, or `message`)
- [ ] Tests against `httpmock` for each reconcile decision and for 401, 422, 429 and timeouts
