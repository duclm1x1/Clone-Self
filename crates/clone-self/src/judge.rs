//! Optional OpenAI-compatible semantic judge.

use crate::profile::Profile;
use crate::rubric::Severity;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::env;
use std::time::Duration;

const SYSTEM_PROMPT: &str = include_str!("../prompts/judge_system.md");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JudgeConfig {
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
    pub timeout_secs: u64,
    pub extra_headers: Vec<(String, String)>,
}

fn is_valid_header_name(name: &str) -> bool {
    !name.is_empty()
        && name.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(
                    byte,
                    b'!' | b'#' | b'$' | b'%' | b'&' | b'\'' | b'*' | b'+' | b'-' | b'.' | b'^'
                        | b'_' | b'`' | b'|' | b'~'
                )
        })
}

fn parse_extra_headers(raw: &str) -> Result<Vec<(String, String)>, String> {
    let value: Value = serde_json::from_str(raw).map_err(|_| {
        "CLONE_SELF_JUDGE_EXTRA_HEADERS must be a JSON object mapping header names to string values"
            .to_string()
    })?;
    let Some(object) = value.as_object() else {
        return Err(
            "CLONE_SELF_JUDGE_EXTRA_HEADERS must be a JSON object mapping header names to string values"
                .to_string(),
        );
    };
    let mut headers = Vec::with_capacity(object.len());
    for (name, raw_value) in object {
        if !is_valid_header_name(name) {
            return Err(
                "CLONE_SELF_JUDGE_EXTRA_HEADERS contains an invalid header name".to_string(),
            );
        }
        if name.eq_ignore_ascii_case("authorization") {
            return Err(
                "CLONE_SELF_JUDGE_EXTRA_HEADERS must not set Authorization; use CLONE_SELF_JUDGE_API_KEY"
                    .to_string(),
            );
        }
        let Some(text) = raw_value.as_str() else {
            return Err(format!(
                "CLONE_SELF_JUDGE_EXTRA_HEADERS entry '{name}' value must be a string"
            ));
        };
        if text.is_empty() {
            return Err(format!(
                "CLONE_SELF_JUDGE_EXTRA_HEADERS entry '{name}' value must not be empty"
            ));
        }
        if text.bytes().any(|byte| !(0x20..=0x7E).contains(&byte)) {
            return Err(format!(
                "CLONE_SELF_JUDGE_EXTRA_HEADERS entry '{name}' has an invalid value"
            ));
        }
        headers.push((name.clone(), text.to_string()));
    }
    Ok(headers)
}

