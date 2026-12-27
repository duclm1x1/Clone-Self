//! Local stdio MCP (Model Context Protocol) server for Clone-Self.

use crate::judge::{call_judge, JudgeConfig};
use crate::profile::Profile;
use crate::report::{judged_report, render_json, render_markdown, rules_only_report};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};

pub const SERVER_NAME: &str = "clone-self";
pub const SUPPORTED_PROTOCOL_VERSIONS: [&str; 3] = ["2024-11-05", "2025-03-26", "2025-06-18"];

pub fn negotiate_protocol_version(requested: Option<&str>) -> &'static str {
    requested
        .and_then(|version| {
            SUPPORTED_PROTOCOL_VERSIONS
                .iter()
                .copied()
                .find(|known| *known == version)
        })
        .unwrap_or("2024-11-05")
}

fn lens_output_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "profile": {
                "type": "object",
                "properties": {
                    "name": {"type": "string"},
                    "slug": {"type": "string"},
                    "version": {"type": "string"},
                    "language": {"type": "string"},
                    "updated": {"type": "string"}
                }
            },
            "scope": {
                "type": "object",
                "properties": {
                    "evidence_entries": {"type": "integer"},
                    "sources": {"type": "integer"}
                }
            },
            "criteria": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"},
                        "label": {"type": "string"},
                        "max": {"type": "integer"}
                    }
                }
            },
            "thresholds": {
                "type": "object",
                "properties": {
                    "pass": {"type": "integer"},
                    "revise": {"type": "integer"}
                }
            },
            "hard_fails": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"},
                        "label": {"type": "string"},
                        "severity": {"type": "string"}
                    }
                }
            },
            "checks": {"type": "object"},
            "rubric_guide": {"type": "string"},
            "self_md": {"type": "string"},
            "persona_md": {"type": "string"}
        },
        "required": [
            "profile",
            "scope",
            "criteria",
            "thresholds",
            "hard_fails",
            "checks",
            "rubric_guide",
            "self_md",
            "persona_md"
        ]
    })
}

fn report_output_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "schema_version": {"type": "integer"},
            "mode": {"type": "string"},
            "profile": {"type": "object"},
            "content": {"type": "string"},
            "verdict": {"type": "string"},
            "score": {"type": ["object", "null"]},
            "findings": {"type": "array", "items": {"type": "object"}},
            "stats": {"type": "object"},
            "judge_error": {"type": ["string", "null"]}
        },
        "required": [
            "schema_version",
            "mode",
            "profile",
            "content",
            "verdict",
            "score",
            "findings",
            "stats",
            "judge_error"
        ]
    })
}

fn tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "get_evaluation_lens",
            "description": "Return this Clone-Self profile's evaluation lens: profile metadata, rubric criteria, thresholds, hard-fail labels, checks, plus self.md and persona.md. Call this first to understand how the owner evaluates content; it contains the local profile lens, so use it only with trusted agents.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            },
            "outputSchema": lens_output_schema()
        }),
        json!({
            "name": "evaluate_content",
            "description": "Evaluate content through this Clone-Self profile. judge='off' (default) uses deterministic rules only and returns NEEDS_JUDGE, REVISE or REJECT with score=null. judge='llm' calls the configured OpenAI-compatible judge and returns PASS, REVISE or REJECT with a Rust-recomputed score; judge failures fall back to a rule-only report with judge_error. Returns a Markdown or JSON report plus the structured report object.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "content": {
                        "type": "string",
                        "description": "The full text to evaluate."
                    },
                    "judge": {
                        "type": "string",
                        "enum": ["off", "llm"],
                        "default": "off",
                        "description": "off = deterministic rules only; llm = semantic judge using the server's judge environment variables."
                    },
                    "format": {
                        "type": "string",
                        "enum": ["markdown", "json"],
                        "default": "markdown",
                        "description": "Format of the primary text content in the tool result; structuredContent always carries the JSON report and Markdown format also includes a second JSON text item."
                    }
                },
                "required": ["content"],
                "additionalProperties": false
            },
            "outputSchema": report_output_schema()
        }),
    ]
}

