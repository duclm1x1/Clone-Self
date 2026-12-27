# Clone-Self v1 (Duc-self + Rust evaluator) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship the Maximum Scope of the approved Clone-Self design: a clean Agent Skill, a local-only Duc-self profile, a Rust CLI that validates profiles, evaluates content (rules + optional LLM judge), and exports a share-safe bundle, with tests, docs, CI, and a pushed fork.

**Architecture:** Upstream Distilly stays untouched at its pinned version. New code lives in `crates/clone-self` (library + binary `clone-self`), the Markdown Agent Skill lives in `clone-self/`, and private profiles live in gitignored `clones/`. The CLI validates Markdown/YAML profiles, runs deterministic rule checks that are honest offline, optionally calls an OpenAI-compatible judge and re-scores in Rust, and exports only public metadata plus rubric.

**Tech Stack:** Rust 2021 (`clap`, `serde`, `serde_json`, `serde_yaml`, `regex`, `ureq`, `tempfile` dev), Markdown + YAML, GitHub Actions, Python unittest/pytest for inherited Distilly tests.

**Spec:** `docs/superpowers/specs/2026-12-27-clone-self-design.md`

## Global Constraints

- Clone-Self version source is root `VERSION`; when the crate exists it MUST equal `[package].version` in `crates/clone-self/Cargo.toml`. This feature sets both to `0.2.0` (from `0.1.0`).
- Upstream `package.json` and root `SKILL.md` keep `version: "1.0.0"`; do not bump or rename upstream package metadata.
- `package.json` `files` and upstream Python tools are not modified. `node bin/distilly.mjs --check-package` MUST pass.
- Rust crate lives at `crates/clone-self`; `clone-self/` is a clean Agent Skill directory with no `Cargo.toml`, `src/`, `target/`, or fixtures.
- `clones/*` is gitignored except `clones/.gitkeep`; `/target/` and `/crates/*/target/` are gitignored.
- Profile files: `profile.yaml`, `self.md`, `persona.md`, `rubric.md`, `evidence.md`, `conflicts.md`, `corrections.md`.
- Rubric criteria max points sum to 100; thresholds `pass > revise`; hard-fail severity is `critical` or `warning`; rule findings use prefix `rule_`.
- Offline verdicts (`--judge off`): critical finding → `REJECT`; warning finding → `REVISE`; none → `NEEDS_JUDGE`; `score` is always `null`. Never fabricate semantic scores.
- Judge verdicts: critical finding or total < `revise` → `REJECT`; total < `pass` or any warning finding → `REVISE`; else `PASS`. Total is recomputed in Rust from rubric weights.
- Judge env vars: `CLONE_SELF_JUDGE_BASE_URL`, `CLONE_SELF_JUDGE_MODEL`, optional `CLONE_SELF_JUDGE_API_KEY`, optional `CLONE_SELF_JUDGE_TIMEOUT_SECS` (default 60). No key or secret is written to reports or logs.
- Judge failure of any kind falls back to a rules-only report with `judge_error` set; exit code stays 0 after a completed evaluation. Validation/config/IO errors exit non-zero.
- `export --share` output contains exactly `README.md`, `profile.yaml`, `rubric.md`; it MUST NOT contain `self.md`, `persona.md`, `evidence.md`, `conflicts.md`, `corrections.md`, owner name, source paths, or private sentinels.
- README root change is limited to a blockquote using only a relative link and no `##` heading/external link/image, so `tests/test_translation_sync.py` still passes.
- Every commit includes the matching entry in `CHANGELOG.md` under `[0.2.0] - 2026-12-27`; version stays `0.2.0` for the whole feature.
- No private Duc content, raw source text, or secrets in committed files. No trap/poison functionality.

## Review Focus

- Malformed profile inputs (missing file, bad YAML/frontmatter, CRLF/BOM, duplicate IDs, missing `[E#]`, bad regex): validation returns all actionable errors and never panics. Pinned in Task 2 tests.
- Vietnamese text and Unicode (case-insensitive action markers and judge quotes, emoji counting, line numbers with multi-byte text): rules and quote grounding use decoded text, not byte slicing. Pinned in Task 3/4 tests.
- Judge returns malformed, fenced, partial, out-of-range, unknown-id, duplicate-criterion, or ungrounded-quote output: judge result is rejected and CLI falls back to rules-only report with `judge_error`. Pinned in Task 4 tests.
- Share export leakage (private sentinel, owner, path, missing/extra files, non-empty output, secret-like rubric): export refuses or excludes as specified. Pinned in Task 5 tests.
- CLI edges (missing/unreadable/empty content, missing env config, output path failure, empty profile dir): non-zero exit or documented fallback with clear message; `--judge off` never touches the network. Pinned in Task 3/4 tests.

