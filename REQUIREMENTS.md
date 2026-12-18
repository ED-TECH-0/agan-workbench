# Requirements and evidence

| ID | User outcome | Acceptance evidence | State |
|---|---|---|---|
| F1 | Check the install offline | demo matches a fixed source transformation | Tested |
| F2 | Select a model without hardcoded IDs | local model discovery and check | Tested on one server |
| F3 | Choose online inference | consent and provider-specific key required | Guards tested, live calls pending |
| F4 | Ask, calculate and review a selected file | allowlisted actions, exact replacement, unified diff | Tested with fixtures |
| F5 | Use desktop or a terminal | package launches, narrow navigation and chat | Partial coverage |
| F6 | Remember sessions by choice | off by default, plain-text local storage switch | Implemented, restart test pending |
| N1 | Bound model work | four agent requests, two edit attempts, 120 seconds per request | Enforced in code |
| N2 | Avoid unintended disclosure | local IPv4 loopback, fixed cloud origins, no redirects, separate credentials | Guard coverage in Cargo |
| N3 | Keep input safe | UTF-8 attachment up to 32 KiB, no shell and no source writes | Trusted folders only |
| N4 | Distribute repeatably | lockfiles, package script, checksums and CI | Linux x86-64 preview |

For stable release, require authenticated replay, recovery and undo tests, OS isolation evidence, accessibility review, signed artifacts, dependency review and independent security review. See [TASKS](TASKS.md).
