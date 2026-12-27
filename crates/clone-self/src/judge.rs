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
        let api_key = env::var("CLONE_SELF_JUDGE_API_KEY")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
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
        Ok(Self {
            base_url,
            model,
            api_key,
            timeout_secs,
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
        .map_err(|error| format!("judge JSON does not match schema: {error}"))?;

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
        for quote in &raw_criterion.evidence {
            if !quote_is_grounded(&normalized_content, quote) {
                errors.push(format!(
                    "criterion '{}' evidence quote is not grounded in content: \"{}\"",
                    raw_criterion.id,
                    quote.replace('\n', " ")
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
        for quote in &raw_hard_fail.evidence {
            if !quote_is_grounded(&normalized_content, quote) {
                errors.push(format!(
                    "hard-fail '{}' evidence quote is not grounded in content: \"{}\"",
                    raw_hard_fail.id,
                    quote.replace('\n', " ")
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
    let mut request = agent
        .post(&url)
        .set("Content-Type", "application/json")
        .set("Accept", "application/json");
    if let Some(api_key) = cfg.api_key.as_deref().filter(|key| !key.is_empty()) {
        request = request.set("Authorization", &format!("Bearer {api_key}"));
    }
    let response = request
        .send_string(&body.to_string())
        .map_err(|error| format!("judge request failed: {error}"))?;
    let response_text = response
        .into_string()
        .map_err(|error| format!("cannot read judge response: {error}"))?;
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
}
