use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

#[test]
fn clone_self_version_matches_crate_version() {
    let version = fs::read_to_string(repo_root().join("VERSION")).expect("read VERSION");
    assert_eq!(version.trim(), env!("CARGO_PKG_VERSION"));
}

#[test]
fn upstream_distilly_version_is_pinned() {
    let root = repo_root();
    let package = fs::read_to_string(root.join("package.json")).expect("read package.json");
    let skill = fs::read_to_string(root.join("SKILL.md")).expect("read SKILL.md");
    assert!(package.contains("\"version\": \"1.0.0\""));
    assert!(skill.contains("version: \"1.0.0\""));
}