fn evaluation_lens(profile: &Profile) -> Value {
    let criteria: Vec<Value> = profile
        .rubric
        .criteria
        .iter()
        .map(|criterion| {
            json!({
                "id": criterion.id,
                "label": criterion.label,
                "max": criterion.max
            })
        })
        .collect();
    let hard_fails: Vec<Value> = profile
        .rubric
        .hard_fails
        .iter()
        .map(|rule| {
            json!({
                "id": rule.id,
                "label": rule.label,
                "severity": rule.severity
            })
        })
        .collect();
    json!({
        "profile": {
            "name": profile.meta.name,
            "slug": profile.meta.slug,
            "version": profile.meta.version,
            "language": profile.meta.language,
            "updated": profile.meta.updated
        },
        "scope": {
            "evidence_entries": profile.evidence_index.evidence.len(),
            "sources": profile.evidence_index.sources.len()
        },
        "criteria": criteria,
        "thresholds": {
            "pass": profile.rubric.thresholds.pass,
            "revise": profile.rubric.thresholds.revise
        },
        "hard_fails": hard_fails,
        "checks": profile.rubric.checks,
        "rubric_guide": profile.rubric.body,
        "self_md": profile.self_md,
        "persona_md": profile.persona_md
    })
}

fn tool_success(structured: Value) -> Value {
    let text = serde_json::to_string_pretty(&structured).unwrap_or_else(|_| "{}".to_string());
    json!({
        "content": [{"type": "text", "text": text}],
        "structuredContent": structured,
        "isError": false
    })
}

fn tool_error(message: &str) -> Value {
    json!({
        "content": [{"type": "text", "text": message}],
        "isError": true
    })
}

fn evaluate_content_tool(profile: &Profile, arguments: &Value) -> Value {
    let Some(arguments) = arguments.as_object() else {
        return tool_error("Tool arguments must be an object");
    };
    for key in arguments.keys() {
        if !matches!(key.as_str(), "content" | "judge" | "format") {
            return tool_error("Unknown argument");
        }
    }
    let content = match arguments.get("content") {
        Some(Value::String(text)) if !text.trim().is_empty() => text.as_str(),
        Some(Value::String(_)) => return tool_error("Argument 'content' must not be empty"),
        Some(_) => return tool_error("Argument 'content' must be a string"),
        None => return tool_error("Missing required argument: content"),
    };
    let judge = match arguments.get("judge") {
        None | Some(Value::Null) => "off",
        Some(Value::String(value)) if value == "off" || value == "llm" => value.as_str(),
        _ => return tool_error("Argument 'judge' must be 'off' or 'llm'"),
    };
    let format = match arguments.get("format") {
        None | Some(Value::Null) => "markdown",
        Some(Value::String(value)) if value == "markdown" || value == "json" => value.as_str(),
        _ => return tool_error("Argument 'format' must be 'markdown' or 'json'"),
    };

    let content_name = "mcp-content";
    let report = match judge {
        "off" => rules_only_report(profile, content_name, content, None),
        "llm" => {
            match JudgeConfig::from_env().and_then(|config| call_judge(&config, profile, content)) {
                Ok(result) => judged_report(profile, content_name, content, result),
                Err(error) => rules_only_report(profile, content_name, content, Some(error)),
            }
        }
        _ => unreachable!("judge validated above"),
    };
    let structured = serde_json::to_value(&report).unwrap_or(Value::Null);
    let mut content_items = Vec::with_capacity(2);
    if format == "json" {
        let text = render_json(&report).unwrap_or_else(|_| "{}".to_string());
        content_items.push(json!({"type": "text", "text": text}));
    } else {
        content_items.push(json!({"type": "text", "text": render_markdown(&report)}));
        let json_text = render_json(&report).unwrap_or_else(|_| "{}".to_string());
        content_items.push(json!({"type": "text", "text": json_text}));
    }
    json!({
        "content": content_items,
        "structuredContent": structured,
        "isError": false
    })
}

fn error_response(id: Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {"code": code, "message": message}
    })
}

