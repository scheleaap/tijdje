# 05: Comparison errors and Retry

**What to build:** A failed comparison shows one error row with the reason, and a Retry button in place of Synchronize starts the comparison again.

**Blocked by:** 03

**Status:** done

- [x] A failed fetch result shows one error row with its message, without headers
- [ ] Retry replaces Synchronize at the same position, is the default button and has hotkey r
- [x] Retry restarts the comparison for the current range (spinner again); on success, Synchronize returns
- [x] A range change after an error also restarts the comparison
- [x] App tests with a fake `Moco` returning errors

## Comments

- 2026-12-15: The hotkey changed from s to r (Q42): a hotkey must be a letter of the label. To be fixed in the code-review round.