---

### Task 1: Rust crate foundation and version pin

**Files:**
- Modify: `.gitignore`, `VERSION`, `CHANGELOG.md`
- Create: `crates/clone-self/Cargo.toml`, `crates/clone-self/src/lib.rs`, `crates/clone-self/src/main.rs`, `crates/clone-self/tests/meta.rs`, `clones/.gitkeep`

**Interfaces:**
- Produces: crate `clone-self` v`0.2.0` with a placeholder CLI binary and `tests/meta.rs` version check.

- [ ] **Step 1: Add ignores and version bump**

Add to `.gitignore`:

```gitignore
# Clone-Self local data and Rust build output
/clones/*
!/clones/.gitkeep
/target/
/crates/*/target/
```

Create `clones/.gitkeep` (empty). Set `VERSION` to `0.2.0\n`. Add `## [0.2.0] - 2026-12-27` at the top of `CHANGELOG.md` with `### Added`; each later task appends its bullet.

- [ ] **Step 2: Write the failing meta test**

In `crates/clone-self/tests/meta.rs`, read `../../VERSION` from `CARGO_MANIFEST_DIR` and assert trimmed content equals `env!("CARGO_PKG_VERSION")`; also assert root `package.json` contains `"version": "1.0.0"` and root `SKILL.md` contains `version: "1.0.0"`.

- [ ] **Step 3: Create the crate manifest and placeholder**

`crates/clone-self/Cargo.toml`:

```toml
[package]
name = "clone-self"
version = "0.2.0"
edition = "2021"
description = "Evidence-grounded self profile validation and content evaluation for Clone-Self"
license = "MIT"

[dependencies]
clap = { version = "4.5", features = ["derive"] }
regex = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde_yaml = "0.9"
ureq = { version = "2.12", features = ["json"] }

[dev-dependencies]
tempfile = "3"
```

`src/lib.rs`: `pub fn crate_ready() -> bool { true }`. `src/main.rs`: `fn main() { println!("clone-self"); }`.

- [ ] **Step 4: Run the meta test and commit**

Run: `cargo test --manifest-path crates/clone-self/Cargo.toml --test meta -- --nocapture`
Expected: PASS, `Cargo.lock` generated. If crates cannot resolve, stop and report network/registry failure; do not fake it.

```bash
git add .gitignore VERSION CHANGELOG.md clones/.gitkeep crates/clone-self/Cargo.toml crates/clone-self/Cargo.lock crates/clone-self/src/lib.rs crates/clone-self/src/main.rs crates/clone-self/tests/meta.rs
git commit -m "feat(clone-self): scaffold rust crate and version source"
```

---

### Task 2: Profile model, rubric parser, and evidence validation

**Files:**
- Create: `crates/clone-self/src/rubric.rs`, `crates/clone-self/src/profile.rs`
- Modify: `crates/clone-self/src/lib.rs`
- Test: inline `#[cfg(test)]` in both modules plus `crates/clone-self/tests/profile_validation.rs`

**Interfaces:**
- `rubric.rs`: `Rubric { schema_version: u32, thresholds: Thresholds, criteria: Vec<Criterion>, hard_fails: Vec<HardFailRule>, checks: Checks, body: String }`; `Severity { Critical, Warning }` serialized lowercase; `CompiledRules`, `CompiledHardFail`; `parse_rubric_md(&str) -> Result<Rubric, Vec<String>>`; `compile_rules(&Rubric) -> Result<CompiledRules, Vec<String>>`; `validate_rubric(&Rubric) -> Vec<String>`.
- `profile.rs`: `ProfileMeta { schema_version, name, slug, owner: Option<String>, language, version, updated, visibility }`; `SourceEntry { id, title }`; `EvidenceEntry { id, title, source, level, confidence }`; `EvidenceIndex { sources, evidence }`; `Profile { dir, meta, rubric, rubric_md, self_md, persona_md, evidence_md, conflicts_md, corrections_md, evidence_index, compiled_rules }`; `parse_evidence_index(&str) -> Result<EvidenceIndex, Vec<String>>`; `extract_evidence_refs(&str) -> Vec<String>`; `find_secret_patterns(&str) -> Vec<&'static str>`; `validate_profile(&Path) -> Result<Profile, Vec<String>>`.
- `lib.rs` exports `pub mod profile; pub mod rubric;`.

