# 11: Moco credentials in a config file

**What to build:** The Moco account and API key come from a config file instead of environment variables. See the spec's User Stories 4–4c and the "Credentials" bullets under Moco port and adapter.

**Blocked by:** None (can start immediately).

**Status:** ready-for-agent

- [ ] The config file is `$XDG_CONFIG_HOME/tijdje/config.yaml`, or `~/.config/tijdje/config.yaml` when `XDG_CONFIG_HOME` is unset or empty; YAML with `moco.account` and `moco.api_key`
- [ ] The environment variables `TIJDJE_MOCO_ACCOUNT` and `TIJDJE_MOCO_API_KEY` are no longer read
- [ ] A missing file, `moco` section or setting: Tijdje starts; F5 shows "Moco sync needs moco.account and moco.api_key in <path>" (the actual path)
- [ ] A file that can't be read or parsed: Tijdje refuses to start and prints the error, like other startup errors
- [ ] A file whose group or others have any permission: Tijdje refuses to start with `tijdje: <path> is accessible by others; run: chmod 600 <path>`
- [ ] Tests for path resolution, parsing, missing settings, invalid YAML and permissions, using temporary directories (no real home directory)
- [ ] README documents the config file, its keys and `chmod 600`
- [ ] arc42 Section 3 (IF-02 authentication) and Section 5 (Entry point) describe the config file instead of the environment variables
