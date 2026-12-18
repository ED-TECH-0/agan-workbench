# Decisions

1. **Separate repository.** The new public tree contains a fresh Rust implementation and AGAN brand assets. Existing worktree changes and unrelated history remain outside the release.
2. **Provider selection.** Discover IDs from the user's server. Isolate credentials by service to prevent a provider switch from sending a key to a different destination. Rely on text completions for broader model support.
3. **Review only.** A validated substitution is easy to inspect. Durable approvals, undo and isolation are prerequisites for automatic application and execution.
4. **Preview clients.** Use Tauri with small static WebKit assets and a native crossterm interface. This keeps the build independent of a JavaScript package manager. The specified Dioxus Web feasibility gate and Ratatui parity remain open. This preview does not settle those decisions.
5. **Linux first.** Build a Debian package and independent archives. Test other platforms on their own runners before advertising support.
6. **Development references.** Superpowers verification (522986d), Rust Anything cases (e322270) and 100x solo review guidance (b0a2278) informed checks. Taste (bada7b7), Impeccable (e27f603) and UI UX Pro Max (33026f9) informed visual hierarchy, scoped actions, contrast and narrow navigation. External skill hooks are not runtime dependencies.