**Rules pinned:**
- Profile IDs: slug `^[a-z0-9][a-z0-9-]*$`; source IDs `S\d+`; evidence IDs `E\d+`; evidence refs `[E\d+]` in `self.md` and `persona.md`.
- Evidence headings: `### S1 — title` under a `## Sources` section, `### E1 — title` under `## Evidence`, fields `- Source: S1`, `- Level: verbatim|artifact|impression|inferred`, `- Confidence: high|medium|low`.
- Required files all seven; `self.md`/`persona.md` trimmed non-empty and each has ≥1 `[E#]`; `evidence` has ≥1 source and ≥1 entry; every `[E#]` exists; every evidence `Source` exists.
- Rubric: `schema_version: 1`; unique criteria with slug IDs `^[a-z][a-z0-9_]*$`, `max > 0`, sum = 100; thresholds in 1..=100 with `pass > revise`; unique hard-fail IDs, severity, labels non-empty, all patterns are valid regexes (empty pattern list allowed); checks finite/positive or zero where applicable.
- Secret patterns scanned in every file; error names only the file, never echoes the matched secret.

- [ ] **Step 1: Write failing parser/validation tests** covering: valid fixture-style profile passes; CRLF + UTF-8 BOM accepted; missing `rubric.md` reported; bad YAML reported; duplicate/no-`[E#]`/dangling ref reported; unknown evidence source/level/confidence reported; rubric weight sum ≠ 100 reported; `pass <= revise` reported; bad regex reported; secret-like string assembled at runtime (`format!("sk-{}", "a".repeat(24))`) is rejected without the secret text in the error; `extract_evidence_refs("a [E1] b [E12] [E1]")` returns all three refs.

- [ ] **Step 2: Run tests to confirm failure**

Run: `cargo test --manifest-path crates/clone-self/Cargo.toml profile -- --nocapture`
Expected: compile failure or failing tests because modules are missing.

- [ ] **Step 3: Implement `rubric.rs` and `profile.rs`**

Split frontmatter at the first two `---` lines after newline normalization/BOM stripping. Parse YAML into serde structs, reject unknown severity values, collect errors rather than short-circuit. Implement evidence parsing as a line state machine over `## Sources` / `## Evidence`; ignore unknown sections/keys. `validate_profile` collects every error it can and returns `Err(errors)` only if non-empty. On success compile rules and return `Profile`.

- [ ] **Step 4: Run tests and commit**

Run: `cargo test --manifest-path crates/clone-self/Cargo.toml`
Expected: all meta, unit, and validation tests PASS.

```bash
git add crates/clone-self/src/lib.rs crates/clone-self/src/rubric.rs crates/clone-self/src/profile.rs crates/clone-self/tests/profile_validation.rs CHANGELOG.md
git commit -m "feat(clone-self): validate profiles, rubrics, and evidence"
```

---

### Task 3: Rule engine, reports, CLI validate/eval (offline), and golden fixture

**Files:**
- Create: `crates/clone-self/src/rules.rs`, `crates/clone-self/src/report.rs`, `crates/clone-self/tests/cli_rules_only.rs`
- Create fixtures: `crates/clone-self/tests/fixtures/profile/{profile.yaml,self.md,persona.md,rubric.md,evidence.md,conflicts.md,corrections.md}`, `crates/clone-self/tests/fixtures/content/{pass.md,revise.md,reject.md}`
- Modify: `crates/clone-self/src/lib.rs`, `crates/clone-self/src/main.rs`

**Interfaces:**
- `rules.rs`: `TextStats { chars, words, sentences, paragraphs, avg_sentence_words: f64 (rounded 2), emoji_count }`; `FindingSource { Rule, Judge }` lowercase; `Finding { id, label, severity, source, message, line: Option<usize>, quote: Option<String> }`; `compute_stats(&str) -> TextStats`; `run_rule_checks(content, &TextStats, &CompiledRules) -> Vec<Finding>`.
- `report.rs`: `Verdict` serialized as `"PASS" | "REVISE" | "REJECT" | "NEEDS_JUDGE"` (explicit serde renames); `EvalMode` as `"rules_only" | "llm_judge"`; `ProfileInfo { name, slug, version }`; `CriterionScore { id, label, score, max, reason, evidence: Vec<String> }`; `ScoreSummary { total, max, criteria: Vec<CriterionScore> }`; `Report { schema_version: 1, mode, profile, content, verdict, score: Option<ScoreSummary>, findings: Vec<Finding>, stats: TextStats, judge_error: Option<String> }`; `rules_only_report(&Profile, content_name: &str, content: &str, judge_error: Option<String>) -> Report`; `render_markdown(&Report) -> String`; `render_json(&Report) -> Result<String, serde_json::Error>`; `pub(crate) fn md_cell(&str) -> String`.
- `main.rs`: clap binary `clone-self` with `validate --profile <dir>` and `eval <content> --profile <dir> [--judge off|llm] [--format md|json] [--output <path>]` (`--judge` accepts only `off` for this task; Task 4 adds `llm`).

