# 05: Comparison errors and Retry

**What to build:** A failed comparison shows one error row with the reason, and a Retry button in place of Synchronize starts the comparison again.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] A failed fetch result shows one error row with its message, without headers
- [ ] Retry replaces Synchronize at the same position, is the default button and has hotkey s
- [ ] Retry restarts the comparison for the current range (spinner again); on success, Synchronize returns
- [ ] A range change after an error also restarts the comparison
- [ ] App tests with a fake `Moco` returning errors
