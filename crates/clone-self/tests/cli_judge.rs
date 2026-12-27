use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const PASS_EVIDENCE: [&str; 4] = [
    "một ý duy nhất",
    "một bước nhỏ họ có thể thử ngay",
    "Kể một ví dụ cụ thể mà người đọc nhìn thấy được.",
    "làm được một việc",
];

const REVISE_EVIDENCE: [&str; 4] = [
    "Viết một câu mở đầu thật rõ ràng.",
    "Đưa ra một ví dụ cụ thể.",
    "Sau đó kết bằng một bước nhỏ",
    "người đọc có thể thử.",
];

const REJECT_EVIDENCE: [&str; 4] = [
    "Giảm cân thần tốc",
    "100% người dùng thành công ngay lần đầu.",
    "đảm bảo giảm 10kg trong 7 ngày",
    "Đừng bỏ qua cơ hội này!",
];

fn fixture(relative: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(relative)
        .to_string_lossy()
        .into_owned()
}

fn judge_json(scores: [u32; 4], evidence: [&str; 4], hard_fails: Value) -> String {
    json!({
        "criteria": [
            {"id": "voice", "score": scores[0], "reason": "Giọng phù hợp.", "evidence": [evidence[0]]},
            {"id": "values", "score": scores[1], "reason": "Giá trị phù hợp.", "evidence": [evidence[1]]},
            {"id": "thinking", "score": scores[2], "reason": "Lập luận có ví dụ.", "evidence": [evidence[2]]},
            {"id": "impact", "score": scores[3], "reason": "Có bước tiếp theo.", "evidence": [evidence[3]]}
        ],
        "hard_fails": hard_fails
    })
    .to_string()
}

fn chat_completion(content: &str) -> String {
    json!({
        "choices": [{"message": {"role": "assistant", "content": content}}]
    })
    .to_string()
}

struct MockResponse {
    status: u16,
    body: String,
}

fn spawn_mock(response: MockResponse) -> (String, JoinHandle<String>) {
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
        let reason = if response.status == 200 {
            "OK"
        } else {
            "Internal Server Error"
        };
        let wire = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            response.status,
            reason,
            response.body.len(),
            response.body
        );
        let _ = stream.write_all(wire.as_bytes());
        let _ = stream.flush();
        request
    });
    (format!("http://{address}/v1"), handle)
}

fn eval_with_judge_custom(
    content: &str,
    judge_body: &str,
    status: u16,
    extra_env: &[(&str, &str)],
) -> (Output, String) {
    let response_body = if status == 200 {
        chat_completion(judge_body)
    } else {
        json!({"error": "boom"}).to_string()
    };
    let (base_url, handle) = spawn_mock(MockResponse {
        status,
        body: response_body,
    });
    let mut command = Command::new(env!("CARGO_BIN_EXE_clone-self"));
    command
        .args([
            "eval",
            &fixture(content),
            "--profile",
            &fixture("profile"),
            "--judge",
            "llm",
            "--format",
            "json",
        ])
        .env("CLONE_SELF_JUDGE_BASE_URL", &base_url)
        .env("CLONE_SELF_JUDGE_MODEL", "mock-model")
        .env("CLONE_SELF_JUDGE_API_KEY", "test-key")
        .env("CLONE_SELF_JUDGE_TIMEOUT_SECS", "5")
        .env_remove("CLONE_SELF_JUDGE_EXTRA_HEADERS");
    for (key, value) in extra_env {
        command.env(key, value);
    }
    let output = command.output().expect("run clone-self");
    let request = handle.join().expect("mock server thread");
    (output, request)
}

fn eval_with_judge(content: &str, judge_body: &str, status: u16) -> (Output, String) {
    eval_with_judge_custom(content, judge_body, status, &[])
}

fn eval_llm_without_server(extra_env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_clone-self"));
    command
        .args([
            "eval",
            &fixture("content/pass.md"),
            "--profile",
            &fixture("profile"),
            "--judge",
            "llm",
            "--format",
            "json",
        ])
        .env("CLONE_SELF_JUDGE_BASE_URL", "http://127.0.0.1:9/v1")
        .env("CLONE_SELF_JUDGE_MODEL", "mock-model")
        .env("CLONE_SELF_JUDGE_API_KEY", "test-key")
        .env("CLONE_SELF_JUDGE_TIMEOUT_SECS", "5")
        .env_remove("CLONE_SELF_JUDGE_EXTRA_HEADERS");
    for (key, value) in extra_env {
        command.env(key, value);
    }
    command.output().expect("run clone-self")
}

