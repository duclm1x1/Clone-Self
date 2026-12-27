use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use tempfile::tempdir;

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

fn eval_json(content: &str) -> Value {
    let output = run(&[
        "eval",
        &fixture(content),
        "--profile",
        &fixture("profile"),
        "--judge",
        "off",
        "--format",
        "json",
    ]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("eval --format json must emit valid JSON")
}

fn finding_ids(report: &Value) -> Vec<String> {
    report["findings"]
        .as_array()
        .expect("findings array")
        .iter()
        .map(|finding| finding["id"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn clean_content_is_needs_judge_without_scores() {
    let report = eval_json("content/pass.md");
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["mode"], "rules_only");
    assert_eq!(report["profile"]["slug"], "demo-self");
    assert_eq!(report["verdict"], "NEEDS_JUDGE");
    assert!(report["score"].is_null());
    assert_eq!(finding_ids(&report), Vec::<String>::new());
    assert!(report["judge_error"].is_null());
}

#[test]
fn warning_rule_returns_revise_with_finding() {
    let report = eval_json("content/revise.md");
    assert_eq!(report["verdict"], "REVISE");
    assert!(report["score"].is_null());
    let findings = report["findings"].as_array().unwrap();
    let clickbait = findings
        .iter()
        .find(|finding| finding["id"] == "clickbait")
        .expect("clickbait finding");
    assert_eq!(clickbait["severity"], "warning");
    assert_eq!(clickbait["source"], "rule");
    assert_eq!(clickbait["line"], 1);
    assert!(clickbait["quote"].as_str().unwrap().contains("Bí mật"));
}

#[test]
fn critical_rule_returns_reject_with_line_number() {
    let report = eval_json("content/reject.md");
    assert_eq!(report["verdict"], "REJECT");
    assert!(report["score"].is_null());
    let findings = report["findings"].as_array().unwrap();
    let guaranteed = findings
        .iter()
        .find(|finding| finding["id"] == "guaranteed_result")
        .expect("guaranteed_result finding");
    assert_eq!(guaranteed["severity"], "critical");
    assert_eq!(guaranteed["line"], 3);
    assert!(guaranteed["quote"].as_str().unwrap().contains("đảm bảo giảm 10kg"));
    assert!(guaranteed["message"].as_str().unwrap().contains("đảm bảo"));
}

#[test]
fn markdown_report_contains_required_sections() {
    let output = run(&[
        "eval",
        &fixture("content/pass.md"),
        "--profile",
        &fixture("profile"),
        "--judge",
        "off",
    ]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("NEEDS_JUDGE"), "{stdout}");
    assert!(stdout.contains("## Điểm theo tiêu chí"), "{stdout}");
    assert!(stdout.contains("## Hard-fail & cảnh báo"), "{stdout}");
    assert!(stdout.contains("## Thống kê văn bản"), "{stdout}");
    assert!(stdout.contains("## Gợi ý sửa (ưu tiên)"), "{stdout}");
    assert!(stdout.contains("| Giọng & cách diễn đạt |"), "{stdout}");
    assert!(stdout.contains("chưa chấm ngữ nghĩa"), "{stdout}");
}

#[test]
fn validate_reports_ok_and_rejects_missing_profile() {
    let ok = run(&["validate", "--profile", &fixture("profile")]);
    assert!(ok.status.success());
    let stdout = String::from_utf8(ok.stdout).unwrap();
    assert!(stdout.contains("OK"), "{stdout}");
    assert!(stdout.contains("Demo-self"), "{stdout}");

    let missing = run(&["validate", "--profile", &fixture("no-such-profile")]);
    assert!(!missing.status.success());
    let stderr = String::from_utf8(missing.stderr).unwrap();
    assert!(stderr.contains("profile.yaml"), "{stderr}");
}

#[test]
fn eval_rejects_empty_and_missing_content() {
    let dir = tempdir().unwrap();
    let empty_path = dir.path().join("empty.md");
    fs::write(&empty_path, "  \n\t\n").unwrap();
    let empty = run(&[
        "eval",
        empty_path.to_str().unwrap(),
        "--profile",
        &fixture("profile"),
        "--judge",
        "off",
    ]);
    assert!(!empty.status.success());
    let stderr = String::from_utf8(empty.stderr).unwrap();
    assert!(stderr.to_lowercase().contains("empty"), "{stderr}");

    let missing = run(&[
        "eval",
        &fixture("content/does-not-exist.md"),
        "--profile",
        &fixture("profile"),
        "--judge",
        "off",
    ]);
    assert!(!missing.status.success());
    assert!(!missing.stderr.is_empty());
}

#[test]
fn eval_rejects_invalid_profile() {
    let dir = tempdir().unwrap();
    let output = run(&[
        "eval",
        &fixture("content/pass.md"),
        "--profile",
        dir.path().to_str().unwrap(),
        "--judge",
        "off",
    ]);
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("profile.yaml"), "{stderr}");
}

#[test]
fn json_output_flag_writes_file_and_keeps_stdout_empty() {
    let dir = tempdir().unwrap();
    let out_path = dir.path().join("report.json");
    let output = run(&[
        "eval",
        &fixture("content/pass.md"),
        "--profile",
        &fixture("profile"),
        "--judge",
        "off",
        "--format",
        "json",
        "--output",
        out_path.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(
        output.stdout.is_empty(),
        "stdout should stay empty when --output is used: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let report: Value = serde_json::from_slice(&fs::read(&out_path).unwrap()).unwrap();
    assert_eq!(report["verdict"], "NEEDS_JUDGE");
    assert!(fs::read_to_string(&out_path).unwrap().ends_with('\n'));
}

#[test]
fn validate_cli_never_echoes_secret_like_values() {
    let dir = tempdir().unwrap();
    let profile = dir.path().join("profile");
    fs::create_dir_all(&profile).unwrap();
    for entry in fs::read_dir(fixture("profile")).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), profile.join(entry.file_name())).unwrap();
    }
    let secret = format!("sk-{}", "c".repeat(24));
    let rubric_path = profile.join("rubric.md");
    let rubric = fs::read_to_string(&rubric_path)
        .unwrap()
        .replacen("'(?i)\\b(sốc|bí mật|kinh hoàng)\\b'", &format!("'{secret}('"), 1);
    fs::write(&rubric_path, rubric).unwrap();

    let output = run(&["validate", "--profile", profile.to_str().unwrap()]);
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("secret-like"), "{stderr}");
    assert!(!stderr.contains(&secret), "secret echoed on stderr: {stderr}");
    assert!(!String::from_utf8_lossy(&output.stdout).contains(&secret));
}

#[test]
fn output_path_error_exits_nonzero() {
    let dir = tempdir().unwrap();
    let bad_path = dir.path().join("missing-dir").join("report.md");
    let output = run(&[
        "eval",
        &fixture("content/pass.md"),
        "--profile",
        &fixture("profile"),
        "--judge",
        "off",
        "--output",
        bad_path.to_str().unwrap(),
    ]);
    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
}
