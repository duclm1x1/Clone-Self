//! Rubric parsing, validation, and regex compilation.

use crate::sensitive::redact_sensitive;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const RUBRIC_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Rubric {
    pub schema_version: u32,
    pub thresholds: Thresholds,
    pub criteria: Vec<Criterion>,
    pub hard_fails: Vec<HardFailRule>,
    #[serde(default)]
    pub checks: Checks,
    #[serde(skip)]
    pub body: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Thresholds {
    pub pass: u32,
    pub revise: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Criterion {
    pub id: String,
    pub label: String,
    pub max: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct HardFailRule {
    pub id: String,
    pub label: String,
    pub severity: Severity,
    pub patterns: Vec<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Critical,
    Warning,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Default)]
pub struct Checks {
    #[serde(default)]
    pub min_words: Option<usize>,
    #[serde(default)]
    pub max_avg_sentence_words: Option<f64>,
    #[serde(default)]
    pub max_emoji: Option<usize>,
    #[serde(default)]
    pub require_action_markers: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CompiledHardFail {
    pub rule: HardFailRule,
    pub regexes: Vec<Regex>,
}

#[derive(Debug, Clone)]
pub struct CompiledRules {
    pub hard_fails: Vec<CompiledHardFail>,
    pub checks: Checks,
}

pub(crate) fn normalize_text(text: &str) -> String {
    text.trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n")
}

pub fn parse_rubric_md(text: &str) -> Result<Rubric, Vec<String>> {
    let normalized = normalize_text(text);
    let lines: Vec<&str> = normalized.lines().collect();
    if lines.first().map(|line| line.trim_end()) != Some("---") {
        return Err(vec![
            "rubric.md: missing YAML frontmatter starting with ---".to_string(),
        ]);
    }
    let Some(end) = (1..lines.len()).find(|&index| lines[index].trim_end() == "---") else {
        return Err(vec![
            "rubric.md: missing closing --- for YAML frontmatter".to_string(),
        ]);
    };
    let yaml = lines[1..end].join("\n");
    let mut rubric: Rubric = serde_yaml::from_str(&yaml).map_err(|error| {
        vec![format!(
            "rubric.md: invalid YAML frontmatter: {}",
            redact_sensitive(&error.to_string())
        )]
    })?;
    rubric.body = lines[end + 1..].join("\n").trim().to_string();
    Ok(rubric)
}

pub fn validate_rubric(rubric: &Rubric) -> Vec<String> {
    let mut errors = Vec::new();
    let slug = Regex::new(r"^[a-z][a-z0-9_]*$").expect("valid id regex");

    if rubric.schema_version != RUBRIC_SCHEMA_VERSION {
        errors.push(format!(
            "rubric.md: unsupported schema_version {} (expected {})",
            rubric.schema_version, RUBRIC_SCHEMA_VERSION
        ));
    }

    if !(1..=100).contains(&rubric.thresholds.pass) {
        errors.push("rubric.md: threshold pass must be in 1..=100".to_string());
    }
    if !(1..=100).contains(&rubric.thresholds.revise) {
        errors.push("rubric.md: threshold revise must be in 1..=100".to_string());
    }
    if rubric.thresholds.pass <= rubric.thresholds.revise {
        errors.push("rubric.md: threshold pass must be greater than revise".to_string());
    }

    if rubric.criteria.is_empty() {
        errors.push("rubric.md: at least one criterion is required".to_string());
    }
    let mut criterion_ids = HashSet::new();
    let mut criterion_total = 0u32;
    for (index, criterion) in rubric.criteria.iter().enumerate() {
        let position = index + 1;
        let safe_id = redact_sensitive(&criterion.id);
        if !slug.is_match(&criterion.id) {
            errors.push(format!(
                "rubric.md: criterion #{position} id '{safe_id}' must match ^[a-z][a-z0-9_]*$"
            ));
        }
        if !criterion_ids.insert(criterion.id.as_str()) {
            errors.push(format!(
                "rubric.md: duplicate criterion id '{safe_id}'"
            ));
        }
        if criterion.label.trim().is_empty() {
            errors.push(format!(
                "rubric.md: criterion '{safe_id}' label must not be empty"
            ));
        }
        if criterion.max == 0 {
            errors.push(format!(
                "rubric.md: criterion '{safe_id}' max must be greater than 0"
            ));
        }
        criterion_total = criterion_total.saturating_add(criterion.max);
    }
    if criterion_total != 100 {
        errors.push(format!(
            "rubric.md: criteria max points must sum to 100 (got {criterion_total})"
        ));
    }

    let mut hard_fail_ids = HashSet::new();
    for (index, rule) in rubric.hard_fails.iter().enumerate() {
        let position = index + 1;
        let safe_id = redact_sensitive(&rule.id);
        if !slug.is_match(&rule.id) {
            errors.push(format!(
                "rubric.md: hard_fail #{position} id '{safe_id}' must match ^[a-z][a-z0-9_]*$"
            ));
        }
        if !hard_fail_ids.insert(rule.id.as_str()) {
            errors.push(format!("rubric.md: duplicate hard_fail id '{safe_id}'"));
        }
        if rule.label.trim().is_empty() {
            errors.push(format!(
                "rubric.md: hard_fail '{safe_id}' label must not be empty"
            ));
        }
    }

    if let Some(min_words) = rubric.checks.min_words {
        if min_words == 0 {
            errors.push("rubric.md: checks.min_words must be greater than 0".to_string());
        }
    }
    if let Some(max_avg) = rubric.checks.max_avg_sentence_words {
        if !max_avg.is_finite() || max_avg <= 0.0 {
            errors.push(
                "rubric.md: checks.max_avg_sentence_words must be a finite number greater than 0"
                    .to_string(),
            );
        }
    }
    for (index, marker) in rubric.checks.require_action_markers.iter().enumerate() {
        if marker.trim().is_empty() {
            errors.push(format!(
                "rubric.md: checks.require_action_markers[{index}] must not be empty"
            ));
        }
    }

    if let Err(regex_errors) = compile_rules(rubric) {
        errors.extend(regex_errors);
    }
    errors
}

pub fn compile_rules(rubric: &Rubric) -> Result<CompiledRules, Vec<String>> {
    let mut errors = Vec::new();
    let mut hard_fails = Vec::with_capacity(rubric.hard_fails.len());
    for rule in &rubric.hard_fails {
        let mut regexes = Vec::with_capacity(rule.patterns.len());
        for (index, pattern) in rule.patterns.iter().enumerate() {
            match Regex::new(pattern) {
                Ok(regex) => regexes.push(regex),
                Err(_) => errors.push(format!(
                    "rubric.md: hard_fail '{}' pattern #{} is not a valid regex",
                    redact_sensitive(&rule.id),
                    index + 1
                )),
            }
        }
        hard_fails.push(CompiledHardFail {
            rule: rule.clone(),
            regexes,
        });
    }
    if errors.is_empty() {
        Ok(CompiledRules {
            hard_fails,
            checks: rubric.checks.clone(),
        })
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = r#"---
schema_version: 1
thresholds:
  pass: 80
  revise: 60
criteria:
  - id: voice
    label: "Giọng"
    max: 50
  - id: values
    label: "Giá trị"
    max: 50
hard_fails:
  - id: clickbait
    label: "Giật tít"
    severity: warning
    patterns:
      - '(?i) sốc'
checks:
  min_words: 10
  max_avg_sentence_words: 25.5
  max_emoji: 2
  require_action_markers: ["thử"]
---

# Mô tả
"#;

    fn valid_rubric() -> Rubric {
        parse_rubric_md(VALID).unwrap()
    }

    #[test]
    fn parses_valid_rubric_and_body() {
        let rubric = valid_rubric();
        assert_eq!(rubric.criteria.len(), 2);
        assert_eq!(rubric.hard_fails[0].severity, Severity::Warning);
        assert_eq!(rubric.body, "# Mô tả");
        assert!(validate_rubric(&rubric).is_empty());
    }

    #[test]
    fn rejects_missing_frontmatter_and_unclosed_frontmatter() {
        assert!(parse_rubric_md("# No frontmatter").is_err());
        assert!(parse_rubric_md("---\nschema_version: 1\n").is_err());
    }

    #[test]
    fn rejects_unknown_severity_at_parse_time() {
        let text = VALID.replace("severity: warning", "severity: fatal");
        let error = parse_rubric_md(&text).unwrap_err().join("\n");
        assert!(error.contains("fatal") || error.contains("severity"), "{error}");
    }

    #[test]
    fn accepts_empty_patterns_and_reports_bad_regex() {
        let mut rubric = valid_rubric();
        rubric.hard_fails[0].patterns.clear();
        assert!(validate_rubric(&rubric).is_empty());

        rubric.hard_fails[0].patterns.push("(unclosed".to_string());
        let joined = validate_rubric(&rubric).join("\n");
        assert!(joined.contains("clickbait"), "{joined}");
        assert!(joined.contains("regex"), "{joined}");
    }

    #[test]
    fn reports_duplicate_criteria_and_wrong_sum() {
        let mut rubric = valid_rubric();
        rubric.criteria[1].id = "voice".to_string();
        rubric.criteria[1].max = 40;
        let joined = validate_rubric(&rubric).join("\n");
        assert!(joined.contains("duplicate criterion id 'voice'"), "{joined}");
        assert!(joined.contains("sum to 100"), "{joined}");
    }

    #[test]
    fn reports_bad_thresholds_checks_and_ids() {
        let mut rubric = valid_rubric();
        rubric.thresholds.pass = 55;
        rubric.checks.min_words = Some(0);
        rubric.checks.max_avg_sentence_words = Some(f64::NAN);
        rubric.checks.require_action_markers = vec!["  ".to_string()];
        rubric.hard_fails[0].id = "Bad ID".to_string();
        let joined = validate_rubric(&rubric).join("\n");
        assert!(joined.contains("pass must be greater than revise"), "{joined}");
        assert!(joined.contains("min_words"), "{joined}");
        assert!(joined.contains("max_avg_sentence_words"), "{joined}");
        assert!(joined.contains("require_action_markers[0]"), "{joined}");
        assert!(joined.contains("Bad ID"), "{joined}");
    }

    #[test]
    fn severity_serializes_lowercase() {
        assert_eq!(serde_json::to_string(&Severity::Critical).unwrap(), "\"critical\"");
        assert_eq!(serde_json::to_string(&Severity::Warning).unwrap(), "\"warning\"");
    }
}
