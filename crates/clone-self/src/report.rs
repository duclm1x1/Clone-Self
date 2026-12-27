//! Evaluation report model and Markdown/JSON rendering.

use crate::judge::JudgeResult;
use crate::profile::Profile;
use crate::rules::{compute_stats, run_rule_checks, Finding, FindingSource, TextStats};
use crate::rubric::{Severity, Thresholds};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

pub const REPORT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Verdict {
    #[serde(rename = "PASS")]
    Pass,
    #[serde(rename = "REVISE")]
    Revise,
    #[serde(rename = "REJECT")]
    Reject,
    #[serde(rename = "NEEDS_JUDGE")]
    NeedsJudge,
}

impl Verdict {
    pub fn as_str(&self) -> &'static str {
        match self {
            Verdict::Pass => "PASS",
            Verdict::Revise => "REVISE",
            Verdict::Reject => "REJECT",
            Verdict::NeedsJudge => "NEEDS_JUDGE",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EvalMode {
    RulesOnly,
    LlmJudge,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProfileInfo {
    pub name: String,
    pub slug: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CriterionScore {
    pub id: String,
    pub label: String,
    pub score: u32,
    pub max: u32,
    pub reason: String,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScoreSummary {
    pub total: u32,
    pub max: u32,
    pub criteria: Vec<CriterionScore>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RubricCriterionInfo {
    pub id: String,
    pub label: String,
    pub max: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Report {
    pub schema_version: u32,
    pub mode: EvalMode,
    pub profile: ProfileInfo,
    pub content: String,
    pub verdict: Verdict,
    pub score: Option<ScoreSummary>,
    pub findings: Vec<Finding>,
    pub stats: TextStats,
    pub judge_error: Option<String>,
    #[serde(skip)]
    pub rubric_criteria: Vec<RubricCriterionInfo>,
}

pub(crate) fn offline_verdict(findings: &[Finding]) -> Verdict {
    if findings
        .iter()
        .any(|finding| finding.severity == Severity::Critical)
    {
        Verdict::Reject
    } else if findings.is_empty() {
        Verdict::NeedsJudge
    } else {
        Verdict::Revise
    }
}

pub fn rules_only_report(
    profile: &Profile,
    content_name: &str,
    content: &str,
    judge_error: Option<String>,
) -> Report {
    let stats = compute_stats(content);
    let findings = run_rule_checks(content, &stats, &profile.compiled_rules);
    let verdict = offline_verdict(&findings);
    Report {
        schema_version: REPORT_SCHEMA_VERSION,
        mode: EvalMode::RulesOnly,
        profile: ProfileInfo {
            name: profile.meta.name.clone(),
            slug: profile.meta.slug.clone(),
            version: profile.meta.version.clone(),
        },
        content: content_name.to_string(),
        verdict,
        score: None,
        findings,
        stats,
        judge_error,
        rubric_criteria: profile
            .rubric
            .criteria
            .iter()
            .map(|criterion| RubricCriterionInfo {
                id: criterion.id.clone(),
                label: criterion.label.clone(),
                max: criterion.max,
            })
            .collect(),
    }
}

fn judged_verdict(total: u32, thresholds: &Thresholds, findings: &[Finding]) -> Verdict {
    let critical = findings
        .iter()
        .any(|finding| finding.severity == Severity::Critical);
    let warning = findings
        .iter()
        .any(|finding| finding.severity == Severity::Warning);
    if critical || total < thresholds.revise {
        Verdict::Reject
    } else if total < thresholds.pass || warning {
        Verdict::Revise
    } else {
        Verdict::Pass
    }
}

pub fn judged_report(
    profile: &Profile,
    content_name: &str,
    content: &str,
    judge: JudgeResult,
) -> Report {
    let stats = compute_stats(content);
    let mut findings = run_rule_checks(content, &stats, &profile.compiled_rules);
    for hard_fail in &judge.hard_fails {
        if findings
            .iter()
            .any(|finding| finding.id == hard_fail.id)
        {
            continue;
        }
        let Some(rule) = profile
            .rubric
            .hard_fails
            .iter()
            .find(|rule| rule.id == hard_fail.id)
        else {
            continue;
        };
        findings.push(Finding {
            id: rule.id.clone(),
            label: rule.label.clone(),
            severity: rule.severity,
            source: FindingSource::Judge,
            message: hard_fail.reason.clone(),
            line: None,
            quote: hard_fail.evidence.first().cloned(),
        });
    }

    let mut criteria = Vec::with_capacity(profile.rubric.criteria.len());
    let mut total = 0u32;
    let mut max = 0u32;
    for expected in &profile.rubric.criteria {
        max += expected.max;
        let Some(found) = judge
            .criteria
            .iter()
            .find(|criterion| criterion.id == expected.id)
        else {
            continue;
        };
        total += found.score;
        criteria.push(CriterionScore {
            id: expected.id.clone(),
            label: expected.label.clone(),
            score: found.score,
            max: expected.max,
            reason: found.reason.clone(),
            evidence: found.evidence.clone(),
        });
    }

    let verdict = judged_verdict(total, &profile.rubric.thresholds, &findings);
    Report {
        schema_version: REPORT_SCHEMA_VERSION,
        mode: EvalMode::LlmJudge,
        profile: ProfileInfo {
            name: profile.meta.name.clone(),
            slug: profile.meta.slug.clone(),
            version: profile.meta.version.clone(),
        },
        content: content_name.to_string(),
        verdict,
        score: Some(ScoreSummary { total, max, criteria }),
        findings,
        stats,
        judge_error: None,
        rubric_criteria: profile
            .rubric
            .criteria
            .iter()
            .map(|criterion| RubricCriterionInfo {
                id: criterion.id.clone(),
                label: criterion.label.clone(),
                max: criterion.max,
            })
            .collect(),
    }
}

pub(crate) fn md_cell(value: &str) -> String {
    value
        .replace("\r\n", " ")
        .replace(['\r', '\n'], " ")
        .replace('|', "\\|")
        .trim()
        .to_string()
}

fn inline_text(value: &str) -> String {
    value
        .replace("\r\n", " ")
        .replace(['\r', '\n'], " ")
        .trim()
        .to_string()
}

fn severity_str(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical => "critical",
        Severity::Warning => "warning",
    }
}

fn source_str(source: FindingSource) -> &'static str {
    match source {
        FindingSource::Rule => "rule",
        FindingSource::Judge => "judge",
    }
}

pub fn render_markdown(report: &Report) -> String {
    let mut output = String::new();
    writeln!(output, "# Báo cáo đánh giá — {}", inline_text(&report.content)).unwrap();
    writeln!(output).unwrap();
    writeln!(
        output,
        "- **Hồ sơ:** {} (`{}` v{})",
        report.profile.name, report.profile.slug, report.profile.version
    )
    .unwrap();
    let mode_label = match report.mode {
        EvalMode::RulesOnly => "Rule-only (chưa chấm ngữ nghĩa)",
        EvalMode::LlmJudge => "LLM judge",
    };
    writeln!(output, "- **Chế độ:** {mode_label}").unwrap();
    writeln!(output, "- **Kết luận:** **{}**", report.verdict.as_str()).unwrap();
    match &report.score {
        Some(score) => writeln!(output, "- **Tổng điểm:** {}/{}", score.total, score.max).unwrap(),
        None => writeln!(
            output,
            "- **Tổng điểm:** Chưa có — rule-only không chấm ngữ nghĩa"
        )
        .unwrap(),
    }
    if let Some(error) = &report.judge_error {
        writeln!(output, "- **Lỗi judge:** {}", inline_text(error)).unwrap();
    }

    writeln!(output).unwrap();
    writeln!(output, "## Điểm theo tiêu chí").unwrap();
    writeln!(output).unwrap();
    match &report.score {
        Some(score) => {
            writeln!(output, "| Tiêu chí | Điểm | Lý do | Bằng chứng |").unwrap();
            writeln!(output, "|---|---:|---|---|").unwrap();
            for criterion in &score.criteria {
                let evidence = criterion
                    .evidence
                    .iter()
                    .map(|quote| format!("\"{}\"", md_cell(quote)))
                    .collect::<Vec<_>>()
                    .join("; ");
                writeln!(
                    output,
                    "| {} | {}/{} | {} | {} |",
                    md_cell(&criterion.label),
                    criterion.score,
                    criterion.max,
                    md_cell(&criterion.reason),
                    evidence
                )
                .unwrap();
            }
        }
        None => {
            writeln!(
                output,
                "> Chưa chấm ngữ nghĩa (rule-only). Bảng dưới đây chỉ là thang điểm tối đa của rubric."
            )
            .unwrap();
            writeln!(output).unwrap();
            writeln!(output, "| Tiêu chí | ID | Điểm tối đa |").unwrap();
            writeln!(output, "|---|---|---:|").unwrap();
            let mut total_max = 0u32;
            for criterion in &report.rubric_criteria {
                writeln!(
                    output,
                    "| {} | `{}` | {} |",
                    md_cell(&criterion.label),
                    criterion.id,
                    criterion.max
                )
                .unwrap();
                total_max += criterion.max;
            }
            writeln!(output, "| **Tổng** |  | **{total_max}** |").unwrap();
        }
    }

    writeln!(output).unwrap();
    writeln!(output, "## Hard-fail & cảnh báo").unwrap();
    writeln!(output).unwrap();
    if report.findings.is_empty() {
        writeln!(output, "Không phát hiện hard-fail hay cảnh báo rule nào.").unwrap();
    } else {
        for finding in &report.findings {
            write!(
                output,
                "- **[{severity}] {label}** (`{source}`): {message}",
                severity = severity_str(finding.severity),
                label = inline_text(&finding.label),
                source = source_str(finding.source),
                message = inline_text(&finding.message),
            )
            .unwrap();
            if let Some(line) = finding.line {
                write!(output, " — dòng {line}").unwrap();
            }
            if let Some(quote) = &finding.quote {
                write!(output, " — \"{}\"", inline_text(quote)).unwrap();
            }
            writeln!(output).unwrap();
        }
    }

    writeln!(output).unwrap();
    writeln!(output, "## Thống kê văn bản").unwrap();
    writeln!(output).unwrap();
    writeln!(output, "- Ký tự: {}", report.stats.chars).unwrap();
    writeln!(output, "- Từ: {}", report.stats.words).unwrap();
    writeln!(output, "- Câu: {}", report.stats.sentences).unwrap();
    writeln!(output, "- Đoạn: {}", report.stats.paragraphs).unwrap();
    writeln!(
        output,
        "- Từ/câu trung bình: {:.1}",
        report.stats.avg_sentence_words
    )
    .unwrap();
    writeln!(output, "- Emoji: {}", report.stats.emoji_count).unwrap();

    writeln!(output).unwrap();
    writeln!(output, "## Gợi ý sửa (ưu tiên)").unwrap();
    writeln!(output).unwrap();
    let mut suggestions: Vec<String> = Vec::new();
    for finding in report.findings.iter().take(3) {
        suggestions.push(format!(
            "- **{}**: {}",
            inline_text(&finding.label),
            inline_text(&finding.message)
        ));
    }
    if let Some(score) = &report.score {
        let mut ranked: Vec<&CriterionScore> = score
            .criteria
            .iter()
            .filter(|criterion| criterion.score < criterion.max)
            .collect();
        ranked.sort_by(|left, right| {
            let left_ratio = left.score as f64 / left.max.max(1) as f64;
            let right_ratio = right.score as f64 / right.max.max(1) as f64;
            left_ratio
                .partial_cmp(&right_ratio)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for criterion in ranked {
            if suggestions.len() >= 3 {
                break;
            }
            suggestions.push(format!(
                "- Cải thiện **{}**: {}",
                inline_text(&criterion.label),
                inline_text(&criterion.reason)
            ));
        }
    }
    if suggestions.is_empty() {
        if report.score.is_some() {
            writeln!(
                output,
                "- Không có gợi ý tự động; các tiêu chí đã đạt điểm tối đa."
            )
            .unwrap();
        } else {
            writeln!(
                output,
                "- Chưa có gợi ý ngữ nghĩa. Chạy `clone-self eval ... --judge llm` để chấm đầy đủ."
            )
            .unwrap();
        }
    } else {
        for suggestion in suggestions {
            writeln!(output, "{suggestion}").unwrap();
        }
    }
    output
}

pub fn render_json(report: &Report) -> Result<String, serde_json::Error> {
    let mut rendered = serde_json::to_string_pretty(report)?;
    rendered.push('\n');
    Ok(rendered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md_cell_escapes_pipes_and_flattens_newlines() {
        assert_eq!(md_cell(" a | b\r\nc "), "a \\| b c");
    }

    #[test]
    fn verdict_and_mode_serialize_as_pinned() {
        assert_eq!(serde_json::to_string(&Verdict::NeedsJudge).unwrap(), "\"NEEDS_JUDGE\"");
        assert_eq!(serde_json::to_string(&Verdict::Reject).unwrap(), "\"REJECT\"");
        assert_eq!(serde_json::to_string(&EvalMode::RulesOnly).unwrap(), "\"rules_only\"");
        assert_eq!(serde_json::to_string(&EvalMode::LlmJudge).unwrap(), "\"llm_judge\"");
    }

    fn finding(severity: Severity) -> Finding {
        Finding {
            id: "x".to_string(),
            label: "x".to_string(),
            severity,
            source: FindingSource::Judge,
            message: "x".to_string(),
            line: None,
            quote: None,
        }
    }

    #[test]
    fn judged_verdict_uses_thresholds_and_findings() {
        let thresholds = Thresholds {
            pass: 80,
            revise: 60,
        };
        assert_eq!(judged_verdict(80, &thresholds, &[]), Verdict::Pass);
        assert_eq!(judged_verdict(79, &thresholds, &[]), Verdict::Revise);
        assert_eq!(judged_verdict(60, &thresholds, &[]), Verdict::Revise);
        assert_eq!(judged_verdict(59, &thresholds, &[]), Verdict::Reject);
        assert_eq!(
            judged_verdict(95, &thresholds, &[finding(Severity::Warning)]),
            Verdict::Revise
        );
        assert_eq!(
            judged_verdict(95, &thresholds, &[finding(Severity::Critical)]),
            Verdict::Reject
        );
        assert_eq!(
            judged_verdict(90, &thresholds, &[finding(Severity::Warning)]),
            Verdict::Revise
        );
    }
}
