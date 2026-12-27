//! Markdown/YAML profile loading and validation.

use crate::rubric::{
    compile_rules, normalize_text, parse_rubric_md, validate_rubric, CompiledRules, Rubric,
};
use crate::sensitive::redact_sensitive;
pub use crate::sensitive::find_secret_patterns;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const PROFILE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct ProfileMeta {
    pub schema_version: u32,
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub owner: Option<String>,
    pub language: String,
    pub version: String,
    pub updated: String,
    pub visibility: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceEntry {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceEntry {
    pub id: String,
    pub title: String,
    pub source: String,
    pub level: String,
    pub confidence: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceIndex {
    pub sources: Vec<SourceEntry>,
    pub evidence: Vec<EvidenceEntry>,
}

#[derive(Debug, Clone)]
pub struct Profile {
    pub dir: PathBuf,
    pub meta: ProfileMeta,
    pub rubric: Rubric,
    pub rubric_md: String,
    pub self_md: String,
    pub persona_md: String,
    pub evidence_md: String,
    pub conflicts_md: String,
    pub corrections_md: String,
    pub evidence_index: EvidenceIndex,
    pub compiled_rules: CompiledRules,
}

pub fn extract_evidence_refs(markdown: &str) -> Vec<String> {
    let regex = Regex::new(r"\[(E\d+)\]").expect("static evidence ref regex");
    regex
        .captures_iter(markdown)
        .map(|captures| captures[1].to_string())
        .collect()
}

#[derive(Clone, Copy)]
enum Section {
    None,
    Sources,
    Evidence,
    Other,
}

#[derive(Default)]
struct EvidenceBuilder {
    id: String,
    title: String,
    source: Option<String>,
    level: Option<String>,
    confidence: Option<String>,
}

fn split_heading(rest: &str) -> (String, String) {
    let mut parts = rest.trim().splitn(2, char::is_whitespace);
    let id = parts.next().unwrap_or("").trim().to_string();
    let title = parts
        .next()
        .unwrap_or("")
        .trim_start_matches(|c: char| {
            c.is_whitespace() || matches!(c, '—' | '–' | '-' | ':')
        })
        .trim()
        .to_string();
    (id, title)
}

fn flush_evidence(
    current: &mut Option<EvidenceBuilder>,
    builders: &mut Vec<EvidenceBuilder>,
) {
    if let Some(builder) = current.take() {
        builders.push(builder);
    }
}

pub fn parse_evidence_index(markdown: &str) -> Result<EvidenceIndex, Vec<String>> {
    let normalized = normalize_text(markdown);
    let mut section = Section::None;
    let mut sources: Vec<SourceEntry> = Vec::new();
    let mut builders: Vec<EvidenceBuilder> = Vec::new();
    let mut current: Option<EvidenceBuilder> = None;
    let mut errors: Vec<String> = Vec::new();

    let source_id_regex = Regex::new(r"^S\d+$").expect("static source id regex");
    let evidence_id_regex = Regex::new(r"^E\d+$").expect("static evidence id regex");

    for raw_line in normalized.lines() {
        let line = raw_line.trim();
        if let Some(heading) = line.strip_prefix("## ") {
            flush_evidence(&mut current, &mut builders);
            let lower = heading.trim().to_lowercase();
            section = if lower.contains("sources") {
                Section::Sources
            } else if lower.contains("evidence") {
                Section::Evidence
            } else {
                Section::Other
            };
            continue;
        }
        if let Some(heading) = line.strip_prefix("### ") {
            match section {
                Section::Sources => {
                    let (id, title) = split_heading(heading);
                    if !source_id_regex.is_match(&id) {
                        errors.push(format!(
                            "evidence.md: source id '{}' must match S followed by digits",
                            redact_sensitive(&id)
                        ));
                    }
                    if title.is_empty() {
                        errors.push(format!(
                            "evidence.md: source '{}' is missing a title",
                            redact_sensitive(&id)
                        ));
                    }
                    sources.push(SourceEntry { id, title });
                }
                Section::Evidence => {
                    flush_evidence(&mut current, &mut builders);
                    let (id, title) = split_heading(heading);
                    if !evidence_id_regex.is_match(&id) {
                        errors.push(format!(
                            "evidence.md: evidence id '{}' must match E followed by digits",
                            redact_sensitive(&id)
                        ));
                    }
                    if title.is_empty() {
                        errors.push(format!(
                            "evidence.md: evidence '{}' is missing a title",
                            redact_sensitive(&id)
                        ));
                    }
                    current = Some(EvidenceBuilder {
                        id,
                        title,
                        ..EvidenceBuilder::default()
                    });
                }
                Section::None | Section::Other => {}
            }
            continue;
        }
        if matches!(section, Section::Evidence) {
            let trimmed = line.trim_start();
            let field = trimmed
                .strip_prefix("- ")
                .or_else(|| trimmed.strip_prefix("* "));
            if let (Some(field), Some(builder)) = (field, current.as_mut()) {
                if let Some((key, value)) = field.split_once(':') {
                    let value = value.trim().to_string();
                    match key.trim().to_lowercase().as_str() {
                        "source" => builder.source = Some(value),
                        "level" => builder.level = Some(value.to_lowercase()),
                        "confidence" => builder.confidence = Some(value.to_lowercase()),
                        _ => {}
                    }
                }
            }
        }
    }
    flush_evidence(&mut current, &mut builders);

    let mut source_ids = HashSet::new();
    for source in &sources {
        if !source_ids.insert(source.id.as_str()) {
            errors.push(format!(
                "evidence.md: duplicate source id '{}'",
                redact_sensitive(&source.id)
            ));
        }
    }

    let mut seen_evidence_ids = HashSet::new();
    let mut evidence = Vec::with_capacity(builders.len());
    let allowed_levels = ["verbatim", "artifact", "impression", "inferred"];
    let allowed_confidence = ["high", "medium", "low"];
    for builder in builders {
        let safe_id = redact_sensitive(&builder.id);
        let duplicate = !seen_evidence_ids.insert(builder.id.clone());
        if duplicate {
            errors.push(format!("evidence.md: duplicate evidence id '{safe_id}'"));
        }
        let source = match builder.source {
            Some(value) if !value.is_empty() => Some(value),
            _ => {
                errors.push(format!("evidence.md: evidence '{safe_id}' is missing Source"));
                None
            }
        };
        let level = match builder.level {
            Some(value) if allowed_levels.contains(&value.as_str()) => Some(value),
            Some(value) => {
                errors.push(format!(
                    "evidence.md: evidence '{safe_id}' has invalid level '{}' (allowed: verbatim, artifact, impression, inferred)",
                    redact_sensitive(&value)
                ));
                None
            }
            None => {
                errors.push(format!("evidence.md: evidence '{safe_id}' is missing Level"));
                None
            }
        };
        let confidence = match builder.confidence {
            Some(value) if allowed_confidence.contains(&value.as_str()) => Some(value),
            Some(value) => {
                errors.push(format!(
                    "evidence.md: evidence '{safe_id}' has invalid confidence '{}' (allowed: high, medium, low)",
                    redact_sensitive(&value)
                ));
                None
            }
            None => {
                errors.push(format!(
                    "evidence.md: evidence '{safe_id}' is missing Confidence"
                ));
                None
            }
        };
        if let Some(source_id) = &source {
            if !source_ids.contains(source_id.as_str()) {
                errors.push(format!(
                    "evidence.md: evidence '{safe_id}' refers to unknown source '{}'",
                    redact_sensitive(source_id)
                ));
            }
        }
        evidence.push(EvidenceEntry {
            id: builder.id,
            title: builder.title,
            source: source.unwrap_or_default(),
            level: level.unwrap_or_default(),
            confidence: confidence.unwrap_or_default(),
        });
    }

    if sources.is_empty() {
        errors.push("evidence.md: at least one source (### S1 — title) is required".to_string());
    }
    if evidence.is_empty() {
        errors.push("evidence.md: at least one evidence entry (### E1 — title) is required".to_string());
    }

    if errors.is_empty() {
        Ok(EvidenceIndex { sources, evidence })
    } else {
        Err(errors)
    }
}

fn validate_meta(meta: &ProfileMeta, errors: &mut Vec<String>) {
    if meta.schema_version != PROFILE_SCHEMA_VERSION {
        errors.push(format!(
            "profile.yaml: unsupported schema_version {} (expected {})",
            meta.schema_version, PROFILE_SCHEMA_VERSION
        ));
    }
    let slug_regex = Regex::new(r"^[a-z0-9][a-z0-9-]*$").expect("static slug regex");
    if !slug_regex.is_match(&meta.slug) {
        errors.push(format!(
            "profile.yaml: slug '{}' must match ^[a-z0-9][a-z0-9-]*$",
            redact_sensitive(&meta.slug)
        ));
    }
    if meta.name.trim().is_empty() {
        errors.push("profile.yaml: name must not be empty".to_string());
    }
    if meta.language.trim().is_empty() {
        errors.push("profile.yaml: language must not be empty".to_string());
    }
    if meta.version.trim().is_empty() {
        errors.push("profile.yaml: version must not be empty".to_string());
    }
    let date_regex = Regex::new(r"^\d{4}-\d{2}-\d{2}$").expect("static date regex");
    if !date_regex.is_match(&meta.updated) {
        errors.push("profile.yaml: updated must use YYYY-MM-DD".to_string());
    }
    if !["local", "shared", "public"].contains(&meta.visibility.as_str()) {
        errors.push(format!(
            "profile.yaml: visibility '{}' must be local, shared, or public",
            redact_sensitive(&meta.visibility)
        ));
    }
    if let Some(owner) = &meta.owner {
        if owner.trim().is_empty() {
            errors.push("profile.yaml: owner must not be empty when present".to_string());
        }
    }
}

fn collect_evidence_ids_leniently(markdown: &str) -> HashSet<String> {
    let heading = Regex::new(r"^###\s+(E\d+)\b").expect("static heading regex");
    normalize_text(markdown)
        .lines()
        .filter_map(|line| {
            heading
                .captures(line.trim())
                .map(|captures| captures[1].to_string())
        })
        .collect()
}

fn read_required(dir: &Path, name: &str, errors: &mut Vec<String>) -> Option<String> {
    let path = dir.join(name);
    match fs::read_to_string(&path) {
        Ok(text) => Some(normalize_text(&text)),
        Err(error) => {
            errors.push(format!("missing or unreadable required file {name}: {error}"));
            None
        }
    }
}

fn check_refs(file: &str, text: &str, known: Option<&HashSet<String>>, errors: &mut Vec<String>) {
    if text.trim().is_empty() {
        errors.push(format!("{file}: file must not be empty"));
    }
    let refs = extract_evidence_refs(text);
    if refs.is_empty() {
        errors.push(format!(
            "{file}: must contain at least one evidence reference [E#]"
        ));
    }
    if let Some(known) = known {
        let mut seen = HashSet::new();
        for reference in refs {
            if !known.contains(&reference) && seen.insert(reference.clone()) {
                errors.push(format!(
                    "{file}: unknown evidence reference [{reference}]"
                ));
            }
        }
    }
}

pub fn validate_profile(dir: &Path) -> Result<Profile, Vec<String>> {
    let mut errors: Vec<String> = Vec::new();
    let profile_yaml = read_required(dir, "profile.yaml", &mut errors);
    let rubric_md = read_required(dir, "rubric.md", &mut errors);
    let evidence_md = read_required(dir, "evidence.md", &mut errors);
    let self_md = read_required(dir, "self.md", &mut errors);
    let persona_md = read_required(dir, "persona.md", &mut errors);
    let conflicts_md = read_required(dir, "conflicts.md", &mut errors);
    let corrections_md = read_required(dir, "corrections.md", &mut errors);

    let meta = match &profile_yaml {
        Some(text) => match serde_yaml::from_str::<ProfileMeta>(text) {
            Ok(meta) => {
                validate_meta(&meta, &mut errors);
                Some(meta)
            }
            Err(error) => {
                errors.push(format!(
                    "profile.yaml: invalid YAML: {}",
                    redact_sensitive(&error.to_string())
                ));
                None
            }
        },
        None => None,
    };

    let evidence_result = evidence_md
        .as_deref()
        .map(parse_evidence_index);
    let mut evidence_index = None;
    let mut known_refs: Option<HashSet<String>> = None;
    match evidence_result {
        Some(Ok(index)) => {
            known_refs = Some(index.evidence.iter().map(|entry| entry.id.clone()).collect());
            evidence_index = Some(index);
        }
        Some(Err(index_errors)) => {
            errors.extend(index_errors);
            if let Some(text) = &evidence_md {
                // Keep cross-checking `[E#]` references even when an evidence field is invalid.
                known_refs = Some(collect_evidence_ids_leniently(text));
            }
        }
        None => {}
    }

    if let Some(text) = &self_md {
        check_refs("self.md", text, known_refs.as_ref(), &mut errors);
    }
    if let Some(text) = &persona_md {
        check_refs("persona.md", text, known_refs.as_ref(), &mut errors);
    }

    let mut rubric = None;
    let mut compiled_rules = None;
    if let Some(text) = &rubric_md {
        match parse_rubric_md(text) {
            Ok(parsed) => {
                let rubric_errors = validate_rubric(&parsed);
                if rubric_errors.is_empty() {
                    match compile_rules(&parsed) {
                        Ok(compiled) => {
                            compiled_rules = Some(compiled);
                            rubric = Some(parsed);
                        }
                        Err(compile_errors) => errors.extend(compile_errors),
                    }
                } else {
                    errors.extend(rubric_errors);
                }
            }
            Err(parse_errors) => errors.extend(parse_errors),
        }
    }

    for (name, text) in [
        ("profile.yaml", profile_yaml.as_deref()),
        ("rubric.md", rubric_md.as_deref()),
        ("evidence.md", evidence_md.as_deref()),
        ("self.md", self_md.as_deref()),
        ("persona.md", persona_md.as_deref()),
        ("conflicts.md", conflicts_md.as_deref()),
        ("corrections.md", corrections_md.as_deref()),
    ] {
        if let Some(text) = text {
            if !find_secret_patterns(text).is_empty() {
                errors.push(format!(
                    "secret-like content detected in {name}; remove it before sharing or validating"
                ));
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(Profile {
        dir: dir.to_path_buf(),
        meta: meta.expect("validated profile.yaml"),
        rubric: rubric.expect("validated rubric.md"),
        rubric_md: rubric_md.expect("validated rubric.md"),
        self_md: self_md.expect("validated self.md"),
        persona_md: persona_md.expect("validated persona.md"),
        evidence_md: evidence_md.expect("validated evidence.md"),
        conflicts_md: conflicts_md.expect("validated conflicts.md"),
        corrections_md: corrections_md.expect("validated corrections.md"),
        evidence_index: evidence_index.expect("validated evidence.md"),
        compiled_rules: compiled_rules.expect("validated rubric.md"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_refs_in_order_with_duplicates() {
        assert_eq!(
            extract_evidence_refs("[E3] x [E1] [E33] [E3]"),
            vec!["E3", "E1", "E33", "E3"]
        );
    }

    #[test]
    fn secret_patterns_are_detected_without_returning_secret() {
        let token = format!("ghp_{}", "b".repeat(36));
        let found = find_secret_patterns(&format!("prefix {token} suffix"));
        assert!(!found.is_empty());
        assert!(found.iter().all(|pattern| !pattern.contains(&token)));
        assert!(find_secret_patterns("hoàn toàn bình thường").is_empty());
    }

    #[test]
    fn parses_minimal_evidence_index() {
        let markdown = r#"# Evidence

## Sources
### S1 — Nguồn A
- Path: somewhere

## Evidence
### E1 — Bằng chứng A
- Source: S1
- Level: verbatim
- Confidence: high
"#;
        let index = parse_evidence_index(markdown).unwrap();
        assert_eq!(index.sources, vec![SourceEntry { id: "S1".into(), title: "Nguồn A".into() }]);
        assert_eq!(
            index.evidence,
            vec![EvidenceEntry {
                id: "E1".into(),
                title: "Bằng chứng A".into(),
                source: "S1".into(),
                level: "verbatim".into(),
                confidence: "high".into(),
            }]
        );
    }

    #[test]
    fn reports_missing_fields_in_evidence_entry() {
        let markdown = "## Sources\n### S1 — A\n## Evidence\n### E1 — B\n- Source: S1\n";
        let errors = parse_evidence_index(markdown).unwrap_err().join("\n");
        assert!(errors.contains("missing Level"), "{errors}");
        assert!(errors.contains("missing Confidence"), "{errors}");
    }
}
