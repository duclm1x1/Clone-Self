use clone_self::profile::validate_profile;
use clone_self::rubric::{parse_rubric_md, validate_rubric};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::tempdir;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn skill_root() -> PathBuf {
    repo_root().join("clone-self")
}

const REQUIRED: [&str; 14] = [
    "SKILL.md",
    "prompts/self_intake.md",
    "prompts/self_analyzer.md",
    "prompts/mental_models.md",
    "prompts/rubric_builder.md",
    "prompts/correction_handler.md",
    "templates/profile.yaml",
    "templates/self.md",
    "templates/persona.md",
    "templates/rubric.md",
    "templates/evidence.md",
    "templates/conflicts.md",
    "templates/corrections.md",
    "templates/self_report.md",
];

fn read_required(relative: &str) -> String {
    let path = skill_root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

#[test]
fn required_skill_files_exist_and_are_nonempty() {
    for relative in REQUIRED {
        let text = read_required(relative);
        assert!(text.trim().len() >= 40, "{relative} is unexpectedly short");
        assert!(
            !text.contains("TODO") && !text.contains("TBD"),
            "{relative} still has placeholder TODO/TBD"
        );
    }
}

#[test]
fn skill_frontmatter_declares_clone_self_version() {
    let skill = read_required("SKILL.md");
    let after_first = skill
        .strip_prefix("---\n")
        .or_else(|| skill.strip_prefix("---\r\n"))
        .expect("SKILL.md must start with YAML frontmatter");
    let (frontmatter, body) = after_first
        .split_once("\n---")
        .expect("SKILL.md frontmatter must close");
    assert!(frontmatter.contains("name: clone-self"), "{frontmatter}");
    assert!(frontmatter.contains("version: \"0.3.0\""), "{frontmatter}");
    let description = frontmatter
        .lines()
        .find(|line| line.starts_with("description:"))
        .expect("description in frontmatter");
    for keyword in ["self", "profile", "rubric", "evaluat", "share"] {
        assert!(
            description.to_lowercase().contains(keyword),
            "description missing {keyword:?}: {description}"
        );
    }
    for expected in [
        "clone-self validate",
        "clone-self eval",
        "clone-self export",
        "--share",
        "prompts/self_intake.md",
        "prompts/self_analyzer.md",
        "prompts/mental_models.md",
        "prompts/rubric_builder.md",
        "prompts/correction_handler.md",
        "templates/self_report.md",
        "NEEDS_JUDGE",
        "clones/",
    ] {
        assert!(body.contains(expected), "SKILL.md body missing {expected:?}");
    }
}

#[test]
fn skill_directory_is_a_clean_markdown_payload() {
    let root = skill_root();
    assert!(!root.join("Cargo.toml").exists());
    assert!(!root.join("src").exists());
    assert!(!root.join("target").exists());
    assert!(!root.join("Cargo.lock").exists());

    fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, files);
            } else {
                files.push(path);
            }
        }
    }
    let mut files = Vec::new();
    walk(&root, &mut files);
    assert!(!files.is_empty());
    for path in files {
        let relative = path
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        assert!(!relative.ends_with(".rs"), "unexpected Rust file: {relative}");
        assert!(!relative.starts_with("src/"), "unexpected src dir: {relative}");
        assert!(!relative.starts_with("target/"), "unexpected target dir: {relative}");
        assert!(!relative.contains("fixtures/"), "unexpected fixture in skill: {relative}");
        let extension = path.extension().and_then(|value| value.to_str());
        let allowed = extension == Some("md") || relative == "templates/profile.yaml";
        assert!(
            allowed,
            "skill payload should be Markdown (plus templates/profile.yaml): {relative}"
        );
    }
}

#[test]
fn prompts_cover_required_self_distill_guidance() {
    let combined: String = [
        "prompts/self_intake.md",
        "prompts/self_analyzer.md",
        "prompts/mental_models.md",
        "prompts/rubric_builder.md",
        "prompts/correction_handler.md",
    ]
    .iter()
    .map(|relative| read_required(relative))
    .collect::<Vec<_>>()
    .join("\n");
    let lower = combined.to_lowercase();
    for keyword in [
        "verbatim",
        "artifact",
        "impression",
        "inferred",
        "confidence",
        "conflict",
        "mental model",
        "rubric",
        "correction",
        "privacy",
        "consent",
        "offline",
        "needs_judge",
        "changelog",
        "self-report",
        "mbti",
    ] {
        assert!(lower.contains(keyword), "prompts missing keyword {keyword:?}");
    }
    let source_priority = read_required("prompts/self_intake.md");
    assert!(source_priority.contains("im lặng"), "intake must treat silence as no source");
    assert!(
        source_priority.contains("không suy diễn"),
        "intake must forbid inference from silence"
    );
}

#[test]
fn filled_templates_validate_as_a_profile() {
    let temp = tempdir().unwrap();
    let replacements = [
        ("{{NAME}}", "Demo-self"),
        ("{{SLUG}}", "demo-self"),
        ("{{OWNER}}", "Demo Owner"),
        ("{{LANGUAGE}}", "vi"),
        ("{{VERSION}}", "0.1.0"),
        ("{{UPDATED}}", "2026-12-27"),
        ("{{VISIBILITY}}", "local"),
    ];
    for relative in REQUIRED
        .iter()
        .filter(|path| path.starts_with("templates/") && !path.ends_with("self_report.md"))
    {
        let name = relative.strip_prefix("templates/").unwrap();
        let mut text = read_required(relative);
        for (from, to) in replacements {
            text = text.replace(from, to);
        }
        fs::write(temp.path().join(name), text).unwrap();
    }
    assert!(!temp.path().join("self_report.md").exists());

    let profile = validate_profile(temp.path()).expect("filled templates must validate");
    assert_eq!(profile.meta.slug, "demo-self");
    assert_eq!(profile.rubric.criteria.len(), 4);
    assert!(!profile.evidence_index.sources.is_empty());
    assert!(!profile.evidence_index.evidence.is_empty());
}

#[test]
fn self_report_template_is_optional_and_never_infers_mbti() {
    let template = read_required("templates/self_report.md");
    for expected in [
        "## Thông tin tự khai",
        "## MBTI (self-report, không bắt buộc)",
        "## Giá trị và động lực",
        "## Giọng viết ngoài thương hiệu",
        "## Điều không muốn hồ sơ đại diện",
        "## Ghi chú về nguồn",
        "MBTI",
        "self-report",
        "không bắt buộc",
        "không suy diễn",
    ] {
        assert!(template.contains(expected), "self_report.md missing {expected:?}");
    }
}

#[test]
fn template_rubric_parses_and_validates() {
    let rubric = parse_rubric_md(&read_required("templates/rubric.md")).expect("template rubric parses");
    assert!(validate_rubric(&rubric).is_empty(), "{:?}", validate_rubric(&rubric));
    assert_eq!(rubric.criteria.len(), 4);
    assert_eq!(
        rubric.criteria.iter().map(|criterion| criterion.max).sum::<u32>(),
        100
    );
}