**Rules pinned:**
- Stats: sentence split on `. ! ? … \n` with alphanumeric pieces; paragraphs = non-empty trimmed lines; avg = words/sentences (0.0 when no sentences, rounded to 2 decimals); emoji ranges `1F300–1FAFF`, `2600–27BF`, `1F1E6–1F1FF`.
- Hard-fail rules run in rubric order; first/earliest match per hard-fail ID only; finding line = 1-based line of match, quote = trimmed matched line; message names the matched phrase.
- Structural checks, in order, all severity `warning`, source `rule`: `rule_min_words` (`min_words`), `rule_long_sentences` (`avg_sentence_words > max_avg_sentence_words`), `rule_emoji_density` (`emoji_count > max_emoji`), `rule_missing_action` (none of `require_action_markers` occurs case-insensitively as substring). IDs/labels are fixed in code: “Bài quá ngắn”, “Câu quá dài”, “Quá nhiều emoji”, “Thiếu bước hành động”.
- Verdicts offline exactly as Global Constraints. Markdown report sections: header metadata, `## Điểm theo tiêu chí` (rubric table or note that semantic scoring was not run), `## Hard-fail & cảnh báo`, `## Thống kê văn bản`, `## Gợi ý sửa (ưu tiên)` with at most 3 suggestions. Escape `|` in table cells. `eval` refuses empty/whitespace-only content with exit 1.

- [ ] **Step 1: Create synthetic fixture**

Use labels in Vietnamese and profile `Demo-self`/owner `Demo Owner`. Rubric criteria: `voice` 25, `values` 25, `thinking` 30, `impact` 20; thresholds pass 80/revise 60. Hard-fails: `guaranteed_result` critical patterns `(?i)\bđảm bảo\b`, `(?i)\b100\s*%\b`, `(?i)chắc chắn giảm`; `clickbait` warning pattern `(?i)\b(sốc|bí mật|kinh hoàng)\b`; `reader_shaming` critical pattern `(?i)\b(đồ lười|vô dụng)\b`. Checks: `min_words: 25`, `max_avg_sentence_words: 28.0`, `max_emoji: 3`, `require_action_markers: ["thử", "gửi", "bắt đầu", "chọn"]`. Evidence contains the sentinel `PRIVATE-SENTINEL-DO-NOT-EXPORT` and a path `C:\private\demo-notes.md`.
Content fixtures: `pass.md` must be clean, ≥25 words, short sentences, and contain “bắt đầu”/“thử”; `revise.md` contains “Bí mật” and no critical phrase; `reject.md` contains “đảm bảo giảm 10kg” and “100%”.

- [ ] **Step 2: Write failing unit/integration tests**

Unit tests in `rules.rs`/`report.rs` for stats on Vietnamese Unicode, 4-emoji string, each structural check, earliest-match line, `md_cell`. Integration `tests/cli_rules_only.rs` runs `env!("CARGO_BIN_EXE_clone-self")` with fixture paths and asserts via parsed JSON:
- clean → `NEEDS_JUDGE`, `score: null`, `findings: []`, `mode: "rules_only"`;
- revise → `REVISE` with `clickbait`;
- reject → `REJECT` with critical `guaranteed_result` and line number;
- markdown output contains `NEEDS_JUDGE`/table/stat lines;
- `validate` exit 0 + `OK`; nonexistent profile exit 1; empty content exit 1; unreadable content path exit 1; `--format json --output file.json` writes valid JSON and stdout stays empty.

- [ ] **Step 3: Run tests to confirm failure**

Run: `cargo test --manifest-path crates/clone-self/Cargo.toml cli_rules_only -- --nocapture`
Expected: compile failure / missing binary behavior.

- [ ] **Step 4: Implement `rules.rs`, `report.rs`, CLI wiring**

Clap `ValueEnum` for formats. `eval` loads profile with `validate_profile`; profile errors print each error to stderr and exit 1. Print markdown/json to stdout or write with trailing newline to `--output`.

- [ ] **Step 5: Run tests and commit**

Run: `cargo test --manifest-path crates/clone-self/Cargo.toml`
Expected: all tests PASS including meta and validation.

```bash
git add crates/clone-self/src crates/clone-self/tests CHANGELOG.md
git commit -m "feat(clone-self): add rule engine, reports, and offline eval CLI"
```

---

### Task 4: Optional LLM judge, mock-server tests, fallback

