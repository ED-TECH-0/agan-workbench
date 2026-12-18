use std::process::Command;
fn cli() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_agan"));
    c.env_clear();
    c
}
#[test]
fn offline_demo() {
    let o = cli().arg("demo").output().unwrap();
    assert!(o.status.success());
    assert_eq!(o.stdout, include_bytes!("../spec/cases/demo.stdout"));
}
#[test]
fn cloud_requires_consent() {
    let o = cli()
        .args(["--provider", "openai", "--model", "test", "ask", "question"])
        .env("AGAN_OPENAI_KEY", "secret42")
        .output()
        .unwrap();
    assert!(!o.status.success());
    let msg = String::from_utf8(o.stderr).unwrap();
    assert!(msg.contains("--allow-cloud") && !msg.contains("secret42"));
}

#[test]
fn deny_before_read() {
    let o = cli()
        .args(["--model", "mock", "edit", "missing.rs", "fix"])
        .output()
        .unwrap();
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("cancelled before file access"));
}

#[test]
fn cloud_key_required() {
    for service in ["openai", "openrouter"] {
        let o = cli()
            .args(["--provider", service, "--allow-cloud", "models"])
            .output()
            .unwrap();
        assert!(!o.status.success());
        assert!(String::from_utf8_lossy(&o.stderr).contains("set AGAN_"));
    }
}

#[test]
fn checked_arithmetic() {
    let o = cli().args(["calc", "3", "*", "7"]).output().unwrap();
    assert_eq!(o.stdout, b"21\n");
    assert!(
        !cli()
            .args(["calc", "1", "/", "0"])
            .output()
            .unwrap()
            .status
            .success()
    );
}

#[test]
fn local_retry_no_mutation() {
    use std::{
        io::{BufRead, BufReader, Read, Write},
        net::TcpListener,
        process::Stdio,
    };
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", server.local_addr().unwrap());
    let fixture = "spec/SPEC.md";
    let original = std::fs::read(fixture).unwrap();
    let worker = std::thread::spawn(move || {
        for content in [
            "bad",
            r#"{"old":"CLI acceptance cases","new":"Sample headline"}"#,
        ] {
            let (mut socket, _) = server.accept().unwrap();
            let mut reader = BufReader::new(&mut socket);
            let mut length = 0;
            let mut headers = String::new();
            loop {
                let mut line = String::new();
                assert!(reader.read_line(&mut line).unwrap() > 0);
                if line == "\r\n" {
                    break;
                }
                if let Some(n) = line.to_lowercase().strip_prefix("content-length: ") {
                    length = n.trim().parse().unwrap();
                }
                headers.push_str(&line);
            }
            assert!(headers.starts_with("POST /v1/chat/completions"));
            assert!(!headers.contains("private-cloud-key"));
            assert!(headers.contains("Bearer local-only"));
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let data: serde_json::Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(data["model"], "mock");
            let response=serde_json::json!({"choices":[{"finish_reason":"stop","message":{"content":content}}]}).to_string();
            write!(
                socket,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                response.len(),
                response
            )
            .unwrap();
        }
    });
    let mut child = cli()
        .env("AGAN_LOCAL_KEY", "local-only")
        .env("AGAN_OPENAI_KEY", "private-cloud-key")
        .args([
            "--local-url",
            &url,
            "--model",
            "mock",
            "edit",
            fixture,
            "rewrite heading",
            "--expect",
            "Sample headline",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"y\n").unwrap();
    let o = child.wait_with_output().unwrap();
    assert!(o.status.success());
    worker.join().unwrap();
    assert!(
        String::from_utf8_lossy(&o.stdout).contains("+ # Sample headline")
            || String::from_utf8_lossy(&o.stdout).contains("+# Sample headline")
    );
    assert_eq!(original, std::fs::read(fixture).unwrap());
}
