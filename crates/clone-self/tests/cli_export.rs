use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::tempdir;

const PROFILE_FILES: [&str; 7] = [
    "profile.yaml",
    "self.md",
    "persona.md",
    "rubric.md",
    "evidence.md",
    "conflicts.md",
    "corrections.md",
];

fn fixture(relative: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(relative)
        .to_string_lossy()
        .into_owned()
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_clone-self"))
        .args(args)
        .output()
        .expect("clone-self should run")
}

fn export(profile: &str, output_dir: &Path, share: bool) -> Output {
    let mut args = vec![
        "export",
        "--profile",
        profile,
        "--output",
        output_dir.to_str().unwrap(),
    ];
    if share {
        args.push("--share");
    }
    run(&args)
}

fn directory_names(path: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(path)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn copy_profile(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for name in PROFILE_FILES {
        fs::copy(source.join(name), destination.join(name)).unwrap();
    }
}

const NO_PATTERN_RUBRIC: &str = r#"---
schema_version: 1
thresholds:
  pass: 80
  revise: 60
criteria:
  - id: voice
    label: "Giọng"
    max: 50
  - id: thinking
    label: "Suy nghĩ"
    max: 50
hard_fails: []
---

# No-pattern rubric
"#;

#[test]
fn export_creates_exactly_the_shared_public_bundle() {
    let temp = tempdir().unwrap();
    let share = temp.path().join("share");
    let output = export(&fixture("profile"), &share, true);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        directory_names(&share),
        vec!["README.md", "profile.yaml", "rubric.md"]
    );

    let readme = fs::read_to_string(share.join("README.md")).unwrap();
    let profile_yaml = fs::read_to_string(share.join("profile.yaml")).unwrap();
    let rubric = fs::read_to_string(share.join("rubric.md")).unwrap();
    let combined = format!("{readme}\n{profile_yaml}\n{rubric}");

    for forbidden in [
        "PRIVATE-SENTINEL-DO-NOT-EXPORT",
        "Demo Owner",
        r"C:\private",
        "self.md",
        "persona.md",
        "evidence.md",
        "conflicts.md",
        "corrections.md",
    ] {
        assert!(!combined.contains(forbidden), "leaked {forbidden:?}");
    }

    let original_rubric = fs::read_to_string(fixture("profile/rubric.md")).unwrap();
    assert_eq!(rubric.trim(), original_rubric.trim());
    assert!(!readme.contains("(?i)"), "README must not expose regex patterns");
    assert!(!readme.contains(r"\b"), "README must not expose regex patterns");
    for expected in [
        "Giọng & cách diễn đạt",
        "Cách nghĩ & chất lượng lập luận",
        "Tổng điểm tối đa: 100",
        "80",
        "60",
        "guaranteed_result",
        "Hứa kết quả chắc chắn / bịa số liệu",
        "critical",
        "clickbait",
        "warning",
    ] {
        assert!(readme.contains(expected), "README missing {expected:?}:\n{readme}");
    }

    let parsed: Value = serde_yaml::from_str(&profile_yaml).unwrap();
    assert_eq!(parsed["schema_version"], 1);
    assert_eq!(parsed["name"], "Demo-self");
    assert_eq!(parsed["visibility"], "shared");
    assert!(parsed.get("owner").is_none(), "owner must not be exported");
    assert!(!profile_yaml.contains("Demo Owner"));

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("README.md"), "{stdout}");
    assert!(stdout.contains("profile.yaml"), "{stdout}");
    assert!(stdout.contains("rubric.md"), "{stdout}");
}

#[test]
fn export_refuses_non_empty_output_without_changing_it() {
    let temp = tempdir().unwrap();
    let share = temp.path().join("share");
    let first = export(&fixture("profile"), &share, true);
    assert!(first.status.success());
    let before: Vec<(String, Vec<u8>)> = directory_names(&share)
        .into_iter()
        .map(|name| (name.clone(), fs::read(share.join(&name)).unwrap()))
        .collect();

    let second = export(&fixture("profile"), &share, true);
    assert!(!second.status.success());
    let stderr = String::from_utf8(second.stderr).unwrap();
    assert!(stderr.contains("empty"), "{stderr}");
    let after: Vec<(String, Vec<u8>)> = directory_names(&share)
        .into_iter()
        .map(|name| (name.clone(), fs::read(share.join(&name)).unwrap()))
        .collect();
    assert_eq!(before, after);
}

