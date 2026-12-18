# Known issues

| ID | Reproduce | Impact and workaround | State |
|---|---|---|---|
| 01 | Use a slow reasoning model with check | A request can exceed 120 seconds. Reduce reasoning on the server or select a faster model | Observed, capped reasoning passed |
| 02 | Use a model that adds Markdown around action JSON | Validation rejects the response. Use chat or a model supporting strict JSON | By design |
| 03 | Submit a long request and try to cancel | No in-flight cancellation control. Wait for the timeout or exit | Open |
| 04 | Change providers in an existing chat | Prior chat messages can cross provider boundaries after confirmation. Start a new session | Open |
| 05 | Review the desktop dependency lock | Offline cargo audit flags transitive chrono 0.4.45 as unmaintained, RUSTSEC-2026-0543. Recheck before stable release | Open |
| 06 | Switch cloud providers with one shared API key | Replaced shared key handling with provider-specific environment variables | Fixed before preview |