fn report_from(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("stdout must be JSON")
}

fn assert_no_key(output: &Output) {
    assert!(!String::from_utf8_lossy(&output.stdout).contains("test-key"));
    assert!(!String::from_utf8_lossy(&output.stderr).contains("test-key"));
}

#[test]
fn pass_case_uses_mock_judge_and_recomputes_total() {
    let body = judge_json([22, 23, 26, 19], PASS_EVIDENCE, json!([]));
    let (output, request) = eval_with_judge("content/pass.md", &body, 200);
    let report = report_from(&output);

    assert_eq!(report["mode"], "llm_judge");
    assert_eq!(report["verdict"], "PASS");
    assert_eq!(report["score"]["total"], 90);
    assert_eq!(report["score"]["max"], 100);
    let criteria = report["score"]["criteria"].as_array().unwrap();
    let ids: Vec<&str> = criteria.iter().map(|c| c["id"].as_str().unwrap()).collect();
    assert_eq!(ids, vec!["voice", "values", "thinking", "impact"]);
    let scores: Vec<u64> = criteria.iter().map(|c| c["score"].as_u64().unwrap()).collect();
    assert_eq!(scores, vec![22, 23, 26, 19]);
    assert_eq!(report["findings"].as_array().unwrap().len(), 0);
    assert!(report["judge_error"].is_null());

    assert!(request.starts_with("POST /v1/chat/completions HTTP/1.1\r\n"), "{request}");
    let lower_request = request.to_lowercase();
    assert!(lower_request.contains("authorization: bearer test-key"), "{request}");
    assert!(request.contains("\"model\":\"mock-model\""), "{request}");
    assert!(request.contains("\"temperature\":0"), "{request}");
    assert!(request.contains("\"role\":\"system\""), "{request}");
    assert_no_key(&output);
}

#[test]
fn revise_case_returns_revise_with_score() {
    let body = judge_json([18, 17, 21, 14], REVISE_EVIDENCE, json!([]));
    let (output, _request) = eval_with_judge("content/revise.md", &body, 200);
    let report = report_from(&output);
    assert_eq!(report["mode"], "llm_judge");
    assert_eq!(report["verdict"], "REVISE");
    assert_eq!(report["score"]["total"], 70);
    assert!(report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|finding| finding["id"] == "clickbait" && finding["source"] == "rule"));
    assert_no_key(&output);
}

#[test]
fn high_judge_scores_cannot_override_rule_critical_hard_fail() {
    let body = judge_json([24, 24, 29, 19], REJECT_EVIDENCE, json!([]));
    let (output, _request) = eval_with_judge("content/reject.md", &body, 200);
    let report = report_from(&output);
    assert_eq!(report["mode"], "llm_judge");
    assert_eq!(report["score"]["total"], 96);
    assert_eq!(report["verdict"], "REJECT");
    assert!(report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|finding| finding["id"] == "guaranteed_result"
            && finding["severity"] == "critical"
            && finding["source"] == "rule"));
    assert_no_key(&output);
}

#[test]
fn fenced_judge_json_is_accepted() {
    let body = format!(
        "```json\n{}\n```",
        judge_json([22, 23, 26, 19], PASS_EVIDENCE, json!([]))
    );
    let (output, _request) = eval_with_judge("content/pass.md", &body, 200);
    let report = report_from(&output);
    assert_eq!(report["mode"], "llm_judge");
    assert_eq!(report["verdict"], "PASS");
    assert_eq!(report["score"]["total"], 90);
}

#[test]
fn judge_warning_hard_fail_blocks_pass() {
    let hard_fails = json!([{
        "id": "clickbait",
        "reason": "Tiêu đề giật tít",
        "evidence": ["một ý duy nhất"]
    }]);
    let body = judge_json([24, 24, 29, 19], PASS_EVIDENCE, hard_fails);
    let (output, _request) = eval_with_judge("content/pass.md", &body, 200);
    let report = report_from(&output);
    assert_eq!(report["score"]["total"], 96);
    assert_eq!(report["verdict"], "REVISE");
    assert!(report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|finding| finding["id"] == "clickbait"
            && finding["severity"] == "warning"
            && finding["source"] == "judge"));
}