#[test]
fn missing_share_flag_fails_without_creating_output() {
    let temp = tempdir().unwrap();
    let share = temp.path().join("share");
    let output = export(&fixture("profile"), &share, false);
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("--share"), "{stderr}");
    assert!(!share.exists());
}

#[test]
fn rubric_without_patterns_still_exports() {
    let temp = tempdir().unwrap();
    let profile = temp.path().join("profile");
    copy_profile(Path::new(&fixture("profile")), &profile);
    fs::write(profile.join("rubric.md"), NO_PATTERN_RUBRIC).unwrap();
    let share = temp.path().join("share");

    let output = export(profile.to_str().unwrap(), &share, true);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let readme = fs::read_to_string(share.join("README.md")).unwrap();
    assert!(readme.contains("Tổng điểm tối đa: 100"), "{readme}");
    assert!(readme.contains("Giọng") && readme.contains("Suy nghĩ"), "{readme}");
}

fn profile_with_rubric_suffix(suffix: &str) -> (tempfile::TempDir, PathBuf) {
    let temp = tempdir().unwrap();
    let profile = temp.path().join("profile");
    copy_profile(Path::new(&fixture("profile")), &profile);
    let rubric = fs::read_to_string(profile.join("rubric.md")).unwrap();
    fs::write(profile.join("rubric.md"), format!("{rubric}\n{suffix}\n")).unwrap();
    (temp, profile)
}

#[test]
fn export_refuses_owner_name_in_rubric_body() {
    let (temp, profile) = profile_with_rubric_suffix("Người phụ trách: Demo Owner");
    let share = temp.path().join("share");
    let output = export(profile.to_str().unwrap(), &share, true);
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("rubric.md"), "{stderr}");
    assert!(stderr.contains("owner"), "{stderr}");
    assert!(!stderr.contains("Demo Owner"), "owner name must not be echoed: {stderr}");
    assert!(!share.exists(), "nothing should be written on refusal");
}

#[test]
fn export_refuses_source_path_in_rubric_body() {
    let (temp, profile) = profile_with_rubric_suffix(r"Nguồn: C:\private\demo-notes.md");
    let share = temp.path().join("share");
    let output = export(profile.to_str().unwrap(), &share, true);
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("rubric.md"), "{stderr}");
    assert!(stderr.contains("source path"), "{stderr}");
    assert!(!stderr.contains(r"C:\private"), "source path must not be echoed: {stderr}");
    assert!(!share.exists(), "nothing should be written on refusal");
}

#[test]
fn export_refuses_private_sentinel_in_rubric_body() {
    let (temp, profile) = profile_with_rubric_suffix("PRIVATE-SENTINEL-DO-NOT-EXPORT");
    let share = temp.path().join("share");
    let output = export(profile.to_str().unwrap(), &share, true);
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("rubric.md"), "{stderr}");
    assert!(stderr.contains("sentinel"), "{stderr}");
    assert!(!stderr.contains("PRIVATE-SENTINEL"), "sentinel must not be echoed: {stderr}");
    assert!(!share.exists(), "nothing should be written on refusal");
}

#[test]
fn export_refuses_secret_like_rubric_without_echoing_it() {
    let temp = tempdir().unwrap();
    let profile = temp.path().join("profile");
    copy_profile(Path::new(&fixture("profile")), &profile);
    let secret = format!("sk-{}", "c".repeat(24));
    let rubric = fs::read_to_string(profile.join("rubric.md")).unwrap();
    fs::write(
        profile.join("rubric.md"),
        format!("{rubric}\nToken: {secret}\n"),
    )
    .unwrap();
    let share = temp.path().join("share");

    let output = export(profile.to_str().unwrap(), &share, true);
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("secret-like"), "{stderr}");
    assert!(stderr.contains("rubric.md"), "{stderr}");
    assert!(!stderr.contains(&secret), "secret must never be echoed");
    assert!(!share.exists(), "nothing should be written on failure");
}
