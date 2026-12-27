//! Deterministic text statistics and rubric rule checks.

use crate::rubric::{CompiledRules, Severity};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TextStats {
    pub chars: usize,
    pub words: usize,
    pub sentences: usize,
    pub paragraphs: usize,
    pub avg_sentence_words: f64,
    pub emoji_count: usize,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FindingSource {
    Rule,
    Judge,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Finding {
    pub id: String,
    pub label: String,
    pub severity: Severity,
    pub source: FindingSource,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
}

fn is_emoji(character: char) -> bool {
    matches!(
        character as u32,
        0x1F300..=0x1FAFF | 0x2600..=0x27BF | 0x1F1E6..=0x1F1FF
    )
}

fn round_two(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

pub fn compute_stats(content: &str) -> TextStats {
    let words = content.split_whitespace().count();
    let paragraphs = content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .count();
    let sentences = content
        .split(|character: char| matches!(character, '.' | '!' | '?' | '…' | '\n'))
        .filter(|piece| piece.chars().any(|character| character.is_alphanumeric()))
        .count();
    let avg_sentence_words = if sentences == 0 {
        0.0
    } else {
        round_two(words as f64 / sentences as f64)
    };
    TextStats {
        chars: content.chars().count(),
        words,
        sentences,
        paragraphs,
        avg_sentence_words,
        emoji_count: content.chars().filter(|character| is_emoji(*character)).count(),
    }
}

pub fn run_rule_checks(content: &str, stats: &TextStats, rules: &CompiledRules) -> Vec<Finding> {
    let mut findings = Vec::new();

    for hard_fail in &rules.hard_fails {
        let mut earliest: Option<(usize, String)> = None;
        for regex in &hard_fail.regexes {
            if let Some(found) = regex.find(content) {
                let better = earliest
                    .as_ref()
                    .map(|(start, _)| found.start() < *start)
                    .unwrap_or(true);
                if better {
                    earliest = Some((found.start(), found.as_str().to_string()));
                }
            }
        }
        if let Some((start, matched)) = earliest {
            let line_number = 1 + content[..start].matches('\n').count();
            let line_start = content[..start].rfind('\n').map(|index| index + 1).unwrap_or(0);
            let line_end = content[start..]
                .find('\n')
                .map(|offset| start + offset)
                .unwrap_or(content.len());
            let quote = content[line_start..line_end].trim().to_string();
            findings.push(Finding {
                id: hard_fail.rule.id.clone(),
                label: hard_fail.rule.label.clone(),
                severity: hard_fail.rule.severity,
                source: FindingSource::Rule,
                message: format!("Cụm từ khớp mẫu hard-fail: \"{matched}\""),
                line: Some(line_number),
                quote: Some(quote),
            });
        }
    }

    let checks = &rules.checks;
    if let Some(min_words) = checks.min_words {
        if stats.words < min_words {
            findings.push(Finding {
                id: "rule_min_words".to_string(),
                label: "Bài quá ngắn".to_string(),
                severity: Severity::Warning,
                source: FindingSource::Rule,
                message: format!(
                    "Bài có {} từ, dưới mức tối thiểu {} từ.",
                    stats.words, min_words
                ),
                line: None,
                quote: None,
            });
        }
    }
    if let Some(max_avg) = checks.max_avg_sentence_words {
        if stats.avg_sentence_words > max_avg {
            findings.push(Finding {
                id: "rule_long_sentences".to_string(),
                label: "Câu quá dài".to_string(),
                severity: Severity::Warning,
                source: FindingSource::Rule,
                message: format!(
                    "Độ dài câu trung bình {:.1} từ, vượt mức {:.1}.",
                    stats.avg_sentence_words, max_avg
                ),
                line: None,
                quote: None,
            });
        }
    }
    if let Some(max_emoji) = checks.max_emoji {
        if stats.emoji_count > max_emoji {
            findings.push(Finding {
                id: "rule_emoji_density".to_string(),
                label: "Quá nhiều emoji".to_string(),
                severity: Severity::Warning,
                source: FindingSource::Rule,
                message: format!(
                    "Bài có {} emoji, vượt mức {}.",
                    stats.emoji_count, max_emoji
                ),
                line: None,
                quote: None,
            });
        }
    }
    if !checks.require_action_markers.is_empty() {
        let lowered = content.to_lowercase();
        let has_action = checks
            .require_action_markers
            .iter()
            .any(|marker| lowered.contains(&marker.to_lowercase()));
        if !has_action {
            findings.push(Finding {
                id: "rule_missing_action".to_string(),
                label: "Thiếu bước hành động".to_string(),
                severity: Severity::Warning,
                source: FindingSource::Rule,
                message: format!(
                    "Không tìm thấy tín hiệu hành động nào trong danh sách: {}.",
                    checks.require_action_markers.join(", ")
                ),
                line: None,
                quote: None,
            });
        }
    }

    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rubric::{compile_rules, Checks, HardFailRule, Rubric, Thresholds};

    fn rules(patterns: &[&str], checks: Checks) -> CompiledRules {
        let rubric = Rubric {
            schema_version: 1,
            thresholds: Thresholds {
                pass: 80,
                revise: 60,
            },
            criteria: vec![],
            hard_fails: vec![HardFailRule {
                id: "blocked".to_string(),
                label: "Bị chặn".to_string(),
                severity: Severity::Critical,
                patterns: patterns.iter().map(|pattern| pattern.to_string()).collect(),
            }],
            checks,
            body: String::new(),
        };
        compile_rules(&rubric).unwrap()
    }

    #[test]
    fn stats_use_vietnamese_unicode_and_round_average() {
        let stats = compute_stats("Một hai. Ba bốn!\nNăm");
        assert_eq!(stats.words, 5);
        assert_eq!(stats.sentences, 3);
        assert_eq!(stats.paragraphs, 2);
        assert_eq!(stats.avg_sentence_words, 1.67);
        assert_eq!(stats.chars, "Một hai. Ba bốn!\nNăm".chars().count());
        assert_eq!(stats.emoji_count, 0);
    }

    #[test]
    fn stats_handle_empty_content_without_nan() {
        let stats = compute_stats("   \n");
        assert_eq!(stats.words, 0);
        assert_eq!(stats.sentences, 0);
        assert_eq!(stats.paragraphs, 0);
        assert_eq!(stats.avg_sentence_words, 0.0);
    }

    #[test]
    fn counts_emoji_in_supported_ranges() {
        let stats = compute_stats("ổn 😀😀😀😀 ❤️");
        assert_eq!(stats.emoji_count, 5);
    }

    #[test]
    fn structural_checks_trigger_in_order() {
        let checks = Checks {
            min_words: Some(25),
            max_avg_sentence_words: Some(3.0),
            max_emoji: Some(2),
            require_action_markers: vec!["thử".to_string()],
        };
        let compiled = rules(&[], checks);
        let content = "Một hai ba bốn 😀😀😀.";
        let stats = compute_stats(content);
        let findings = run_rule_checks(content, &stats, &compiled);
        let ids: Vec<&str> = findings.iter().map(|finding| finding.id.as_str()).collect();
        assert_eq!(
            ids,
            vec![
                "rule_min_words",
                "rule_long_sentences",
                "rule_emoji_density",
                "rule_missing_action"
            ]
        );
        assert!(findings.iter().all(|finding| finding.severity == Severity::Warning));
        assert!(findings.iter().all(|finding| finding.source == FindingSource::Rule));
        assert_eq!(findings[0].label, "Bài quá ngắn");
    }

    #[test]
    fn action_marker_matching_is_case_insensitive() {
        let checks = Checks {
            require_action_markers: vec!["thử".to_string()],
            ..Checks::default()
        };
        let compiled = rules(&[], checks);
        let content = "Hãy THỬ ngay.";
        let stats = compute_stats(content);
        assert!(run_rule_checks(content, &stats, &compiled).is_empty());
    }

    #[test]
    fn hard_fail_uses_earliest_match_across_patterns() {
        let compiled = rules(&["(?i)đảm bảo", "(?i)100\\s*%"], Checks::default());
        let content = "Dòng một\nSẽ 100% ổn\nđảm bảo\n";
        let stats = compute_stats(content);
        let findings = run_rule_checks(content, &stats, &compiled);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].id, "blocked");
        assert_eq!(findings[0].line, Some(2));
        assert_eq!(findings[0].quote.as_deref(), Some("Sẽ 100% ổn"));
        assert!(findings[0].message.contains("100%"));
    }

    #[test]
    fn hard_fail_can_have_no_patterns() {
        let compiled = rules(&[], Checks::default());
        let content = "Không có gì.";
        let stats = compute_stats(content);
        assert!(run_rule_checks(content, &stats, &compiled).is_empty());
    }
}