impl JudgeConfig {
    pub fn from_env() -> Result<Self, String> {
        let base_url = env::var("CLONE_SELF_JUDGE_BASE_URL")
            .unwrap_or_default()
            .trim()
            .to_string();
        if base_url.is_empty() {
            return Err("missing CLONE_SELF_JUDGE_BASE_URL".to_string());
        }
        if !(base_url.starts_with("http://") || base_url.starts_with("https://")) {
            return Err(
                "CLONE_SELF_JUDGE_BASE_URL must start with http:// or https://".to_string(),
            );
        }
        let model = env::var("CLONE_SELF_JUDGE_MODEL")
            .unwrap_or_default()
            .trim()
            .to_string();
        if model.is_empty() {
            return Err("missing CLONE_SELF_JUDGE_MODEL".to_string());
        }
        let api_key = match env::var("CLONE_SELF_JUDGE_API_KEY") {
            Ok(value) => {
                let trimmed = value.trim();
                if trimmed.is_empty() {
                    None
                } else if trimmed.bytes().any(|byte| !(0x21..=0x7E).contains(&byte)) {
                    return Err("CLONE_SELF_JUDGE_API_KEY contains invalid characters".to_string());
                } else {
                    Some(trimmed.to_string())
                }
            }
            Err(_) => None,
        };
        let timeout_secs = match env::var("CLONE_SELF_JUDGE_TIMEOUT_SECS") {
            Ok(value) if !value.trim().is_empty() => {
                let parsed = value.trim().parse::<u64>().map_err(|_| {
                    "CLONE_SELF_JUDGE_TIMEOUT_SECS must be a positive integer".to_string()
                })?;
                if parsed == 0 {
                    return Err("CLONE_SELF_JUDGE_TIMEOUT_SECS must be greater than 0".to_string());
                }
                parsed
            }
            _ => 60,
        };
        let extra_headers = match env::var("CLONE_SELF_JUDGE_EXTRA_HEADERS") {
            Ok(raw) if !raw.trim().is_empty() => parse_extra_headers(raw.trim())?,
            _ => Vec::new(),
        };
        Ok(Self {
            base_url,
            model,
            api_key,
            timeout_secs,
            extra_headers,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct JudgeCriterion {
    pub id: String,
    pub score: u32,
    pub reason: String,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct JudgeHardFail {
    pub id: String,
    pub reason: String,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct JudgeResult {
    pub criteria: Vec<JudgeCriterion>,
    #[serde(default)]
    pub hard_fails: Vec<JudgeHardFail>,
}

#[derive(Debug, Deserialize)]
struct RawJudge {
    criteria: Vec<RawCriterion>,
    #[serde(default)]
    hard_fails: Vec<RawHardFail>,
}

#[derive(Debug, Deserialize)]
struct RawCriterion {
    id: String,
    score: i64,
    reason: String,
    evidence: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct RawHardFail {
    id: String,
    reason: String,
    evidence: Vec<String>,
}

fn severity_label(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical => "critical",
        Severity::Warning => "warning",
    }
}

fn normalize_for_match(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn quote_is_grounded(normalized_content: &str, quote: &str) -> bool {
    let normalized_quote = normalize_for_match(quote);
    !normalized_quote.is_empty() && normalized_content.contains(&normalized_quote)
}

fn extract_json_object(raw: &str) -> Result<&str, String> {
    let start = raw
        .find('{')
        .ok_or_else(|| "judge response does not contain a JSON object".to_string())?;
    let end = raw
        .rfind('}')
        .ok_or_else(|| "judge response does not contain a closing }".to_string())?;
    if end < start {
        return Err("judge response has an invalid JSON object range".to_string());
    }
    Ok(&raw[start..=end])
}

pub fn build_user_prompt(profile: &Profile, content: &str) -> String {
    let criteria = profile
        .rubric
        .criteria
        .iter()
        .map(|criterion| {
            format!(
                "- {} (`{}`): tối đa {} điểm",
                criterion.label, criterion.id, criterion.max
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let hard_fails = if profile.rubric.hard_fails.is_empty() {
        "- (không có)".to_string()
    } else {
        profile
            .rubric
            .hard_fails
            .iter()
            .map(|rule| {
                format!(
                    "- {} (`{}`) [{}]",
                    rule.label,
                    rule.id,
                    severity_label(rule.severity)
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    format!(
        "HỒ SƠ: {name} (`{slug}` v{version})\n\n## self.md\n{self_md}\n\n## persona.md\n{persona_md}\n\n## Tiêu chí chấm điểm\n{criteria}\n\n## Hard-fail của rubric\n{hard_fails}\n\n## Nội dung cần đánh giá\n<<<CONTENT\n{content}\nCONTENT>>>\n\nTrả về đúng một JSON object theo schema. Chỉ trích dẫn nguyên văn từ phần CONTENT.",
        name = profile.meta.name,
        slug = profile.meta.slug,
        version = profile.meta.version,
        self_md = profile.self_md.trim(),
        persona_md = profile.persona_md.trim(),
        criteria = criteria,
        hard_fails = hard_fails,
        content = content,
    )
}

pub fn parse_judge_content(
    raw: &str,
    profile: &Profile,
    content: &str,
) -> Result<JudgeResult, String> {
    let json_text = extract_json_object(raw)?;
    let parsed: RawJudge = serde_json::from_str(json_text)
        .map_err(|_| "judge JSON does not match schema".to_string())?;

    let normalized_content = normalize_for_match(content);
    let mut errors = Vec::new();
    let mut seen_criteria = HashSet::new();
    let mut criteria_by_id: HashMap<&str, &RawCriterion> = HashMap::new();

    for raw_criterion in &parsed.criteria {
        let Some(expected) = profile
            .rubric
            .criteria
            .iter()
            .find(|criterion| criterion.id == raw_criterion.id)
        else {
            errors.push(format!("unknown criterion '{}'", raw_criterion.id));
            continue;
        };
        if !seen_criteria.insert(raw_criterion.id.as_str()) {
            errors.push(format!("duplicate criterion '{}'", raw_criterion.id));
            continue;
        }
        if raw_criterion.score < 0 || raw_criterion.score > expected.max as i64 {
            errors.push(format!(
                "criterion '{}' score {} is outside 0..={}",
                raw_criterion.id, raw_criterion.score, expected.max
            ));
        }
        if raw_criterion.reason.trim().is_empty() {
            errors.push(format!(
                "criterion '{}' reason must not be empty",
                raw_criterion.id
            ));
        }
        if raw_criterion.evidence.is_empty() {
            errors.push(format!(
                "criterion '{}' evidence must not be empty",
                raw_criterion.id
            ));
        }
        for (index, quote) in raw_criterion.evidence.iter().enumerate() {
            if !quote_is_grounded(&normalized_content, quote) {
                errors.push(format!(
                    "criterion '{}' evidence #{} is not grounded in content",
                    raw_criterion.id,
                    index + 1
                ));
            }
        }
        criteria_by_id.insert(raw_criterion.id.as_str(), raw_criterion);
    }
    for expected in &profile.rubric.criteria {
        if !seen_criteria.contains(expected.id.as_str()) {
            errors.push(format!("missing criterion '{}'", expected.id));
        }
    }

    let mut seen_hard_fails = HashSet::new();
    let mut hard_fails = Vec::new();
    for raw_hard_fail in &parsed.hard_fails {
        if !profile
            .rubric
            .hard_fails
            .iter()
            .any(|rule| rule.id == raw_hard_fail.id)
        {
            errors.push(format!("unknown hard_fail '{}'", raw_hard_fail.id));
            continue;
        }
        if !seen_hard_fails.insert(raw_hard_fail.id.as_str()) {
            errors.push(format!("duplicate hard_fail '{}'", raw_hard_fail.id));
            continue;
        }
        if raw_hard_fail.reason.trim().is_empty() {
            errors.push(format!(
                "hard-fail '{}' reason must not be empty",
                raw_hard_fail.id
            ));
        }
        if raw_hard_fail.evidence.is_empty() {
            errors.push(format!(
                "hard-fail '{}' evidence must not be empty",
                raw_hard_fail.id
            ));
        }
        for (index, quote) in raw_hard_fail.evidence.iter().enumerate() {
            if !quote_is_grounded(&normalized_content, quote) {
                errors.push(format!(
                    "hard-fail '{}' evidence #{} is not grounded in content",
                    raw_hard_fail.id,
                    index + 1
                ));
            }
        }
        hard_fails.push(JudgeHardFail {
            id: raw_hard_fail.id.clone(),
            reason: raw_hard_fail.reason.trim().to_string(),
            evidence: raw_hard_fail.evidence.clone(),
        });
    }

    if !errors.is_empty() {
        return Err(errors.join("; "));
    }

    let mut criteria = Vec::with_capacity(profile.rubric.criteria.len());
    for expected in &profile.rubric.criteria {
        let raw_criterion = criteria_by_id
            .get(expected.id.as_str())
            .ok_or_else(|| format!("missing criterion '{}'", expected.id))?;
        criteria.push(JudgeCriterion {
            id: raw_criterion.id.clone(),
            score: raw_criterion.score as u32,
            reason: raw_criterion.reason.trim().to_string(),
            evidence: raw_criterion.evidence.clone(),
        });
    }

    Ok(JudgeResult {
        criteria,
        hard_fails,
    })
}

fn endpoint(base_url: &str) -> String {
    let trimmed = base_url.trim_end_matches('/');
    if trimmed.ends_with("/chat/completions") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/chat/completions")
    }
}

fn judge_request_error(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(code, _) => format!("judge request failed: HTTP status {code}"),
        ureq::Error::Transport(transport) => match transport.kind() {
            ureq::ErrorKind::BadHeader => "judge request failed: invalid HTTP header".to_string(),
            ureq::ErrorKind::InvalidUrl => "judge request failed: invalid URL".to_string(),
            kind => format!("judge request failed: {kind}"),
        },
    }
}

pub fn call_judge(cfg: &JudgeConfig, profile: &Profile, content: &str) -> Result<JudgeResult, String> {
    let url = endpoint(&cfg.base_url);
    let body = json!({
        "model": cfg.model,
        "temperature": 0,
        "messages": [
            {"role": "system", "content": SYSTEM_PROMPT},
            {"role": "user", "content": build_user_prompt(profile, content)}
        ]
    });
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(cfg.timeout_secs))
        .build();
    let mut request = agent.post(&url);
    for (name, value) in &cfg.extra_headers {
        request = request.set(name, value);
    }
    request = request
        .set("Content-Type", "application/json")
        .set("Accept", "application/json");
    if let Some(api_key) = cfg.api_key.as_deref().filter(|key| !key.is_empty()) {
        request = request.set("Authorization", &format!("Bearer {api_key}"));
    }
    let response = request
        .send_string(&body.to_string())
        .map_err(judge_request_error)?;
    let response_text = response
        .into_string()
        .map_err(|_| "cannot read judge response".to_string())?;
    let envelope: Value = serde_json::from_str(&response_text)
        .map_err(|_| "judge response is not valid JSON".to_string())?;
    let content_text = envelope
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .ok_or_else(|| "judge response is missing choices[0].message.content".to_string())?;
    parse_judge_content(content_text, profile, content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_appends_chat_completions_once() {
        assert_eq!(
            endpoint("https://example.test/v1/"),
            "https://example.test/v1/chat/completions"
        );
        assert_eq!(
            endpoint("https://example.test/v1/chat/completions"),
            "https://example.test/v1/chat/completions"
        );
    }

    #[test]
    fn quote_grounding_normalizes_case_and_whitespace() {
        let content = normalize_for_match("Một   Ý\nDuy Nhất");
        assert!(quote_is_grounded(&content, "một ý duy nhất"));
        assert!(quote_is_grounded(&content, "MỘT\tÝ DUY NHẤT"));
        assert!(!quote_is_grounded(&content, "   "));
        assert!(!quote_is_grounded(&content, "không có"));
    }

    #[test]
    fn extract_json_handles_fences_and_rejects_missing_braces() {
        assert_eq!(extract_json_object("```json\n{\"a\":1}\n```").unwrap(), "{\"a\":1}");
        assert!(extract_json_object("no object").is_err());
        assert!(extract_json_object("}{").is_err());
    }

    #[test]
    fn parse_extra_headers_accepts_valid_object() {
        let headers =
            parse_extra_headers(r#"{"x-test-header":"abc","User-Agent":"clone-self-test"}"#)
                .unwrap();
        assert_eq!(
            headers,
            vec![
                ("User-Agent".to_string(), "clone-self-test".to_string()),
                ("x-test-header".to_string(), "abc".to_string()),
            ]
        );
        assert!(parse_extra_headers("{}").unwrap().is_empty());
    }

    #[test]
    fn parse_extra_headers_rejects_non_ascii_and_control_values() {
        for (raw, name) in [
            (r#"{"x-test":"SECRET-HEADER-é"}"#, "x-test"),
            (r#"{"x-test":"SECRET-HEADER-Ω"}"#, "x-test"),
            (r#"{"x-test":"SECRET-HEADER-\u0007"}"#, "x-test"),
        ] {
            let error = parse_extra_headers(raw).unwrap_err();
            assert!(error.contains(name), "{error}");
            assert!(error.contains("invalid value"), "{error}");
            assert!(!error.contains("SECRET-HEADER"), "{error}");
            assert!(!error.contains('é'), "{error}");
            assert!(!error.contains('Ω'), "{error}");
        }
    }

    #[test]
    fn parse_extra_headers_rejects_invalid_inputs_without_echoing_values() {
        for bad_json in ["not json SECRET-RAW", "[]", "\"SECRET-STRING\""] {
            let error = parse_extra_headers(bad_json).unwrap_err();
            assert!(!error.contains("SECRET"), "{error}");
        }

        let bad_name = parse_extra_headers(r#"{"bad name":"SECRET-HEADER-VALUE"}"#).unwrap_err();
        assert!(bad_name.contains("invalid header name"), "{bad_name}");
        assert!(!bad_name.contains("SECRET-HEADER-VALUE"), "{bad_name}");

        for header in ["authorization", "AUTHORIZATION", "Authorization"] {
            let raw = format!(r#"{{"{header}":"Bearer SECRET-AUTH"}}"#);
            let error = parse_extra_headers(&raw).unwrap_err();
            assert!(error.contains("Authorization"), "{error}");
            assert!(!error.contains("SECRET-AUTH"), "{error}");
        }

        let non_string = parse_extra_headers(r#"{"x-test":123}"#).unwrap_err();
        assert!(non_string.contains("x-test"), "{non_string}");
        assert!(non_string.contains("must be a string"), "{non_string}");

        let empty = parse_extra_headers(r#"{"x-test":""}"#).unwrap_err();
        assert!(empty.contains("x-test") && empty.contains("must not be empty"), "{empty}");

        let crlf =
            parse_extra_headers(r#"{"x-test":"SECRET-HEADER-VALUE\r\nInjected: 1"}"#).unwrap_err();
        assert!(crlf.contains("x-test"), "{crlf}");
        assert!(!crlf.contains("SECRET-HEADER-VALUE"), "{crlf}");
        assert!(!crlf.contains("Injected"), "{crlf}");
    }
}
