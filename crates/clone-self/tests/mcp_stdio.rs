use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

fn fixture(relative: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(relative)
        .to_string_lossy()
        .into_owned()
}

fn parse_responses(stdout: &str) -> Vec<Value> {
    stdout
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("each stdout line must be JSON"))
        .collect()
}

fn wait_with_timeout(mut child: Child, timeout: Duration) -> Output {
    let start = Instant::now();
    loop {
        match child.try_wait().expect("try_wait mcp server") {
            Some(_) => return child.wait_with_output().expect("collect mcp output"),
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

#[test]
fn mcp_stdio_serves_protocol_and_tools() {
    let content = fs::read_to_string(fixture("content/pass.md")).expect("read pass fixture");
    let mut child = Command::new(env!("CARGO_BIN_EXE_clone-self"))
        .args(["mcp", "--profile", &fixture("profile")])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn clone-self mcp");

    let lines = [
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {"name": "stdio-test", "version": "1.0"}
            }
        })
        .to_string(),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}).to_string(),
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {"name": "get_evaluation_lens", "arguments": {}}
        })
        .to_string(),
        json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "evaluate_content",
                "arguments": {"content": content, "judge": "off", "format": "markdown"}
            }
        })
        .to_string(),
        json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {
                "name": "evaluate_content",
                "arguments": {"content": content, "judge": "off", "format": "json"}
            }
        })
        .to_string(),
        json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "tools/call",
            "params": {"name": "unknown_tool", "arguments": {}}
        })
        .to_string(),
        "{this is not valid JSON".to_string(),
    ];

    {
        let mut stdin = child.stdin.take().expect("child stdin");
        for line in &lines {
            writeln!(stdin, "{line}").expect("write request line");
        }
        writeln!(stdin).expect("write blank line");
        stdin.flush().expect("flush stdin");
    }

    let output = wait_with_timeout(child, Duration::from_secs(10));
    assert!(
        output.status.success(),
        "mcp server failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout UTF-8");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let responses = parse_responses(&stdout);
    assert_eq!(responses.len(), 7, "stdout was:\n{stdout}");
    assert_eq!(
        responses.iter().map(|r| r["id"].clone()).collect::<Vec<_>>(),
        vec![json!(1), json!(2), json!(3), json!(4), json!(5), json!(6), Value::Null]
    );
    assert!(!stderr.contains("\"jsonrpc\""), "stderr leaked protocol: {stderr}");

    let initialize = &responses[0]["result"];
    assert_eq!(initialize["protocolVersion"], "2024-11-05");
    assert_eq!(initialize["serverInfo"]["name"], "clone-self");
    assert_eq!(initialize["serverInfo"]["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(initialize["capabilities"]["tools"]["listChanged"], false);

    let tools = responses[1]["result"]["tools"].as_array().expect("tools array");
    let mut names: Vec<&str> = tools.iter().map(|tool| tool["name"].as_str().unwrap()).collect();
    names.sort_unstable();
    assert_eq!(names, vec!["evaluate_content", "get_evaluation_lens"]);

    let lens = &responses[2]["result"];
    assert_eq!(lens["isError"], false);
    assert!(lens["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("Giọng & cách diễn đạt"));
    assert_eq!(lens["structuredContent"]["profile"]["slug"], "demo-self");

    let markdown_eval = &responses[3]["result"];
    assert_eq!(markdown_eval["isError"], false);
    let markdown_report = &markdown_eval["structuredContent"];
    assert_eq!(markdown_report["verdict"], "NEEDS_JUDGE");
    assert_eq!(markdown_report["mode"], "rules_only");
    assert!(markdown_report["score"].is_null());
    assert!(markdown_report["judge_error"].is_null());
    assert!(markdown_eval["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("NEEDS_JUDGE"));
    let markdown_items = markdown_eval["content"].as_array().unwrap();
    assert_eq!(
        markdown_items.len(),
        2,
        "markdown format returns Markdown report plus JSON text item"
    );
    let markdown_json: Value =
        serde_json::from_str(markdown_items[1]["text"].as_str().unwrap()).unwrap();
    assert_eq!(&markdown_json, markdown_report);

    let json_eval = &responses[4]["result"];
    assert_eq!(json_eval["isError"], false);
    let json_items = json_eval["content"].as_array().unwrap();
    assert_eq!(json_items.len(), 1, "json format returns one JSON text item");
    let json_text = json_items[0]["text"].as_str().unwrap();
    let parsed_report: Value = serde_json::from_str(json_text).expect("JSON format text must parse");
    assert_eq!(&parsed_report, &json_eval["structuredContent"]);
    assert_eq!(parsed_report["verdict"], "NEEDS_JUDGE");

    assert_eq!(responses[5]["error"]["code"], -32602);
    assert_eq!(responses[6]["error"]["code"], -32700);
    assert!(responses[6]["id"].is_null());
}

#[test]
fn mcp_with_invalid_profile_exits_nonzero_and_keeps_stdout_empty() {
    let output = Command::new(env!("CARGO_BIN_EXE_clone-self"))
        .args(["mcp", "--profile", &fixture("profile-does-not-exist")])
        .output()
        .expect("run clone-self mcp with invalid profile");
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stdout.is_empty(), "stdout should be empty: {stdout}");
    assert!(stderr.contains("profile.yaml"), "stderr: {stderr}");
}
