# 06: Moco HTTP adapter: reading

**What to build:** The production implementation of the `Moco` port's fetch, so that F5 in the running app compares with the user's own Moco data. It runs each request on a background thread with a blocking HTTP client (ureq) and short timeouts, and posts results to the event queue. Tested only against an in-process stub server; never against a real Moco account.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] Base URL `https://{TIJDJE_MOCO_ACCOUNT}.mocoapp.com/api/v1`, header `Authorization: Token token={TIJDJE_MOCO_API_KEY}`
- [ ] The user ID comes from `GET /session`
- [ ] `GET /activities` with `from`, `to`, `user_id`, `project_id` and `task_id`, following pagination until no `rel="next"` link remains
- [ ] Activities are mapped to (ID, date, duration)
- [ ] Errors are mapped to messages: 401/403 (API key), 429 (rate limit), network error or timeout, other statuses
- [ ] The adapter is wired into the app from the environment variables
- [ ] Tests against `httpmock` (dev-dependency only), with fixtures based on the examples in Moco's OpenAPI spec