fn handle_tools_call(profile: &Profile, params: &Value) -> Result<Value, (i64, &'static str)> {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return Err((-32602, "Invalid params: missing tool name"));
    };
    let arguments = match params.get("arguments") {
        None | Some(Value::Null) => json!({}),
        Some(value) => value.clone(),
    };
    match name {
        "get_evaluation_lens" => {
            let Some(object) = arguments.as_object() else {
                return Ok(tool_error("Tool arguments must be an object"));
            };
            if !object.is_empty() {
                return Ok(tool_error("Unknown argument"));
            }
            Ok(tool_success(evaluation_lens(profile)))
        }
        "evaluate_content" => Ok(evaluate_content_tool(profile, &arguments)),
        _ => Err((-32602, "Unknown tool")),
    }
}

fn initialize_result(requested_version: Option<&str>) -> Value {
    json!({
        "protocolVersion": negotiate_protocol_version(requested_version),
        "capabilities": {
            "tools": {"listChanged": false}
        },
        "serverInfo": {
            "name": SERVER_NAME,
            "version": env!("CARGO_PKG_VERSION")
        },
        "instructions": "Local Clone-Self server. Call get_evaluation_lens once to load the owner's evaluation lens, then call evaluate_content for each piece of content. judge='off' is deterministic and never invents semantic scores; judge='llm' uses the server's configured judge env and falls back to rules-only with judge_error on failure. Never claim the result is written by the owner."
    })
}

pub fn handle_request(profile: &Profile, request: &Value) -> Option<Value> {
    let Some(object) = request.as_object() else {
        return Some(error_response(Value::Null, -32600, "Invalid Request"));
    };
    let request_id = object.get("id").cloned();
    if object.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Some(error_response(Value::Null, -32600, "Invalid Request"));
    }
    let Some(method) = object.get("method").and_then(Value::as_str) else {
        return Some(error_response(Value::Null, -32600, "Invalid Request"));
    };
    let Some(id) = request_id else {
        // Notifications never receive a response.
        return None;
    };
    let params = object.get("params").cloned().unwrap_or(Value::Null);
    let outcome: Result<Value, (i64, &'static str)> = match method {
        "initialize" => Ok(initialize_result(
            params.get("protocolVersion").and_then(Value::as_str),
        )),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tool_definitions()})),
        "tools/call" => handle_tools_call(profile, &params),
        _ => Err((-32601, "Method not found")),
    };
    Some(match outcome {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err((code, message)) => error_response(id, code, message),
    })
}

pub fn handle_line(profile: &Profile, line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let request: Value = match serde_json::from_str(trimmed) {
        Ok(value) => value,
        Err(_) => return Some(error_response(Value::Null, -32700, "Parse error").to_string()),
    };
    let response = handle_request(profile, &request)?;
    Some(serde_json::to_string(&response).unwrap_or_else(|_| {
        error_response(Value::Null, -32603, "Internal error").to_string()
    }))
}