**Files:**
- Create: `crates/clone-self/prompts/judge_system.md`, `crates/clone-self/src/judge.rs`, `crates/clone-self/tests/cli_judge.rs`
- Modify: `crates/clone-self/src/lib.rs`, `crates/clone-self/src/report.rs`, `crates/clone-self/src/main.rs`

**Interfaces:**
- `judge.rs`: `JudgeConfig { base_url: String, model: String, api_key: Option<String>, timeout_secs: u64 }`; `JudgeConfig::from_env() -> Result<JudgeConfig, String>`; `JudgeCriterion { id, score: u32, reason, evidence: Vec<String> }`; `JudgeHardFail { id, reason, evidence: Vec<String> }`; `JudgeResult { criteria: Vec<JudgeCriterion>, hard_fails: Vec<JudgeHardFail> }`; `build_user_prompt(&Profile, content: &str) -> String`; `parse_judge_content(raw: &str, &Profile, content: &str) -> Result<JudgeResult, String>`; `call_judge(&JudgeConfig, &Profile, content: &str) -> Result<JudgeResult, String>`.
- `report.rs`: add `judged_report(&Profile, content_name: &str, content: &str, judge: JudgeResult) -> Report`; it recomputes total/max, maps rubric labels/severities, merges judge hard-fails not already found by rules, applies judge verdict logic.
- `main.rs`: `--judge llm` validates config and calls judge; on any error prints a warning to stderr and renders `rules_only_report(..., Some(error))`; never exits non-zero for a completed fallback evaluation.

**Judge request/response pinned:**
- POST `{base_url trimmed of trailing /}/chat/completions` unless base already ends with `/chat/completions`; JSON body `{model, temperature: 0, messages: [system, user]}`; `Authorization: Bearer <key>` only when key is non-empty; timeout from config default 60s.
- System prompt (`include_str!("../prompts/judge_system.md")`) requires raw JSON only with `criteria: [{id, score, reason, evidence}]` and optional `hard_fails: [{id, reason, evidence}]`; scores integers in range; evidence items are exact quotes copied from the content; no extra keys required.
- Response parsing: take `choices[0].message.content`; strip optional Markdown code fences and slice first `{` to last `}`; raw criteria scores parsed as signed integers to reject negatives.
- Validation rejects missing/unknown/duplicate criterion IDs, scores outside `0..=max`, empty reasons, empty evidence, any quote not found after whitespace-collapse + lowercase normalization, unknown/duplicate hard-fail IDs, or any hard-fail without grounded evidence.
- Env names and fallback behavior per Global Constraints. Only API key optional; missing/invalid base URL or model is a judge failure, not a crash.

- [ ] **Step 1: Write failing unit tests**

In `judge.rs` tests: `parse_judge_content` accepts plain JSON and fenced JSON; grounding ignores case/extra whitespace; rejects each invalid case listed above. `build_user_prompt` includes profile self/persona text, rubric criterion labels/max, hard-fail IDs/labels/severities, and the full content.

- [ ] **Step 2: Write failing mock-server CLI tests**

In `tests/cli_judge.rs`, local `TcpListener` on `127.0.0.1:0` serves one HTTP response per test and captures the request. Child CLI env sets base URL `http://<addr>/v1`, model `mock-model`, API key `test-key`. Assert:
- clean fixture + judge scores 22/23/26/19 → `PASS`, total 90, `mode: "llm_judge"`, criteria in rubric order, request path `/v1/chat/completions` and `Authorization: Bearer test-key`;
- revise fixture + judge 18/17/21/14 → `REVISE`, total 70;
- reject fixture + judge 24/24/29/19 (all high) → still `REJECT` because of rule critical hard-fail;
- HTTP 500 → exit 0, `mode: "rules_only"`, `score: null`, offline verdict preserved, `judge_error` non-null;
- ungrounded quote or invalid JSON in judge content → same fallback;
- `--judge llm` with judge env vars removed → fallback with `judge_error`, never prints `test-key`.

- [ ] **Step 3: Run tests to confirm failure**

Run: `cargo test --manifest-path crates/clone-self/Cargo.toml judge -- --nocapture`
Expected: compile failure / failing tests.

- [ ] **Step 4: Implement judge, aggregate, and CLI fallback**

Use `ureq::AgentBuilder::new().timeout(Duration::from_secs(cfg.timeout_secs)).build()`. Keep error strings free of request headers and API keys. After valid judge, rule findings remain first; judge findings for already-found IDs are dropped; total is computed from rubric max/criteria order.

- [ ] **Step 5: Run tests and commit**

Run: `cargo test --manifest-path crates/clone-self/Cargo.toml`
Expected: all PASS.

