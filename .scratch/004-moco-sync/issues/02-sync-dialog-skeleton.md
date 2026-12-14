# 02: Sync dialog skeleton

**What to build:** F5 ("Sync" in the function-key bar) opens the "Sync with Moco" dialog: the radio group Selected **d**ay / Selected **w**eek (preselected) / Selected **m**onth, an empty table about 5–6 rows high, and the buttons **S**ynchronize (disabled) and **C**ancel. Esc and Cancel close it. No Moco access yet.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] F5 opens the dialog in the window colors, titled "Sync with Moco"; the function-key bar shows "Sync" on F5
- [ ] F5 does nothing while an input field is in edit mode
- [ ] With `TIJDJE_MOCO_ACCOUNT` or `TIJDJE_MOCO_API_KEY` missing, F5 shows the global notification "Moco sync needs TIJDJE_MOCO_ACCOUNT and TIJDJE_MOCO_API_KEY" instead (credentials are passed into `App`, so tests don't depend on the environment)
- [ ] Initial focus is on the radio group; ↑/↓ change the choice; d/w/m choose directly, without Alt
- [ ] Radio buttons look as in Q35: `(•)`/`( )`, hotkey in blue, chosen row in selection colors only while focused
- [ ] Synchronize is shown disabled: normal button colors, faint text, no blue hotkey; s does nothing
- [ ] Tab/Shift+Tab move between the radio group and the enabled buttons, skipping the empty table and disabled buttons
- [ ] Esc and c close the dialog without acting
- [ ] The Help window's General group lists "F5 — Sync worked time with Moco"
- [ ] The UI guidelines get a Radio buttons section and a disabled button state
- [ ] App-level tests cover the above
