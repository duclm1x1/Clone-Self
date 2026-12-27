use clone_self::judge::{build_user_prompt, parse_judge_content};
use clone_self::profile::{validate_profile, Profile};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

fn fixture(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(relative)
}

fn profile() -> Profile {
    validate_profile(&fixture("profile")).expect("fixture profile must validate")
}

fn content() -> String {
    fs::read_to_string(fixture("content/pass.md")).unwrap()
}

fn valid_value() -> Value {
    json!({
        "criteria": [
            {
                "id": "voice",
                "score": 22,
                "reason": "Giọng rõ, câu ngắn.",
                "evidence": ["một ý duy nhất"]
            },
            {
                "id": "values",
                "score": 23,
                "reason": "Không hứa hẹn, tôn trọng người đọc.",
                "evidence": ["một bước nhỏ họ có thể thử ngay"]
            },
            {
                "id": "thinking",
                "score": 26,
                "reason": "Có ví dụ cụ thể.",
                "evidence": ["Kể một ví dụ cụ thể mà người đọc nhìn thấy được."]
            },
            {
                "id": "impact",
                "score": 19,
                "reason": "Có bước tiếp theo rõ ràng.",
                "evidence": ["làm được một việc"]
            }
        ],
        "hard_fails": []
    })
}

fn parse(value: &Value) -> Result<clone_self::judge::JudgeResult, String> {
    parse_judge_content(&value.to_string(), &profile(), &content())
}

#[test]
fn accepts_plain_json_in_rubric_order() {
    let result = parse(&valid_value()).expect("plain valid JSON");
    let ids: Vec<&str> = result.criteria.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, vec!["voice", "values", "thinking", "impact"]);
    assert_eq!(result.criteria[0].score, 22);
    assert!(result.hard_fails.is_empty());
}

#[test]
fn accepts_fenced_json() {
    let fenced = format!("```json\n{}\n```", valid_value());
    let result = parse_judge_content(&fenced, &profile(), &content()).expect("fenced JSON");
    assert_eq!(result.criteria.len(), 4);
}

#[test]
fn grounding_ignores_case_and_extra_whitespace() {
    let mut value = valid_value();
    value["criteria"][0]["evidence"] = json!(["MỘT   Ý\nDUY NHẤT"]);
    let result = parse(&value).expect("normalized quote is grounded");
    assert_eq!(result.criteria[0].evidence[0], "MỘT   Ý\nDUY NHẤT");
}

#[test]
fn rejects_non_json_and_missing_criteria() {
    assert!(parse_judge_content("not json at all", &profile(), &content()).is_err());
    let missing = json!({"hard_fails": []});
    let error = parse(&missing).unwrap_err();
    assert!(error.contains("criteria") || error.contains("schema"), "{error}");
}

#[test]
fn rejects_missing_unknown_and_duplicate_criteria() {
    let mut missing = valid_value();
    missing["criteria"].as_array_mut().unwrap().remove(0);
    let error = parse(&missing).unwrap_err();
    assert!(error.contains("missing criterion 'voice'"), "{error}");

    let mut unknown = valid_value();
    unknown["criteria"][0]["id"] = json!("mystery");
    let error = parse(&unknown).unwrap_err();
    assert!(error.contains("unknown criterion 'mystery'"), "{error}");

    let mut duplicate = valid_value();
    duplicate["criteria"][1]["id"] = json!("voice");
    let error = parse(&duplicate).unwrap_err();
    assert!(error.contains("duplicate criterion 'voice'"), "{error}");
    assert!(error.contains("missing criterion 'values'"), "{error}");
}

#[test]
fn rejects_scores_outside_rubric_range() {
    for bad_score in [-1_i64, 26_i64] {
        let mut value = valid_value();
        value["criteria"][0]["score"] = json!(bad_score);
        let error = parse(&value).unwrap_err();
        assert!(error.contains("voice"), "{error}");
        assert!(error.contains("score"), "{error}");
    }
}

#[test]
fn rejects_empty_reason_and_empty_evidence() {
    let mut bad_reason = valid_value();
    bad_reason["criteria"][0]["reason"] = json!("   ");
    let error = parse(&bad_reason).unwrap_err();
    assert!(error.contains("voice") && error.contains("reason"), "{error}");

    let mut bad_evidence = valid_value();
    bad_evidence["criteria"][0]["evidence"] = json!([]);
    let error = parse(&bad_evidence).unwrap_err();
    assert!(error.contains("voice") && error.contains("evidence"), "{error}");
}