```bash
git add crates/clone-self/prompts/judge_system.md crates/clone-self/src crates/clone-self/tests CHANGELOG.md
git commit -m "feat(clone-self): add optional LLM judge with safe fallback"
```

---

### Task 5: Share-safe export

**Files:**
- Create: `crates/clone-self/src/export.rs`, `crates/clone-self/tests/cli_export.rs`
- Modify: `crates/clone-self/src/lib.rs`, `crates/clone-self/src/main.rs`

**Interfaces:**
- `export.rs`: `SharedProfile { schema_version, name, slug, language, version, updated, visibility }`; `pub fn export_share(profile: &Profile, output_dir: &Path) -> Result<Vec<PathBuf>, Vec<String>>`.
- `main.rs`: `export --profile <dir> --share --output <dir>`; missing `--share` → clear error exit 1.

**Rules pinned:**
- Output dir must not exist, or must exist and be an empty directory; otherwise error before writing.
- Write exactly `profile.yaml` (SharedProfile with `visibility: shared`, no `owner`), `rubric.md` (original rubric Markdown), `README.md` (title, public metadata without owner, criteria table, `Tổng điểm tối đa: 100`, pass/revise thresholds, hard-fail ID/label/severity table without regex patterns, explicit note that self/persona/evidence/conflicts/corrections/sources are not included).
- Scan all three generated contents with `find_secret_patterns` before writing; return `Err` naming the file if found.
- On success print each written path; exit 0.

- [ ] **Step 1: Write failing integration tests**

`tests/cli_export.rs`: export fixture to a fresh temp dir succeeds; files exactly `README.md`, `profile.yaml`, `rubric.md`; no forbidden files; concatenated output lacks `PRIVATE-SENTINEL-DO-NOT-EXPORT`, `Demo Owner`, `C:\private`, `self.md`, pattern text `(?i)`; `profile.yaml` has `visibility: shared` and no `owner:`; README contains the rubric criteria table, thresholds `80`/`60`, and hard-fail labels/severities, but no regex patterns. second run on same non-empty dir exits 1 and leaves files unchanged; missing `--share` exits 1; rubrics without patterns still export (empty patterns accepted).

- [ ] **Step 2: Run tests to confirm failure**

Run: `cargo test --manifest-path crates/clone-self/Cargo.toml cli_export -- --nocapture`
Expected: failure because `export` is not implemented.

- [ ] **Step 3: Implement export and CLI**

Use `serde_yaml::to_string` for SharedProfile. Reuse `report::md_cell` for table cells. Build strings fully, scan secrets, then create directories/write.

- [ ] **Step 4: Run tests and commit**

Run: `cargo test --manifest-path crates/clone-self/Cargo.toml`
Expected: all PASS.

```bash
git add crates/clone-self/src crates/clone-self/tests CHANGELOG.md
git commit -m "feat(clone-self): export share-safe profile bundle"
```

---

### Task 6: Clean Agent Skill, prompts, and templates

**Files:**
- Create: `clone-self/SKILL.md`, `clone-self/prompts/{self_intake.md,self_analyzer.md,mental_models.md,rubric_builder.md,correction_handler.md}`, `clone-self/templates/{profile.yaml,self.md,persona.md,rubric.md,evidence.md,conflicts.md,corrections.md}`
- Create: `crates/clone-self/tests/skill_assets.rs`

**Interfaces:**
- `clone-self/SKILL.md` frontmatter: `name: clone-self`, `description` mentioning self-distill/profile/update/rubric/content evaluation/share export, `version: "0.2.0"`.
- Skill routes: create/update self profile → read `prompts/self_intake.md`, `self_analyzer.md`, `mental_models.md`, `rubric_builder.md`; correction → `correction_handler.md`; evaluation → run `clone-self validate` and `clone-self eval` (or follow rubric manually and label manual mode); sharing → `clone-self export --share`.
- Prompts must be original Vietnamese-first instructions, no copied third-party text. Cover: consent + source priority + privacy; evidence levels/confidence/conflicts; mental-model triple check + honesty boundaries; rubric weights/hard-fails/checks and offline verdicts; correction history/version bump with `CHANGELOG.md` only for repo changes.
- Templates show the exact schema from Task 2/3 (placeholder content without fake `[E#]` claims that would validate as a real profile).

- [ ] **Step 1: Write failing skill asset tests**

`tests/skill_assets.rs` asserts: required files exist; `clone-self/SKILL.md` frontmatter has `name: clone-self` and `version: 0.2.0`; no `Cargo.toml`, `src`, or `target` under `clone-self/`; template `profile.yaml` and `rubric.md` parse with the library; prompts mention required keywords/sections (evidence levels, confidence, conflict, mental model, rubric, correction, privacy); filling template placeholders with synthetic refs `[E1]` parses as a valid profile using library functions.

