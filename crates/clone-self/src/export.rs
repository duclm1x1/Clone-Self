//! Share-safe export: public metadata and rubric only.

use crate::profile::{find_secret_patterns, Profile};
use crate::report::md_cell;
use crate::rubric::Severity;
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SharedProfile {
    pub schema_version: u32,
    pub name: String,
    pub slug: String,
    pub language: String,
    pub version: String,
    pub updated: String,
    pub visibility: String,
}

fn severity_label(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical => "critical",
        Severity::Warning => "warning",
    }
}

fn build_readme(profile: &Profile) -> String {
    let mut output = String::new();
    writeln!(output, "# {} — bản chia sẻ\n", profile.meta.name).unwrap();
    writeln!(output, "- **Hồ sơ:** `{}`", profile.meta.slug).unwrap();
    writeln!(output, "- **Phiên bản:** v{}", profile.meta.version).unwrap();
    writeln!(output, "- **Ngôn ngữ:** {}", profile.meta.language).unwrap();
    writeln!(output, "- **Cập nhật:** {}", profile.meta.updated).unwrap();
    writeln!(output).unwrap();
    writeln!(
        output,
        "> Bản chia sẻ chỉ gồm metadata công khai và rubric. Bản này **không** gồm self, persona, evidence, conflicts, corrections hay nguồn cá nhân; hồ sơ đầy đủ vẫn ở local."
    )
    .unwrap();
    writeln!(output).unwrap();
    writeln!(output, "## Tiêu chí đánh giá\n").unwrap();
    writeln!(output, "| Tiêu chí | ID | Điểm tối đa |").unwrap();
    writeln!(output, "|---|---|---:|").unwrap();
    let mut total_max = 0u32;
    for criterion in &profile.rubric.criteria {
        total_max += criterion.max;
        writeln!(
            output,
            "| {} | `{}` | {} |",
            md_cell(&criterion.label),
            md_cell(&criterion.id),
            criterion.max
        )
        .unwrap();
    }
    writeln!(output, "| **Tổng** |  | **{total_max}** |").unwrap();
    writeln!(output).unwrap();
    writeln!(output, "Tổng điểm tối đa: {total_max}.").unwrap();
    writeln!(output).unwrap();
    writeln!(
        output,
        "- **PASS:** từ {} điểm trở lên, không có hard-fail hay cảnh báo chặn.",
        profile.rubric.thresholds.pass
    )
    .unwrap();
    writeln!(
        output,
        "- **REVISE:** từ {} điểm đến dưới {} điểm, hoặc có cảnh báo cần sửa.",
        profile.rubric.thresholds.revise, profile.rubric.thresholds.pass
    )
    .unwrap();
    writeln!(
        output,
        "- **REJECT:** dưới {} điểm, hoặc có hard-fail nghiêm trọng.",
        profile.rubric.thresholds.revise
    )
    .unwrap();
    writeln!(output).unwrap();
    writeln!(output, "## Hard-fail\n").unwrap();
    if profile.rubric.hard_fails.is_empty() {
        writeln!(output, "Không có hard-fail nào trong rubric.").unwrap();
    } else {
        writeln!(output, "| ID | Mô tả | Mức |").unwrap();
        writeln!(output, "|---|---|---|").unwrap();
        for rule in &profile.rubric.hard_fails {
            writeln!(
                output,
                "| `{}` | {} | {} |",
                md_cell(&rule.id),
                md_cell(&rule.label),
                severity_label(rule.severity)
            )
            .unwrap();
        }
    }
    writeln!(output).unwrap();
    writeln!(
        output,
        "> Danh sách hard-fail ở trên chỉ gồm ID, mô tả và mức độ; không gồm regex hay pattern kỹ thuật. `rubric.md` đi kèm là bản rubric đầy đủ của hồ sơ."
    )
    .unwrap();
    output
}

pub fn export_share(profile: &Profile, output_dir: &Path) -> Result<Vec<PathBuf>, Vec<String>> {
    if output_dir.exists() {
        if !output_dir.is_dir() {
            return Err(vec![format!(
                "output path is not a directory: {}",
                output_dir.display()
            )]);
        }
        match fs::read_dir(output_dir) {
            Ok(mut entries) => {
                if entries.next().is_some() {
                    return Err(vec![format!(
                        "output directory must be empty or not exist: {}",
                        output_dir.display()
                    )]);
                }
            }
            Err(error) => {
                return Err(vec![format!(
                    "cannot inspect output directory {}: {error}",
                    output_dir.display()
                )]);
            }
        }
    }

    let shared_profile = SharedProfile {
        schema_version: profile.meta.schema_version,
        name: profile.meta.name.clone(),
        slug: profile.meta.slug.clone(),
        language: profile.meta.language.clone(),
        version: profile.meta.version.clone(),
        updated: profile.meta.updated.clone(),
        visibility: "shared".to_string(),
    };
    let profile_yaml = match serde_yaml::to_string(&shared_profile) {
        Ok(yaml) => yaml,
        Err(error) => return Err(vec![format!("cannot serialize shared profile.yaml: {error}")]),
    };
    let readme = build_readme(profile);
    let rubric_md = profile.rubric_md.clone();

    let mut errors = Vec::new();
    for (name, content) in [
        ("README.md", readme.as_str()),
        ("profile.yaml", profile_yaml.as_str()),
        ("rubric.md", rubric_md.as_str()),
    ] {
        if !find_secret_patterns(content).is_empty() {
            errors.push(format!(
                "refusing to export: secret-like content detected in {name}"
            ));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    if let Err(error) = fs::create_dir_all(output_dir) {
        return Err(vec![format!(
            "cannot create output directory {}: {error}",
            output_dir.display()
        )]);
    }
    let files = [
        ("README.md", readme.as_str()),
        ("profile.yaml", profile_yaml.as_str()),
        ("rubric.md", rubric_md.as_str()),
    ];
    let mut written = Vec::with_capacity(files.len());
    for (name, content) in files {
        let path = output_dir.join(name);
        if let Err(error) = fs::write(&path, content) {
            errors.push(format!("cannot write {}: {error}", path.display()));
        } else {
            written.push(path);
        }
    }
    if errors.is_empty() {
        Ok(written)
    } else {
        Err(errors)
    }
}