pub fn serve_stdio(profile: &Profile) -> Result<(), String> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut input = stdin.lock();
    let mut output = io::BufWriter::new(stdout.lock());
    let mut line = String::new();
    loop {
        line.clear();
        let read = input
            .read_line(&mut line)
            .map_err(|error| format!("cannot read stdin: {error}"))?;
        if read == 0 {
            break;
        }
        if let Some(response) = handle_line(profile, &line) {
            writeln!(output, "{response}").map_err(|error| format!("cannot write stdout: {error}"))?;
            output
                .flush()
                .map_err(|error| format!("cannot flush stdout: {error}"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{validate_profile, Profile};
    use serde_json::{json, Value};
    use std::fs;
    use std::path::PathBuf;

    fn fixture_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
    }

    fn fixture_profile() -> Profile {
        validate_profile(&fixture_dir().join("profile")).expect("fixture profile validates")
    }

    fn fixture_content(name: &str) -> String {
        fs::read_to_string(fixture_dir().join("content").join(name)).expect("fixture content")
    }

    fn request(profile: &Profile, value: Value) -> Value {
        handle_request(profile, &value).expect("request should produce a response")
    }

    fn tools_call(profile: &Profile, id: u64, name: &str, arguments: Value) -> Value {
        request(
            profile,
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": "tools/call",
                "params": {"name": name, "arguments": arguments}
            }),
        )
    }

    #[test]
    fn negotiates_protocol_versions() {
        assert_eq!(negotiate_protocol_version(Some("2024-11-05")), "2024-11-05");
        assert_eq!(negotiate_protocol_version(Some("2025-03-26")), "2025-03-26");
        assert_eq!(negotiate_protocol_version(Some("2025-06-18")), "2025-06-18");
        assert_eq!(negotiate_protocol_version(Some("2099-01-01")), "2024-11-05");
        assert_eq!(negotiate_protocol_version(None), "2024-11-05");
        for version in SUPPORTED_PROTOCOL_VERSIONS {
            assert_eq!(negotiate_protocol_version(Some(version)), version);
        }
    }

    #[test]
    fn initialize_and_ping_return_expected_shapes() {
        let profile = fixture_profile();
        let init = request(
            &profile,
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2025-03-26",
                    "capabilities": {},
                    "clientInfo": {"name": "unit-test", "version": "1.0"}
                }
            }),
        );
        assert_eq!(init["jsonrpc"], "2.0");
        assert_eq!(init["id"], 1);
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(init["result"]["capabilities"]["tools"]["listChanged"], false);
        assert_eq!(init["result"]["serverInfo"]["name"], "clone-self");
        assert_eq!(init["result"]["serverInfo"]["version"], env!("CARGO_PKG_VERSION"));
        assert!(init["result"]["instructions"].as_str().is_some_and(|text| !text.is_empty()));

        let ping = request(&profile, json!({"jsonrpc": "2.0", "id": 2, "method": "ping"}));
        assert_eq!(ping["result"], json!({}));
    }

    #[test]
    fn notifications_produce_no_response() {
        let profile = fixture_profile();
        assert!(handle_request(
            &profile,
            &json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
        )
        .is_none());
        assert!(handle_request(
            &profile,
            &json!({"jsonrpc": "2.0", "method": "notifications/anything", "params": {}})
        )
        .is_none());
    }

    #[test]
    fn tools_list_exposes_exact_two_tools_and_schemas() {
        let profile = fixture_profile();
        let response = request(
            &profile,
            json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"}),
        );
        let tools = response["result"]["tools"].as_array().expect("tools array");
        assert_eq!(tools.len(), 2);
        let mut names: Vec<&str> = tools
            .iter()
            .map(|tool| tool["name"].as_str().expect("tool name"))
            .collect();
        names.sort_unstable();
        assert_eq!(names, vec!["evaluate_content", "get_evaluation_lens"]);

        let lens_tool = tools
            .iter()
            .find(|tool| tool["name"] == "get_evaluation_lens")
            .unwrap();
        assert_eq!(lens_tool["inputSchema"]["type"], "object");
        assert_eq!(lens_tool["inputSchema"]["additionalProperties"], false);
        assert_eq!(lens_tool["outputSchema"]["type"], "object");
        for field in [
            "profile",
            "scope",
            "criteria",
            "thresholds",
            "hard_fails",
            "checks",
            "rubric_guide",
            "self_md",
            "persona_md",
        ] {
            assert!(
                lens_tool["outputSchema"]["required"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(field)),
                "lens outputSchema missing {field}"
            );
        }

        let eval_tool = tools
            .iter()
            .find(|tool| tool["name"] == "evaluate_content")
            .unwrap();
        let schema = &eval_tool["inputSchema"];
        assert_eq!(schema["type"], "object");
        assert_eq!(schema["required"], json!(["content"]));
        assert_eq!(schema["additionalProperties"], false);
        assert_eq!(schema["properties"]["content"]["type"], "string");
        assert_eq!(schema["properties"]["judge"]["enum"], json!(["off", "llm"]));
        assert_eq!(schema["properties"]["judge"]["default"], "off");
        assert_eq!(schema["properties"]["format"]["enum"], json!(["markdown", "json"]));
        assert_eq!(schema["properties"]["format"]["default"], "markdown");
        assert_eq!(eval_tool["outputSchema"]["type"], "object");
        for field in [
            "schema_version",
            "mode",
            "profile",
            "content",
            "verdict",
            "score",
            "findings",
            "stats",
            "judge_error",
        ] {
            assert!(
                eval_tool["outputSchema"]["required"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(field)),
                "eval outputSchema missing {field}"
            );
        }
    }

    #[test]
    fn lens_tool_returns_rubric_and_scope_without_private_internals() {
        let profile = fixture_profile();
        let response = tools_call(&profile, 4, "get_evaluation_lens", json!({}));
        let result = &response["result"];
        assert_eq!(result["isError"], false);
        let text = result["content"][0]["text"].as_str().expect("text content");
        assert!(text.contains("Giọng & cách diễn đạt"), "{text}");

        let lens = &result["structuredContent"];
        assert_eq!(lens["profile"]["slug"], "demo-self");
        assert!(lens["profile"].get("owner").is_none());
        assert!(lens["profile"].get("owner_name").is_none());
        assert_eq!(lens["scope"]["evidence_entries"], 3);
        assert_eq!(lens["scope"]["sources"], 1);
        assert_eq!(lens["criteria"].as_array().unwrap().len(), 4);
        assert_eq!(lens["thresholds"]["pass"], 80);
        assert_eq!(lens["thresholds"]["revise"], 60);
        let hard_fails = lens["hard_fails"].as_array().unwrap();
        assert_eq!(hard_fails.len(), 3);
        assert!(hard_fails.iter().all(|rule| rule.get("patterns").is_none()));
        assert!(lens["self_md"].as_str().unwrap().contains("Demo-self"));
        assert!(lens["persona_md"].as_str().unwrap().contains("Honesty boundaries"));
        assert!(!lens["rubric_guide"].as_str().unwrap().is_empty());

        let serialized = serde_json::to_string(lens).unwrap();
        for forbidden in ["Demo Owner", "(?i)", r"C:\private", "demo-notes.md"] {
            assert!(!serialized.contains(forbidden), "lens leaked {forbidden:?}");
            assert!(!text.contains(forbidden), "lens text leaked {forbidden:?}");
        }
    }

    #[test]
    fn evaluate_content_offline_matches_engine() {
        let profile = fixture_profile();
        for (index, (file, expected_verdict)) in [
            ("pass.md", "NEEDS_JUDGE"),
            ("revise.md", "REVISE"),
            ("reject.md", "REJECT"),
        ]
        .into_iter()
        .enumerate()
        {
            let content = fixture_content(file);
            let response = tools_call(
                &profile,
                10 + index as u64,
                "evaluate_content",
                json!({"content": content, "judge": "off", "format": "markdown"}),
            );
            let result = &response["result"];
            assert_eq!(result["isError"], false, "{file}: {result}");
            let report = &result["structuredContent"];
            assert_eq!(report["verdict"], expected_verdict, "{file}");
            assert_eq!(report["mode"], "rules_only", "{file}");
            assert!(report["score"].is_null(), "{file}");
            let items = result["content"].as_array().expect("content items");
            assert_eq!(items.len(), 2, "{file}: markdown + JSON text items");
            let text = items[0]["text"].as_str().unwrap();
            assert!(text.contains(expected_verdict), "{file}: {text}");
            let json_text = items[1]["text"].as_str().unwrap();
            let parsed: Value = serde_json::from_str(json_text).expect("second item JSON");
            assert_eq!(&parsed, report, "{file}: JSON text must match structuredContent");
            if file == "revise.md" {
                assert!(report["findings"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|finding| finding["id"] == "clickbait"));
            }
            if file == "reject.md" {
                assert!(report["findings"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|finding| finding["id"] == "guaranteed_result"));
            }
        }
    }

    #[test]
    fn evaluate_content_json_format_matches_structured_report() {
        let profile = fixture_profile();
        let response = tools_call(
            &profile,
            20,
            "evaluate_content",
            json!({"content": fixture_content("pass.md"), "judge": "off", "format": "json"}),
        );
        let result = &response["result"];
        assert_eq!(result["isError"], false);
        let items = result["content"].as_array().unwrap();
        assert_eq!(items.len(), 1, "json format returns one JSON text item");
        let text = items[0]["text"].as_str().unwrap();
        let parsed: Value = serde_json::from_str(text).expect("JSON text");
        assert_eq!(&parsed, &result["structuredContent"]);
        assert_eq!(parsed["verdict"], "NEEDS_JUDGE");
    }

    #[test]
    fn omitted_or_null_arguments_and_schema_enforcement() {
        let profile = fixture_profile();

        let omitted = request(
            &profile,
            json!({
                "jsonrpc": "2.0",
                "id": 25,
                "method": "tools/call",
                "params": {"name": "get_evaluation_lens"}
            }),
        );
        assert_eq!(omitted["result"]["isError"], false, "{omitted}");

        let null = tools_call(&profile, 25, "get_evaluation_lens", Value::Null);
        assert_eq!(null["result"]["isError"], false, "{null}");

        for (label, arguments) in [
            ("extra key", json!({"unexpected": true})),
            ("non-object", json!("text")),
        ] {
            let response = tools_call(&profile, 26, "get_evaluation_lens", arguments);
            let result = &response["result"];
            assert_eq!(result["isError"], true, "{label}: {response}");
            assert!(result["structuredContent"].is_null(), "{label}: {response}");
        }

        let null_eval = tools_call(&profile, 27, "evaluate_content", Value::Null);
        assert_eq!(null_eval["result"]["isError"], true);
        assert!(null_eval["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Missing required argument: content"));

        let unknown_key = tools_call(
            &profile,
            28,
            "evaluate_content",
            json!({"content": "Nội dung đủ dài.", "SECRET-ARG-KEY": "SECRET-ARG-VALUE"}),
        );
        assert_eq!(unknown_key["result"]["isError"], true);
        let unknown_text = unknown_key["result"]["content"][0]["text"].as_str().unwrap();
        assert!(unknown_text.contains("Unknown argument"), "{unknown_text}");
        assert!(!unknown_text.contains("SECRET-ARG"), "{unknown_text}");
    }

    #[test]
    fn evaluate_content_rejects_bad_arguments_as_tool_errors() {
        let profile = fixture_profile();
        for (label, arguments) in [
            ("missing content", json!({})),
            ("empty content", json!({"content": "   \n"})),
            ("non-string content", json!({"content": 42})),
            ("invalid judge", json!({"content": "Nội dung đủ dài.", "judge": "maybe"})),
            ("invalid format", json!({"content": "Nội dung đủ dài.", "format": "xml"})),
        ] {
            let response = tools_call(&profile, 30, "evaluate_content", arguments);
            let result = &response["result"];
            assert_eq!(result["isError"], true, "{label}: {response}");
            assert!(
                result["content"][0]["text"].as_str().is_some_and(|text| !text.is_empty()),
                "{label}: {response}"
            );
        }

        let non_object = tools_call(&profile, 31, "evaluate_content", json!("not an object"));
        assert_eq!(non_object["result"]["isError"], true);
    }

    #[test]
    fn jsonrpc_errors_are_mapped() {
        let profile = fixture_profile();

        let unknown_method = request(
            &profile,
            json!({"jsonrpc": "2.0", "id": 40, "method": "does/not/exist"}),
        );
        assert_eq!(unknown_method["error"]["code"], -32601);

        let unknown_tool = tools_call(&profile, 41, "unknown_tool", json!({}));
        assert_eq!(unknown_tool["error"]["code"], -32602);

        for bad in [
            json!({"jsonrpc": "2.0", "id": 42}),
            json!({"jsonrpc": "2.0", "id": 43, "method": 123}),
            json!({"jsonrpc": "2.0"}),
            json!({"jsonrpc": "2.0", "method": 123}),
            json!("not an object"),
        ] {
            let response = handle_request(&profile, &bad).expect("invalid request should respond");
            assert_eq!(response["error"]["code"], -32600, "{bad} -> {response}");
            assert!(response["id"].is_null(), "{bad} -> {response}");
        }

        assert!(handle_line(&profile, "   ").is_none());
        let parse_error = handle_line(&profile, "{not valid json").expect("parse error response");
        let parsed: Value = serde_json::from_str(&parse_error).unwrap();
        assert_eq!(parsed["error"]["code"], -32700);
        assert!(parsed["id"].is_null());
    }
}
