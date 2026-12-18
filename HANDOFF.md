# Session handoff

Start with the offline demo and [test sequence](TESTING.md). Use a temporary working folder and mock model for changes to file review. The root and desktop crates have separate lockfiles. Rebuild both after changes to shared dependencies.

The key entry points are src/agent.rs for the action loop, src/stage.rs for validated replacements, src/provider.rs for network boundaries, src/tui.rs for the terminal and desktop/src/main.rs for the IPC boundary. The desktop assets live in desktop/ui.

Next, test provider compatibility and make the context boundary explicit on model switches. Design durable runs and approval replay before enabling writes. Retain review-only behavior until the [release gates](TASKS.md) are demonstrated. Record new test evidence before updating release claims.