- [ ] **Step 2: Run tests to confirm failure**

Run: `cargo test --manifest-path crates/clone-self/Cargo.toml skill_assets -- --nocapture`
Expected: failure because assets are missing.

- [ ] **Step 3: Write `SKILL.md`, five prompts, seven templates**

Keep each prompt focused and actionable; include exact file names, schema keys, verdicts, and the privacy/share rule. Templates use ASCII YAML keys with Vietnamese labels and instructions.

- [ ] **Step 4: Run tests and commit**

Run: `cargo test --manifest-path crates/clone-self/Cargo.toml`
Expected: all PASS.

```bash
git add clone-self crates/clone-self/tests/skill_assets.rs CHANGELOG.md
git commit -m "feat(clone-self): add agent skill prompts and templates"
```

---

### Task 7: Build local Duc-self v0 from the four approved sources

**Files (gitignored local output):**
- Create: `clones/duc-self/{profile.yaml,self.md,persona.md,rubric.md,evidence.md,conflicts.md,corrections.md}`

**Inputs (read-only, approved in spec; do not copy raw text into repo):**
- `E:\AI\Digital Control - Calo Track + Lai Duc AI\Personal Brading\Context\CALOTRACK_LAI_DUC_VOICE_PERSONALITY_FROM_SHREDAN72_STUDY_2026-06-01.md`
- `E:\AI\Digital Control - Calo Track + Lai Duc AI\Personal Brading\Context\CALOTRACK_LAI_DUC_UGC_IDENTITY_RULE_2026-05-31.md`
- `E:\AI\Rushupload\Social Agent\Personality\Agent.md`
- `E:\AI\Rushupload\Social Agent\Personality\Persona-Engine.md`

**Content pinned:**
- `profile.yaml`: schema 1, name `Duc-self`, slug `duc-self`, owner `Lại Đức`, language `vi`, version `0.1.0`, updated `2026-12-27`, visibility `local`.
- `evidence.md`: four sources S1–S4 with absolute source paths; 12–16 evidence entries E1–E14 covering calm founder-coach voice, non-blaming correction, helpful certainty/pauses, one-idea-per-paragraph and example→action, anti-hype words, Social Agent plain-Vietnamese style and anti-clickbait rules, taste boundaries, pre-write process, 5-second test, safety boundaries, Persona Engine four layers/critic tests, voice ladder/anti-drift, identity-first UGC priority. Each has valid level/confidence; no invented facts.
- `self.md`: sections Identity & scope, Hard rules, Values, Decision style, Blind spots/contradictions, Self memory, Source map, Open questions; cites `[E#]`; explicit scope limit that sources are content/brand docs, not full biography; no MBTI claim.
- `persona.md`: sections Voice & expression DNA, Mental models (3–4 derived models explicitly marked as content-domain models), Decision heuristics, Anti-patterns, Honesty boundaries, Evaluation lens; cites `[E#]`; no claim that derived models are private-life traits.
- `rubric.md`: criteria 25/25/30/20, thresholds 80/60. Hard-fails: `guaranteed_result` critical (đảm bảo, 100%, chắc chắn giảm, siêu chính xác, thần kỳ), `clickbait` warning (sốc/bí mật/kinh hoàng/đừng bỏ qua/ai cũng nên biết), `reader_shaming` critical (đồ lười/đồ vô dụng/thật vô dụng/kém cỏi), `lecturing_tone` warning with `patterns: []` (judge-only). Checks: `min_words: 30`, `max_avg_sentence_words: 26.0`, `max_emoji: 2`, action markers `["thử","gửi","hỏi","bắt đầu","chọn","xem","nhắn","viết"]`. Body explains rule findings are signals, judge handles semantics, offline never invents scores.
- `conflicts.md`: no confirmed personal conflict; note Lại Đức AI vs CaloTrack tone difference is brand-context, not contradiction; missing personal-life/MBTI sources. `corrections.md`: empty log template.
- Do not edit or copy files under `E:\AI\Digital Control...` or `E:\AI\Rushupload\...`.

- [ ] **Step 1: Write the seven local files**

- [ ] **Step 2: Validate and evaluate with the built binary**

Run: `cargo run --manifest-path crates/clone-self/Cargo.toml -- validate --profile clones/duc-self`
Expected: `OK` with 4 criteria, 4 sources, evidence count.
Run: `cargo run --manifest-path crates/clone-self/Cargo.toml -- eval crates/clone-self/tests/fixtures/content/pass.md --profile clones/duc-self --judge off`
Expected: `NEEDS_JUDGE` (or a rule warning if the synthetic fixture hits Duc checks; adjust fixture only if truly justified, never weaken Duc rules to force clean).
Run: `git status --short --ignored | Select-String clones` / `git check-ignore -v clones/duc-self/self.md`
Expected: Duc-self files are ignored and absent from `git status --short` tracked/untracked list.

