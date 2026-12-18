# AGAN Workbench

A Rust assistant for asking questions, reviewing code and trying small changes without modifying a project. Choose your own local server, OpenAI or OpenRouter. The desktop app, command line and full-screen terminal share the same provider client.

**Linux x86-64 preview · 0.1.0**  [Download packages](https://github.com/ED-TECH-0/agan-workbench/releases/tag/v0.1.0) · [Test evidence](TESTING.md) · [Limitations](BUGS.md)

![AGAN desktop showing an empty session with three task shortcuts](assets/workbench.png)

## Install

On Ubuntu 24.04 or a compatible amd64 system, download the Debian package and SHA256SUMS from the release. Run these commands in the download folder.

```sh
grep ' agan_0.1.0_amd64.deb$' SHA256SUMS | sha256sum -c -
sudo apt install ./agan_0.1.0_amd64.deb
agan demo
```

The demo checks an offline Rust edit against the expected source. It needs no account. Start **AGAN** from the applications menu or run `agan-desktop`. To uninstall the Debian package, use `sudo apt remove agan`. Turn session storage off first if you want to remove saved conversations.

For a standalone CLI, extract `agan-0.1.0-linux-x86_64.tar.gz` and run `./agan demo`. The separate desktop archive needs GTK 3 and WebKitGTK 4.1. Compare each archive with its SHA-256 entry before launching. Preview packages are unsigned.

## Connect a model

AGAN includes no model weights, provider credits or shared credentials. Use a trusted server or your own online account. A provider must support OpenAI-style Chat Completions with text responses. Some models cannot follow the agent JSON format. Try Chat first.

**Local** — Start your model server and load a model. In Model settings, enter its loopback address, select **Find models**, choose an ID and save. The default is `http://127.0.0.1:11434/v1`. For a different port, use the matching address. Set `AGAN_LOCAL_KEY` before starting the app if authentication is required. A local server can itself forward requests, so verify its configuration.

```sh
export AGAN_LOCAL_URL=http://127.0.0.1:8080/v1
agan models
export AGAN_MODEL='replace-with-a-listed-id'
agan ask "Explain ownership in Rust"
agan check
agan tui
```

**Online** — Set the key in the launching shell or through your own secret manager. The following Bash example hides input. Select OpenAI in desktop settings. For OpenRouter use `AGAN_OPENROUTER_KEY` and `openrouter` instead. The app never switches providers automatically.

```bash
read -rsp "OpenAI key: " AGAN_OPENAI_KEY
export AGAN_OPENAI_KEY
agan --provider openai --allow-cloud models
agan --provider openai --allow-cloud --model 'replace-with-a-listed-id' ask 'Explain a closure'
agan-desktop
unset AGAN_OPENAI_KEY
```

Online requests may cost money. CLI consent covers the entire command, including repeated turns. Desktop asks before online sends. Chat sends prior chat turns from the current session, including turns from a different provider if you change providers. Start a new session to isolate context.

## Work with files

From a trusted folder, select one non-sensitive UTF-8 source file up to 32 KiB. In desktop, **+ File** switches to Agent. In the CLI, use a relative path with no hidden components or symlinks.

```sh
agan run "Calculate 154 times 29"
agan run "Explain this code and identify edge cases" --file src/main.rs
agan edit src/main.rs "Add a comment explaining the CLI" --expect "CLI entry"
agan calc 154 '*' 29
```

Review the destination before authorizing a file. The full file goes to the selected provider. Agent can calculate, answer or return a proposed replacement in up to four requests. Edit allows two attempts. An expected literal checks only that new text appears. Neither mode executes model output, applies changes or runs project tests.

Run `agan` with a model selected for line chat. Use `/clear` to reset context and `/quit` to exit. In `agan tui`, use Page Up, Page Down and Esc. Desktop keeps settings on device. Session persistence is opt-in and unencrypted. Never paste secrets into prompts.

## Build from source

Use a current stable Rust toolchain with Cargo, CMake, pkg-config and a C compiler. Desktop on Ubuntu also needs libwebkit2gtk-4.1-dev, libayatana-appindicator3-dev and librsvg2-dev.

```sh
cargo build --release --locked
cargo test --locked
cargo build --release --locked --manifest-path desktop/Cargo.toml
scripts/package-linux.sh
```

The CLI is in `target/release` and the desktop executable in `desktop/target/release`. Package creation requires dpkg-deb, tar and sha256sum. See [architecture](ARCHITECTURE.md), [project](PROJECT.md), [security](SECURITY.md) and [contributor instructions](AGENTS.md). Code is available under the [MIT license](LICENSE).