#[test]
fn rejects_ungrounded_quote() {
    const QUOTE_SENTINEL: &str = "SECRET-QUOTE-SENTINEL-NOT-IN-CONTENT";
    let mut value = valid_value();
    value["criteria"][0]["evidence"] = json!([QUOTE_SENTINEL]);
    let error = parse(&value).unwrap_err();
    assert!(error.contains("voice"), "{error}");
    assert!(error.contains("grounded"), "{error}");
    assert!(!error.contains(QUOTE_SENTINEL), "quote echoed: {error}");
}

#[test]
fn rejects_schema_type_mismatches_without_echoing_string_values() {
    for (field, sentinel) in [
        ("evidence", "SECRET-QUOTE-SENTINEL-SCHEMA"),
        ("score", "SECRET-SCORE-SENTINEL-SCHEMA"),
    ] {
        let mut value = valid_value();
        value["criteria"][0][field] = json!(sentinel);
        let error = parse(&value).unwrap_err();
        assert!(error.contains("schema"), "{field}: {error}");
        assert!(!error.contains(sentinel), "{field}: value echoed: {error}");
    }
}

#[test]
fn rejects_unknown_duplicate_or_ungrounded_hard_fails() {
    let mut unknown = valid_value();
    unknown["hard_fails"] = json!([{
        "id": "made_up",
        "reason": "Không có trong rubric",
        "evidence": ["một ý duy nhất"]
    }]);
    let error = parse(&unknown).unwrap_err();
    assert!(error.contains("unknown hard_fail 'made_up'"), "{error}");

    let mut duplicate = valid_value();
    duplicate["hard_fails"] = json!([
        {"id": "clickbait", "reason": "Một", "evidence": ["một ý duy nhất"]},
        {"id": "clickbait", "reason": "Hai", "evidence": ["một ý duy nhất"]}
    ]);
    let error = parse(&duplicate).unwrap_err();
    assert!(error.contains("duplicate hard_fail 'clickbait'"), "{error}");

    let mut empty_evidence = valid_value();
    empty_evidence["hard_fails"] = json!([
        {"id": "clickbait", "reason": "Thiếu bằng chứng", "evidence": []}
    ]);
    let error = parse(&empty_evidence).unwrap_err();
    assert!(error.contains("hard-fail 'clickbait'") && error.contains("evidence"), "{error}");

    let mut ungrounded = valid_value();
    ungrounded["hard_fails"] = json!([
        {"id": "clickbait", "reason": "Bịa", "evidence": ["SECRET-HARDFAIL-QUOTE-NOT-IN-CONTENT"]}
    ]);
    let error = parse(&ungrounded).unwrap_err();
    assert!(error.contains("grounded"), "{error}");
    assert!(
        !error.contains("SECRET-HARDFAIL-QUOTE-NOT-IN-CONTENT"),
        "hard-fail quote echoed: {error}"
    );
}

#[test]
fn accepts_grounded_hard_fail() {
    let mut value = valid_value();
    value["hard_fails"] = json!([{
        "id": "clickbait",
        "reason": "Tiêu đề giật tít",
        "evidence": ["một ý duy nhất"]
    }]);
    let result = parse(&value).expect("grounded hard-fail");
    assert_eq!(result.hard_fails.len(), 1);
    assert_eq!(result.hard_fails[0].id, "clickbait");
}

#[test]
fn user_prompt_includes_profile_rubric_and_full_content() {
    let prompt = build_user_prompt(&profile(), &content());
    for expected in [
        "Demo-self — Self",
        "PRIVATE-SENTINEL-DO-NOT-EXPORT",
        "Demo-self — Persona",
        "Honesty boundaries",
        "Giọng & cách diễn đạt",
        "tối đa 25",
        "guaranteed_result",
        "Hứa kết quả chắc chắn / bịa số liệu",
        "critical",
        "Hôm nay bạn muốn viết một bài rõ ràng hơn?",
    ] {
        assert!(prompt.contains(expected), "missing {expected:?} in prompt");
    }
}
