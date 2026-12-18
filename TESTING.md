# Verification record for 0.1.0

Linux x86-64, Rust 1.100.1, WebKitGTK 2.52.6. Test results refer to the preview build.

```sh
cargo fmt --check
cargo fmt --manifest-path desktop/Cargo.toml --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
node --check desktop/ui/app.js
scripts/package-linux.sh
(cd dist && sha256sum -c SHA256SUMS)
```

- Both format checks and root Clippy passed. Six library tests and six CLI tests passed. The HTTP mock requires permission to bind a temporary loopback port. Coverage includes repeated actions, the four-step limit, calculator feedback, missing attachments, ambiguous replacements, local URLs, before-read cancellation, key checks, retry and unchanged source.
- A real local llama.cpp server returned its model ID and passed the exact addition fixture with reasoning capped. The first uncapped attempt was interrupted. No model weights or credentials ship with AGAN.
- Rust Anything spec check matched the demo transcript and reported no owner-approved cases. The fixture is proposed evidence, without owner sign-off.
- Browser smoke with a mocked IPC bridge tested local discovery and chat at 1080 × 740, then sidebar navigation and online denial at 440 × 540. Repeat by choosing a test model, sending a question, starting a new session and cancelling the cloud confirmation. Verify no message is submitted after cancellation.
- Both optimized packages built. Checksums passed for the Debian file and both archives. The extracted CLI demo passed. The extracted Tauri process ran for seven seconds until the test timeout, with Xlib DRI2 warnings. This establishes startup only.
- Cached cargo audit reported one desktop maintenance warning, documented in [BUGS](BUGS.md). The local index lock was unavailable. This was not a fresh advisory scan.

Live paid providers, complete native interactions, accessibility, persistence across upgrades, other OS builds and independent security review remain unverified. Run live checks with a dedicated test key, a harmless question and synthetic files only.
