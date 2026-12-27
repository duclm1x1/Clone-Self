use clone_self::profile::{extract_evidence_refs, validate_profile};
use std::fs;
use std::path::Path;
use tempfile::tempdir;

const PROFILE_YAML: &str = r#"schema_version: 1
name: "Demo-self"
slug: "demo-self"
owner: "Demo Owner"
language: "vi"
version: "0.1.0"
updated: "2026-12-27"
visibility: "local"
"#;

const EVIDENCE_MD: &str = r#"# Evidence

## Sources

### S1 — Demo source
- Path: C:\private\demo-notes.md

## Evidence

### E1 — First evidence
- Source: S1
- Level: artifact
- Confidence: high

### E2 — Second evidence
- Source: S1
- Level: verbatim
- Confidence: medium
"#;

const SELF_MD: &str = "# Self\n\nMột nhận định về giọng [E1].\n";
const PERSONA_MD: &str = "# Persona\n\nMột nhận định khác [E2].\n";

const RUBRIC_MD: &str = r#"---
schema_version: 1
thresholds:
  pass: 80
  revise: 60
criteria:
  - id: voice
    label: "Giọng & cách diễn đạt"
    max: 25
  - id: values
    label: "Giá trị & ranh giới"
    max: 25
  - id: thinking
    label: "Cách nghĩ & chất lượng lập luận"
    max: 30
  - id: impact
    label: "Tác động & hành động"
    max: 20
hard_fails:
  - id: clickbait
    label: "Giật tít rẻ"
    severity: warning
    patterns:
      - '(?i)\b(sốc|bí mật)\b'
  - id: semantic_only
    label: "Lỗi chỉ judge thấy"
    severity: critical
    patterns: []
checks:
  min_words: 25
  max_avg_sentence_words: 28.0
  max_emoji: 3
  require_action_markers: ["thử", "gửi"]
---

# Rubric

Mô tả cách chấm.
"#;

fn write_profile(dir: &Path) {
    fs::write(dir.join("profile.yaml"), PROFILE_YAML).unwrap();
    fs::write(dir.join("evidence.md"), EVIDENCE_MD).unwrap();
    fs::write(dir.join("self.md"), SELF_MD).unwrap();
    fs::write(dir.join("persona.md"), PERSONA_MD).unwrap();
    fs::write(dir.join("rubric.md"), RUBRIC_MD).unwrap();
    fs::write(dir.join("conflicts.md"), "# Conflicts\n\nNone.\n").unwrap();
    fs::write(dir.join("corrections.md"), "# Corrections\n\nNone.\n").unwrap();
}

#[test]
fn valid_profile_passes_and_compiles_rules() {
    let dir = tempdir().unwrap();
    write_profile(dir.path());

    let profile = validate_profile(dir.path()).expect("valid profile should pass");
    assert_eq!(profile.meta.name, "Demo-self");
    assert_eq!(profile.meta.owner.as_deref(), Some("Demo Owner"));
    assert_eq!(profile.rubric.criteria.len(), 4);
    assert_eq!(profile.evidence_index.sources.len(), 1);
    assert_eq!(profile.evidence_index.evidence.len(), 2);
    assert_eq!(profile.compiled_rules.hard_fails.len(), 2);
    assert_eq!(profile.evidence_index.evidence[0].level, "artifact");
    assert_eq!(profile.evidence_index.evidence[0].confidence, "high");
}

#[test]
fn crlf_and_utf8_bom_are_accepted() {
    let dir = tempdir().unwrap();
    write_profile(dir.path());
    for name in [
        "profile.yaml",
        "evidence.md",
        "self.md",
        "persona.md",
        "rubric.md",
        "conflicts.md",
        "corrections.md",
    ] {
        let text = fs::read_to_string(dir.path().join(name)).unwrap();
        let bom_crlf = format!("\u{feff}{}", text.replace('\n', "\r\n"));
        fs::write(dir.path().join(name), bom_crlf).unwrap();
    }

    let profile = validate_profile(dir.path()).expect("BOM + CRLF should pass");
    assert_eq!(profile.meta.slug, "demo-self");
    assert_eq!(profile.rubric.thresholds.pass, 80);
}

#[test]
fn missing_required_file_is_reported() {
    let dir = tempdir().unwrap();
    write_profile(dir.path());
    fs::remove_file(dir.path().join("rubric.md")).unwrap();

    let errors = validate_profile(dir.path()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("rubric.md")), "{errors:?}");
}

#[test]
fn bad_yaml_is_reported() {
    let dir = tempdir().unwrap();
    write_profile(dir.path());
    fs::write(dir.path().join("profile.yaml"), "schema_version: [not closed\n").unwrap();

    let errors = validate_profile(dir.path()).unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("profile.yaml")),
        "{errors:?}"
    );
}

#[test]
fn evidence_errors_are_collected_together() {
    let dir = tempdir().unwrap();
    write_profile(dir.path());
    fs::write(
        dir.path().join("evidence.md"),
        EVIDENCE_MD
            .replace("- Source: S1\n- Level: artifact", "- Source: S9\n- Level: mystery")
            .replace("- Confidence: medium", "- Confidence: certain"),
    )
    .unwrap();
    fs::write(dir.path().join("self.md"), "# Self\n\nKhông có tham chiếu.\n").unwrap();
    fs::write(dir.path().join("persona.md"), "# Persona\n\nTham chiếu hỏng [E99] và [E1].\n")
        .unwrap();

    let errors = validate_profile(dir.path()).unwrap_err();
    let joined = errors.join("\n");
    assert!(joined.contains("S9"), "{joined}");
    assert!(joined.contains("mystery"), "{joined}");
    assert!(joined.contains("certain"), "{joined}");
    assert!(joined.contains("self.md"), "{joined}");
    assert!(joined.contains("E99"), "{joined}");
}