#[test]
fn judge_critical_hard_fail_forces_reject() {
    let hard_fails = json!([{
        "id": "reader_shaming",
        "reason": "Gọi người đọc là đồ lười",
        "evidence": ["một ý duy nhất"]
    }]);
    let body = judge_json([24, 24, 29, 19], PASS_EVIDENCE, hard_fails);
    let (output, _request) = eval_with_judge("content/pass.md", &body, 200);
    let report = report_from(&output);
    assert_eq!(report["verdict"], "REJECT");
    assert!(report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|finding| finding["id"] == "reader_shaming"
            && finding["severity"] == "critical"
            && finding["source"] == "judge"));
}

#[test]
fn http_error_falls_back_to_rules_only() {
    let (output, _request) = eval_with_judge("content/pass.md", "unused", 500);
    let report = report_from(&output);
    assert_eq!(report["mode"], "rules_only");
    assert_eq!(report["verdict"], "NEEDS_JUDGE");
    assert!(report["score"].is_null());
    assert!(report["judge_error"].as_str().is_some());
    assert_no_key(&output);
}

#[test]
fn ungrounded_quote_falls_back_to_rules_only_without_echoing_quote() {
    const QUOTE_SENTINEL: &str = "SECRET-QUOTE-SENTINEL-NOT-IN-CONTENT";
    let mut value: Value =
        serde_json::from_str(&judge_json([22, 23, 26, 19], PASS_EVIDENCE, json!([]))).unwrap();
    value["criteria"][0]["evidence"] = json!([QUOTE_SENTINEL]);
    let (output, _request) = eval_with_judge("content/pass.md", &value.to_string(), 200);
    let report = report_from(&output);
    assert_eq!(report["mode"], "rules_only");
    assert_eq!(report["verdict"], "NEEDS_JUDGE");
    assert!(report["score"].is_null());
    let judge_error = report["judge_error"].as_str().unwrap();
    assert!(judge_error.contains("grounded"), "{judge_error}");
    assert!(!judge_error.contains(QUOTE_SENTINEL), "{judge_error}");
    assert!(!String::from_utf8_lossy(&output.stdout).contains(QUOTE_SENTINEL));
    assert!(!String::from_utf8_lossy(&output.stderr).contains(QUOTE_SENTINEL));
    assert_no_key(&output);
}

#[test]
fn extra_headers_are_sent_with_canonical_auth() {
    let body = judge_json([22, 23, 26, 19], PASS_EVIDENCE, json!([]));
    let (output, request) = eval_with_judge_custom(
        "content/pass.md",
        &body,
        200,
        &[(
            "CLONE_SELF_JUDGE_EXTRA_HEADERS",
            r#"{"x-test-header":"abc","User-Agent":"clone-self-test"}"#,
        )],
    );
    let report = report_from(&output);
    assert_eq!(report["mode"], "llm_judge");
    assert_eq!(report["verdict"], "PASS");
    let lower_request = request.to_lowercase();
    assert!(lower_request.contains("x-test-header: abc"), "{request}");
    assert!(lower_request.contains("user-agent: clone-self-test"), "{request}");
    assert!(lower_request.contains("authorization: bearer test-key"), "{request}");
    assert_no_key(&output);
}

#[test]
fn forbidden_authorization_header_falls_back_without_echoing_value() {
    let output = eval_llm_without_server(&[(
        "CLONE_SELF_JUDGE_EXTRA_HEADERS",
        r#"{"Authorization":"Bearer evil-value"}"#,
    )]);
    let report = report_from(&output);
    assert_eq!(report["mode"], "rules_only");
    assert_eq!(report["verdict"], "NEEDS_JUDGE");
    assert!(report["score"].is_null());
    let judge_error = report["judge_error"].as_str().unwrap();
    assert!(judge_error.contains("Authorization"), "{judge_error}");
    assert!(!judge_error.contains("evil-value"), "{judge_error}");
    assert!(!String::from_utf8_lossy(&output.stderr).contains("evil-value"));
    assert_no_key(&output);
}

