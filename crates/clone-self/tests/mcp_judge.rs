use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const PASS_EVIDENCE: [&str; 4] = [
    "một ý duy nhất",
    "một bước nhỏ họ có thể thử ngay",
    "Kể một ví dụ cụ thể mà người đọc nhìn thấy được.",
    "làm được một việc",
];

fn fixture(relative: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(relative)
        .to_string_lossy()
        .into_owned()
}

fn valid_judge_json() -> String {
    json!({
        "criteria": [
            {"id": "voice", "score": 22, "reason": "Giọng phù hợp.", "evidence": [PASS_EVIDENCE[0]]},
            {"id": "values", "score": 23, "reason": "Giá trị phù hợp.", "evidence": [PASS_EVIDENCE[1]]},
            {"id": "thinking", "score": 26, "reason": "Lập luận có ví dụ.", "evidence": [PASS_EVIDENCE[2]]},
            {"id": "impact", "score": 19, "reason": "Có bước tiếp theo.", "evidence": [PASS_EVIDENCE[3]]}
        ],
        "hard_fails": []
    })
    .to_string()
}

fn spawn_mock(chat_content: String) -> (String, JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();
    let handle = thread::spawn(move || {
        let start = Instant::now();
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    if start.elapsed() > Duration::from_secs(5) {
                        return String::new();
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                Err(error) => panic!("accept failed: {error}"),
            }
        };
        stream.set_nonblocking(false).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        stream.set_write_timeout(Some(Duration::from_secs(5))).unwrap();

        let mut buffer = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut header_end: Option<usize> = None;
        let mut content_length = 0usize;
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(count) => {
                    buffer.extend_from_slice(&chunk[..count]);
                    if header_end.is_none() {
                        if let Some(position) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
                            let end = position + 4;
                            header_end = Some(end);
                            let headers = String::from_utf8_lossy(&buffer[..position]);
                            for line in headers.lines() {
                                if let Some((key, value)) = line.split_once(':') {
                                    if key.eq_ignore_ascii_case("content-length") {
                                        content_length = value.trim().parse().unwrap_or(0);
                                    }
                                }
                            }
                        }
                    }
                    if let Some(end) = header_end {
                        if buffer.len() >= end + content_length {
                            break;
                        }
                    }
                }
                Err(error) => panic!("mock read failed: {error}"),
            }
        }
        let request = String::from_utf8_lossy(&buffer).into_owned();
        let body = json!({
            "choices": [{"message": {"role": "assistant", "content": chat_content}}]
        })
        .to_string();
        let wire = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(wire.as_bytes());
        let _ = stream.flush();
        request
    });
    (format!("http://{address}/v1"), handle)
}

fn mcp_command(envs: &[(&str, &str)]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_clone-self"));
    command
        .args(["mcp", "--profile", &fixture("profile")])
        .env_remove("CLONE_SELF_JUDGE_BASE_URL")
        .env_remove("CLONE_SELF_JUDGE_MODEL")
        .env_remove("CLONE_SELF_JUDGE_API_KEY")
        .env_remove("CLONE_SELF_JUDGE_TIMEOUT_SECS")
        .env_remove("CLONE_SELF_JUDGE_EXTRA_HEADERS")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (key, value) in envs {
        command.env(key, value);
    }
    command
}

fn run_session(mut command: Command, requests: &[Value]) -> Output {
    let mut child = command.spawn().expect("spawn mcp server");
    {
        let mut stdin = child.stdin.take().expect("child stdin");
        for request in requests {
            writeln!(stdin, "{}", serde_json::to_string(request).unwrap()).unwrap();
        }
        stdin.flush().unwrap();
    }
    wait_with_timeout(child, Duration::from_secs(10))
}

fn wait_with_timeout(mut child: Child, timeout: Duration) -> Output {
    let start = Instant::now();
    loop {
        match child.try_wait().expect("try_wait mcp server") {
            Some(_) => return child.wait_with_output().expect("wait for mcp server"),
            None => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("mcp server did not exit within {timeout:?}");
                }
                thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

fn responses(output: &Output) -> Vec<Value> {
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("stdout line must be JSON"))
        .collect()
}

fn initialize_request() -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": {"name": "mcp-judge-test", "version": "1.0"}
        }
    })
}

