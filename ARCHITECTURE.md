# Architecture

```text
CLI / crossterm                 Tauri / WebKit
        |                       submit(Request)
        +-----------+------------------+
                    |
             Rust library
             /     |      \
      validation  agent   provider client
        + diff      |       |          |
             calculator   loopback   fixed HTTPS
```

The two Cargo packages share the root library by path. The desktop command checks the window label, deserializes a fixed request, then moves blocking provider work off the UI thread. The webview receives text. It has no native command for opening an arbitrary path, executing shell text or fetching arbitrary URLs. The system file picker supplies the attachment. Model output is inserted as DOM text.

The CLI checks relative source paths before reading. Agent mode interprets JSON operations in src/agent.rs. A checked integer result can inform the next turn. An answer or one exact patch ends the run. Unknown or repeated replies cannot create an unlimited loop. Dedicated edit mode uses its own two-attempt replacement contract in src/stage.rs.

## Wire contract v1

The provider client calls GET /v1/models and POST /v1/chat/completions relative to a configured service prefix. Responses must include model IDs or a completed text choice. Only a stop finish reason succeeds. Responses are limited to 1 MiB. No streaming, arbitrary origin override for online providers or silent fallback.

Desktop settings persist in WebKit local storage. Sessions stay in memory unless explicitly saved. CLI state ends at exit. There is no daemon or durable job journal. A future local service must preserve these consent boundaries while adding authenticated project-scoped operations, idempotency and ordered event replay.