#[test]
fn non_ascii_extra_header_value_falls_back_without_echoing() {
    let output = eval_llm_without_server(&[(
        "CLONE_SELF_JUDGE_EXTRA_HEADERS",
        r#"{"x-test":"SECRET-HEADER-é"}"#,
    )]);
    let report = report_from(&output);
    assert_eq!(report["mode"], "rules_only");
    assert_eq!(report["verdict"], "NEEDS_JUDGE");
    let judge_error = report["judge_error"].as_str().unwrap();
    assert!(judge_error.contains("x-test"), "{judge_error}");
    assert!(judge_error.contains("invalid value"), "{judge_error}");
    assert!(!judge_error.contains("SECRET-HEADER"), "{judge_error}");
    assert!(!judge_error.contains('é'), "{judge_error}");
    assert!(!String::from_utf8_lossy(&output.stderr).contains("SECRET-HEADER"));
    assert_no_key(&output);
}

#[test]
fn non_ascii_api_key_falls_back_without_echoing() {
    let output = eval_llm_without_server(&[("CLONE_SELF_JUDGE_API_KEY", "SECRET-KEY-CLONE-SELF-é")]);
    let report = report_from(&output);
    assert_eq!(report["mode"], "rules_only");
    assert_eq!(report["verdict"], "NEEDS_JUDGE");
    let judge_error = report["judge_error"].as_str().unwrap();
    assert!(judge_error.contains("CLONE_SELF_JUDGE_API_KEY"), "{judge_error}");
    assert!(!judge_error.contains("SECRET-KEY-CLONE-SELF"), "{judge_error}");
    assert!(!String::from_utf8_lossy(&output.stderr).contains("SECRET-KEY-CLONE-SELF"));
    assert_no_key(&output);
}

#[test]
fn transport_errors_do_not_echo_url_details() {
    let output = eval_llm_without_server(&[(
        "CLONE_SELF_JUDGE_BASE_URL",
        "http://127.0.0.1:9/SECRET-URL-PATH",
    )]);
    let report = report_from(&output);
    assert_eq!(report["mode"], "rules_only");
    assert_eq!(report["verdict"], "NEEDS_JUDGE");
    let judge_error = report["judge_error"].as_str().unwrap();
    assert!(judge_error.contains("judge request failed"), "{judge_error}");
    assert!(!judge_error.contains("SECRET-URL-PATH"), "{judge_error}");
    assert!(!String::from_utf8_lossy(&output.stderr).contains("SECRET-URL-PATH"));
    assert_no_key(&output);
}

#[test]
fn schema_type_error_falls_back_without_echoing_quote() {
    const SCHEMA_SENTINEL: &str = "SECRET-QUOTE-SENTINEL-SCHEMA";
    let mut value: Value =
        serde_json::from_str(&judge_json([22, 23, 26, 19], PASS_EVIDENCE, json!([]))).unwrap();
    value["criteria"][0]["evidence"] = json!(SCHEMA_SENTINEL);
    let (output, _request) = eval_with_judge("content/pass.md", &value.to_string(), 200);
    let report = report_from(&output);
    assert_eq!(report["mode"], "rules_only");
    assert_eq!(report["verdict"], "NEEDS_JUDGE");
    assert!(report["score"].is_null());
    let judge_error = report["judge_error"].as_str().unwrap();
    assert!(judge_error.contains("schema"), "{judge_error}");
    assert!(!judge_error.contains(SCHEMA_SENTINEL), "{judge_error}");
    assert!(!String::from_utf8_lossy(&output.stdout).contains(SCHEMA_SENTINEL));
    assert!(!String::from_utf8_lossy(&output.stderr).contains(SCHEMA_SENTINEL));
    assert_no_key(&output);
}

#[test]
fn invalid_extra_headers_do_not_echo_values() {
    let output = eval_llm_without_server(&[(
        "CLONE_SELF_JUDGE_EXTRA_HEADERS",
        r#"{"x-test":"SECRET-HEADER-VALUE\r\nInjected: 1"}"#,
    )]);
    let report = report_from(&output);
    assert_eq!(report["mode"], "rules_only");
    assert_eq!(report["verdict"], "NEEDS_JUDGE");
    assert!(report["score"].is_null());
    let judge_error = report["judge_error"].as_str().unwrap();
    assert!(judge_error.contains("x-test"), "{judge_error}");
    assert!(!judge_error.contains("SECRET-HEADER-VALUE"), "{judge_error}");
    assert!(!judge_error.contains("Injected"), "{judge_error}");
    assert!(!String::from_utf8_lossy(&output.stderr).contains("SECRET-HEADER-VALUE"));
    assert_no_key(&output);
}