fn evaluate_llm_request(content: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/call",
        "params": {
            "name": "evaluate_content",
            "arguments": {"content": content, "judge": "llm", "format": "json"}
        }
    })
}

#[test]
fn mcp_evaluate_llm_success_recomputes_score_and_sends_headers() {
    let content = fs::read_to_string(fixture("content/pass.md")).unwrap();
    let (base_url, handle) = spawn_mock(valid_judge_json());
    let requests = vec![initialize_request(), evaluate_llm_request(&content)];
    let output = run_session(
        {
            let mut command = mcp_command(&[
                ("CLONE_SELF_JUDGE_MODEL", "mock-model"),
                ("CLONE_SELF_JUDGE_API_KEY", "mcp-judge-key"),
                ("CLONE_SELF_JUDGE_TIMEOUT_SECS", "5"),
                ("CLONE_SELF_JUDGE_EXTRA_HEADERS", r#"{"x-mcp-test":"yes"}"#),
            ]);
            command.env("CLONE_SELF_JUDGE_BASE_URL", &base_url);
            command
        },
        &requests,
    );
    let request = handle.join().expect("mock server thread");
    let responses = responses(&output);
    assert_eq!(responses.len(), 2, "stdout: {}", String::from_utf8_lossy(&output.stdout));

    let result = &responses[1]["result"];
    assert_eq!(result["isError"], false, "{result}");
    let report = &result["structuredContent"];
    assert_eq!(report["mode"], "llm_judge", "{report}");
    assert_eq!(report["verdict"], "PASS", "{report}");
    assert_eq!(report["score"]["total"], 90, "{report}");
    assert_eq!(report["score"]["max"], 100, "{report}");
    assert!(report["judge_error"].is_null(), "{report}");
    let text = result["content"][0]["text"].as_str().unwrap();
    let parsed_text: Value = serde_json::from_str(text).expect("JSON text");
    assert_eq!(&parsed_text, report);

    let lower_request = request.to_lowercase();
    assert!(request.starts_with("POST /v1/chat/completions HTTP/1.1\r\n"), "{request}");
    assert!(lower_request.contains("authorization: bearer mcp-judge-key"), "{request}");
    assert!(lower_request.contains("x-mcp-test: yes"), "{request}");
    assert!(request.contains("\"model\":\"mock-model\""), "{request}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains("mcp-judge-key"));
    assert!(!stderr.contains("mcp-judge-key"));
}

#[test]
fn mcp_evaluate_llm_fallback_keeps_tool_success_and_hides_secret() {
    let content = fs::read_to_string(fixture("content/pass.md")).unwrap();
    let requests = vec![initialize_request(), evaluate_llm_request(&content)];

    let missing_env = run_session(mcp_command(&[]), &requests);
    let closed_port = run_session(
        mcp_command(&[
            ("CLONE_SELF_JUDGE_BASE_URL", "http://127.0.0.1:9/v1"),
            ("CLONE_SELF_JUDGE_MODEL", "mock-model"),
            ("CLONE_SELF_JUDGE_API_KEY", "SECRET-MCP-JUDGE-KEY"),
            ("CLONE_SELF_JUDGE_TIMEOUT_SECS", "5"),
        ]),
        &requests,
    );

    for (label, output, secret) in [
        ("missing env", missing_env, "SECRET-MCP-JUDGE-KEY"),
        ("closed port", closed_port, "SECRET-MCP-JUDGE-KEY"),
    ] {
        let responses = responses(&output);
        assert_eq!(responses.len(), 2, "{label}");
        let result = &responses[1]["result"];
        assert_eq!(result["isError"], false, "{label}: {result}");
        let report = &result["structuredContent"];
        assert_eq!(report["mode"], "rules_only", "{label}: {report}");
        assert_eq!(report["verdict"], "NEEDS_JUDGE", "{label}: {report}");
        assert!(report["score"].is_null(), "{label}: {report}");
        let judge_error = report["judge_error"].as_str().expect("judge_error set");
        assert!(!judge_error.is_empty(), "{label}");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!stdout.contains(secret), "{label}: secret leaked on stdout");
        assert!(!stderr.contains(secret), "{label}: secret leaked on stderr");
    }
}