#[test]
fn duplicate_evidence_ids_are_reported() {
    let dir = tempdir().unwrap();
    write_profile(dir.path());
    let dup = format!("{EVIDENCE_MD}\n### E1 — Duplicate\n- Source: S1\n- Level: verbatim\n- Confidence: low\n");
    fs::write(dir.path().join("evidence.md"), dup).unwrap();

    let errors = validate_profile(dir.path()).unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("E1") && e.contains("duplicate")),
        "{errors:?}"
    );
}

struct MixedDir(tempfile::TempDir);

impl MixedDir {
    fn new() -> Self {
        let dir = tempdir().unwrap();
        write_profile(dir.path());
        Self(dir)
    }

    fn replace_rubric(&self, from: &str, to: &str) {
        let rubric = RUBRIC_MD.replacen(from, to, 1);
        assert_ne!(rubric, RUBRIC_MD, "replacement must change rubric");
        fs::write(self.0.path().join("rubric.md"), rubric).unwrap();
    }

    fn errors(&self) -> Vec<String> {
        validate_profile(self.0.path()).unwrap_err()
    }
}

#[test]
fn rubric_weight_sum_must_equal_100() {
    let dir = MixedDir::new();
    dir.replace_rubric("max: 20", "max: 15");
    let errors = dir.errors();
    assert!(errors.iter().any(|e| e.contains("100")), "{errors:?}");
}

#[test]
fn rubric_pass_threshold_must_exceed_revise() {
    let dir = MixedDir::new();
    dir.replace_rubric("pass: 80\n  revise: 60", "pass: 60\n  revise: 60");
    let errors = dir.errors();
    assert!(
        errors.iter().any(|e| e.contains("pass") && e.contains("revise")),
        "{errors:?}"
    );
}

#[test]
fn invalid_regex_is_reported() {
    let dir = MixedDir::new();
    dir.replace_rubric("'(?i)\\b(sốc|bí mật)\\b'", "'(unclosed'");

    let errors = dir.errors();
    let joined = errors.join("\n");
    assert!(joined.contains("clickbait"), "{joined}");
    assert!(joined.contains("regex"), "{joined}");
}

#[test]
fn unknown_severity_is_reported() {
    let dir = MixedDir::new();
    dir.replace_rubric("severity: warning", "severity: fatal");

    let errors = dir.errors();
    let joined = errors.join("\n");
    assert!(joined.contains("severity") || joined.contains("fatal"), "{joined}");
}

#[test]
fn secret_like_content_is_rejected_without_echo() {
    let dir = MixedDir::new();
    let secret = format!("sk-{}", "a".repeat(24));
    let self_md = format!("{SELF_MD}\nToken: {secret}\n");
    fs::write(dir.0.path().join("self.md"), self_md).unwrap();

    let errors = dir.errors();
    assert!(
        errors.iter().any(|e| e.contains("secret") && e.contains("self.md")),
        "{errors:?}"
    );
    assert!(errors.iter().all(|e| !e.contains(&secret)), "{errors:?}");
}

#[test]
fn secret_in_rubric_regex_is_not_echoed() {
    let dir = MixedDir::new();
    let secret = format!("sk-{}", "r".repeat(24));
    dir.replace_rubric(
        "'(?i)\\b(sốc|bí mật)\\b'",
        &format!("'{secret}('"),
    );
    let errors = dir.errors();
    let joined = errors.join("\n");
    assert!(joined.contains("secret-like"), "{joined}");
    assert!(joined.contains("regex"), "{joined}");
    assert!(!joined.contains(&secret), "secret echoed in errors: {joined}");
}

#[test]
fn secret_in_profile_fields_is_not_echoed() {
    let dir = MixedDir::new();
    let secret = format!("sk-{}", "p".repeat(24));
    let profile_yaml = fs::read_to_string(dir.0.path().join("profile.yaml"))
        .unwrap()
        .replace("slug: \"demo-self\"", &format!("slug: \"{secret}!\""));
    fs::write(dir.0.path().join("profile.yaml"), profile_yaml).unwrap();

    let errors = dir.errors();
    let joined = errors.join("\n");
    assert!(joined.contains("slug"), "{joined}");
    assert!(joined.contains("secret-like"), "{joined}");
    assert!(!joined.contains(&secret), "secret echoed in errors: {joined}");
}

#[test]
fn secret_in_evidence_fields_is_not_echoed() {
    let dir = MixedDir::new();
    let secret = format!("sk-{}", "e".repeat(24));
    let evidence = EVIDENCE_MD
        .replacen("- Level: artifact", &format!("- Level: {secret}"), 1)
        .replacen("- Source: S1", &format!("- Source: {secret}"), 1);
    fs::write(dir.0.path().join("evidence.md"), evidence).unwrap();

    let errors = dir.errors();
    let joined = errors.join("\n");
    assert!(
        joined.contains("invalid level") || joined.contains("unknown source"),
        "{joined}"
    );
    assert!(joined.contains("secret-like"), "{joined}");
    assert!(!joined.contains(&secret), "secret echoed in errors: {joined}");
}

#[test]
fn extract_evidence_refs_returns_all_occurrences() {
    assert_eq!(
        extract_evidence_refs("a [E1] b [E12] [E1] no [X9]"),
        vec!["E1".to_string(), "E12".to_string(), "E1".to_string()]
    );
}