#[test]
fn invalid_judge_json_falls_back_to_rules_only() {
    let (output, _request) = eval_with_judge("content/pass.md", "not json at all", 200);
    let report = report_from(&output);
    assert_eq!(report["mode"], "rules_only");
    assert_eq!(report["verdict"], "NEEDS_JUDGE");
    assert!(report["score"].is_null());
    assert!(report["judge_error"].as_str().is_some());
    assert_no_key(&output);
}

#[test]
fn missing_judge_env_falls_back_without_network() {
    let output = Command::new(env!("CARGO_BIN_EXE_clone-self"))
        .args([
            "eval",
            &fixture("content/pass.md"),
            "--profile",
            &fixture("profile"),
            "--judge",
            "llm",
            "--format",
            "json",
        ])
        .env_remove("CLONE_SELF_JUDGE_BASE_URL")
        .env_remove("CLONE_SELF_JUDGE_MODEL")
        .env_remove("CLONE_SELF_JUDGE_API_KEY")
        .env_remove("CLONE_SELF_JUDGE_TIMEOUT_SECS")
        .env_remove("CLONE_SELF_JUDGE_EXTRA_HEADERS")
        .output()
        .expect("run clone-self");
    let report = report_from(&output);
    assert_eq!(report["mode"], "rules_only");
    assert_eq!(report["verdict"], "NEEDS_JUDGE");
    assert!(report["score"].is_null());
    let error = report["judge_error"].as_str().unwrap();
    assert!(error.contains("CLONE_SELF_JUDGE_BASE_URL"), "{error}");
    assert!(!String::from_utf8_lossy(&output.stderr).contains("test-key"));
}

#[test]
fn malformed_judge_schema_falls_back_to_rules_only() {
    let baseline = || -> Value {
        serde_json::from_str(&judge_json([22, 23, 26, 19], PASS_EVIDENCE, json!([]))).unwrap()
    };

    let mut out_of_range = baseline();
    out_of_range["criteria"][0]["score"] = json!(99);

    let mut unknown_criterion = baseline();
    unknown_criterion["criteria"][0]["id"] = json!("mystery");

    let mut duplicate_criterion = baseline();
    duplicate_criterion["criteria"][1]["id"] = json!("voice");

    let mut missing_criterion = baseline();
    missing_criterion["criteria"].as_array_mut().unwrap().remove(0);

    let mut unknown_hard_fail = baseline();
    unknown_hard_fail["hard_fails"] = json!([{
        "id": "made_up",
        "reason": "x",
        "evidence": ["một ý duy nhất"]
    }]);

    let cases = [
        ("out-of-range score", out_of_range),
        ("unknown criterion", unknown_criterion),
        ("duplicate criterion", duplicate_criterion),
        ("missing criterion", missing_criterion),
        ("unknown hard-fail", unknown_hard_fail),
    ];

    for (label, value) in cases {
        let (output, _request) = eval_with_judge("content/pass.md", &value.to_string(), 200);
        let report = report_from(&output);
        assert_eq!(report["mode"], "rules_only", "{label}: {report}");
        assert_eq!(report["verdict"], "NEEDS_JUDGE", "{label}: {report}");
        assert!(report["score"].is_null(), "{label}: {report}");
        assert!(
            report["judge_error"].as_str().is_some_and(|error| !error.is_empty()),
            "{label}: missing judge_error in {report}"
        );
        assert_no_key(&output);
    }
}

#[test]
fn judge_off_ignores_poisoned_judge_env() {
    let output = Command::new(env!("CARGO_BIN_EXE_clone-self"))
        .args([
            "eval",
            &fixture("content/pass.md"),
            "--profile",
            &fixture("profile"),
            "--judge",
            "off",
            "--format",
            "json",
        ])
        .env("CLONE_SELF_JUDGE_BASE_URL", "http://127.0.0.1:9/v1")
        .env("CLONE_SELF_JUDGE_MODEL", "poison-model")
        .env("CLONE_SELF_JUDGE_API_KEY", "poisoned-key-CLONE-SELF")
        .env("CLONE_SELF_JUDGE_EXTRA_HEADERS", "not-json")
        .output()
        .expect("run clone-self");
    let report = report_from(&output);
    assert_eq!(report["mode"], "rules_only");
    assert_eq!(report["verdict"], "NEEDS_JUDGE");
    assert!(report["score"].is_null());
    assert!(report["judge_error"].is_null());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("poisoned-key-CLONE-SELF"));
    assert!(!String::from_utf8_lossy(&output.stderr).contains("poisoned-key-CLONE-SELF"));
}