---

### Task 8: Docs, Distilly routing, CI, final verification, commit, push

**Files:**
- Create: `CLONE_SELF.md`, `.github/workflows/clone-self.yml`
- Modify: `README.md` (one short blockquote near top, relative link only), `SKILL.md` (one route row), `CHANGELOG.md` (complete `[0.2.0]`), `VERSION`/`Cargo.toml` already `0.2.0`

**Docs content pinned:**
- `CLONE_SELF.md` (Vietnamese): what Clone-Self is, repo map, quick start (`validate`, `eval`, `export --share`), offline vs judge modes and verdicts, env vars, rubric/profile schema summary, privacy (public fork, `clones/` ignored, share excludes private files), upstream compatibility/versioning, test commands. Mention Duc-self v0 scope and sources without copying private content.
- Root `README.md` blockquote e.g. `> **Clone-Self fork:** ... [Clone-Self docs](CLONE_SELF.md).` — no `##`, image, or http link.
- Root `SKILL.md`: add one row in routing table for Clone-Self requests → `clone-self/SKILL.md`; keep frontmatter version `1.0.0`.
- CI `.github/workflows/clone-self.yml` on push/pull_request: `rust` job (checkout, dtolnay/rust-toolchain@stable, `cargo test --manifest-path crates/clone-self/Cargo.toml --locked`, `node bin/distilly.mjs --check-package`); `upstream-python` job (checkout, setup-python 3.13, `pip install pytest requests`, `python -m pytest tests -q`).
- Final `CHANGELOG.md` `[0.2.0] - 2026-12-27` lists: crate/CLI, profile validation, rule engine, LLM judge, share export, Agent Skill/templates, docs/CI. `package.json`/`SKILL.md` stay 1.0.0.

- [ ] **Step 1: Write docs, route, CI**

- [ ] **Step 2: Run full verification**

Run each and record results:
- `cargo test --manifest-path crates/clone-self/Cargo.toml --locked` → all PASS.
- `node bin/distilly.mjs --check-package` → valid.
- `uv run --python 3.13 --with pytest --with requests python -m pytest tests/test_translation_sync.py tests/test_skill_entrypoint_docs.py tests/test_owner_profile.py tests/test_skill_writer.py -q` → all PASS.
- Local Windows full pytest is known to have 12 POSIX-assumption failures (spec §7) and can write a skill artifact into `~/.claude/skills`; do NOT run it unguarded again. Upstream full suite runs in CI (Linux). WSL is not installed on this machine (`wsl --status` exit 50).
- `git diff 0afc45c -- package.json` empty; `git diff -- package.json` only unchanged upstream.
- Scan repo for secret patterns and sentinel: `rg -n "PRIVATE-SENTINEL|sk-[A-Za-z0-9_-]{20,}" --glob '!CHANGELOG.md'` should find nothing.
- `git status --short --ignored` confirms `clones/duc-self` ignored and no build artifacts staged.

- [ ] **Step 3: Commit and push to fork**

```bash
git add CLONE_SELF.md README.md SKILL.md CHANGELOG.md .github/workflows/clone-self.yml
git commit -m "docs(clone-self): document v1, add CI, and route self requests"
git push origin dot-skill
```

- [ ] **Step 4: CI follow-up**

After push, try enabling/running the fork's `clone-self` workflow via GitHub API if Actions is available; if GitHub refuses (fork Actions disabled/not permitted), report that as external limitation with the workflow file and exact CI command, not as a code failure. Do not rewrite history or force-push.

---

## Self-Review

- Spec coverage: §5.1 layout → Tasks 1/6; §5.2 Duc-self → Task 7; §5.3 rubric/verdicts → Tasks 2/3/4; §5.4 CLI → Tasks 3/4/5; §5.5 integration → Task 8; §5.6 privacy/anti-distill → Tasks 1/5/7/8; §7 tests/acceptance → Tasks 1–8. Maximum Scope adds share export (Task 5) and CI (Task 8).
- Type consistency: `Severity` is owned by `rubric.rs` and reused by `rules.rs`/`report.rs`; `CompiledRules` is built once in `validate_profile`; report field names match JSON assertions in tests; `JudgeResult` fields are mapped once in `judged_report`.
- Review Focus inputs each have a named test in Tasks 2–5.
- No task asks to modify upstream Python tools or package metadata.
