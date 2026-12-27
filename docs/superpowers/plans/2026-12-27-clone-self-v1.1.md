# Clone-Self v1.1 (Maximum Scope) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Close both deferred minors from v1, add optional self-report intake, support extra judge headers, run a real LLM-judge smoke test and calibrate the Duc-self rubric on real content, then release Clone-Self `0.3.0`.

**Architecture:** Keep the v1 layout: Markdown Skill in `clone-self/`, Rust crate in `crates/clone-self/`, private profiles in gitignored `clones/`. Judge config gains optional `CLONE_SELF_JUDGE_EXTRA_HEADERS` (JSON object) for OpenAI-compatible gateways that require routing headers; quote text is never echoed in `judge_error`. No raw Duc content or credentials enter the repo.

**Tech Stack:** Rust 2021 (`clap`, `serde`, `serde_json`, `serde_yaml`, `regex`, `ureq`), Markdown/YAML, PowerShell helper in `%TEMP%` for the real OpenCode Go smoke test, GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-27-clone-self-design.md`; previous plan: `docs/superpowers/plans/2026-12-27-clone-self-v1.md`.

## Global Constraints

- Clone-Self version becomes `0.3.0` in `VERSION`, `crates/clone-self/Cargo.toml`, and `clone-self/SKILL.md`; upstream `package.json` and root `SKILL.md` stay `1.0.0`.
- `CHANGELOG.md` gets `## [0.3.0] - 2026-12-27`; every task commit appends its bullet there.
- Judge success format stays: JSON object with `criteria` and optional `hard_fails`; quote grounding, score range, total recomputation and fallback rules stay as v1.
- `CLONE_SELF_JUDGE_EXTRA_HEADERS` is optional JSON object of string header names to string values. It MUST reject `Authorization` (case-insensitive), invalid header names, and values containing CR/LF; errors never echo header values.
- `judge_error` MUST NOT contain raw model-supplied quote text. Errors reference criterion/hard-fail ID and evidence index only.
- `--judge off` MUST NOT read/validate judge env vars or make network calls, even if judge env vars contain poisoned values.
- Self-report template is optional; MBTI is recorded only if the owner explicitly self-reports it. Never infer or fabricate MBTI or personal facts.
- Real calibration uses approved CaloTrack content read-only from `E:\AI\Digital Control - Calo Track + Lai Duc AI\Personal Brading\Context\CALOTRACK_7_DAY_CONTENT_SCHEDULE_2026-10-12.md`; raw extracts live only in `%TEMP%`, never in the repo or calibration report.
- Real judge smoke test uses OpenCode Go via runtime credentials from `~/.local/state/opencode/service.json` + `~/.config/opencode/scripts/graphify_opencode_env.py`; never print/store tokens, tokens only in child-process env, no keys in committed files or reports.
- `clones/` remains gitignored except `.gitkeep`; `clone-self/` stays Markdown-only plus `templates/profile.yaml`.
- README root diff vs upstream remains only the Clone-Self blockquote. `package.json` untouched.

## Review Focus

- Extra headers: invalid JSON, non-object, non-string, bad header name, CR/LF in value, empty value, `Authorization` override, case variants (`authorization`, `AUTHORIZATION`) → config error/fallback, never echo value; valid headers sent alongside canonical `Authorization: Bearer <key>` and standard headers. Pinned in Task 1 tests.
- Judge quote leak: ungrounded criterion/hard-fail quote text (distinct sentinel) never appears in parser error, CLI `judge_error`, or stderr. Pinned in Task 1 tests.
- CLI fallback for malformed judge schema: out-of-range score, unknown criterion, duplicate criterion, missing criterion, unknown hard-fail → rules-only fallback with `judge_error`. `--judge off` with poisoned judge env still returns rule-only report, no `judge_error`, no key echoes. Pinned in Task 3 tests.
- Self-report template: optional, never required for validation; includes explicit `MBTI (self-report, không bắt buộc)`, a "không suy diễn" rule, and does not create fake claims. Pinned in Task 2 tests.
- Calibration: real good posts and a generic negative receive defensible judge scores; thresholds either stay or change with written rationale; report contains no raw content, owner name, source paths, or secrets. Pinned in Task 4.

---

### Task 1: Version 0.3.0 + judge extra headers + no quote echo

**Files:**
- Modify: `VERSION`, `crates/clone-self/Cargo.toml`, `clone-self/SKILL.md`, `CHANGELOG.md`
- Modify: `crates/clone-self/src/judge.rs`, `crates/clone-self/tests/cli_judge.rs`, `crates/clone-self/tests/judge_parse.rs`, `crates/clone-self/tests/skill_assets.rs`
- Create: `docs/superpowers/plans/2026-12-27-clone-self-v1.1.md` (this file)

**Interfaces:**
- `JudgeConfig` gains `pub extra_headers: Vec<(String, String)>`.
- `JudgeConfig::from_env()` reads optional `CLONE_SELF_JUDGE_EXTRA_HEADERS`.
- New helper `parse_extra_headers(raw: &str) -> Result<Vec<(String, String)>, String>` (private, unit-tested inline).

**Steps:**

- [ ] **Step 1: Write failing tests**
  - `tests/cli_judge.rs`: generalize mock helper to accept extra child env; add `extra_headers_are_sent_with_canonical_auth` (env `CLONE_SELF_JUDGE_EXTRA_HEADERS={"x-test-header":"abc","User-Agent":"clone-self-test"}` → request contains `x-test-header: abc`, `user-agent: clone-self-test`, still `authorization: bearer test-key`).
  - Add config-error tests via CLI without a server: `forbidden_authorization_header_falls_back` (`{"Authorization":"Bearer evil"}` → rules-only fallback, `judge_error` mentions `Authorization`, not `evil`); `invalid_extra_headers_do_not_echo_values` (value containing `bad\r\nvalue` or `SECRET-HEADER-VALUE` → fallback, `judge_error` non-null, no secret value echoed).
  - `tests/judge_parse.rs`: change ungrounded quote tests to a distinct sentinel quote and assert error contains `grounded` and does NOT contain the quote; same for hard-fail ungrounded quote.
  - `tests/cli_judge.rs`: update `ungrounded_quote_falls_back_to_rules_only` to sentinel quote and assert `judge_error`, stderr, stdout never contain it.
  - `tests/skill_assets.rs`: update expected skill version for `SKILL.md` frontmatter from `0.2.0` to `0.3.0` (to match `VERSION` bump).
- [ ] **Step 2: Run tests to confirm RED**
  - `cargo test --manifest-path crates/clone-self/Cargo.toml judge -- --nocapture` → fails on missing extra-header behavior and quote echo.
- [ ] **Step 3: Implement**
  - Bump `VERSION` to `0.3.0`, Cargo package version to `0.3.0`, `clone-self/SKILL.md` version to `"0.3.0"`, add `## [0.3.0] - 2026-12-27` to `CHANGELOG.md`; run `cargo update -p clone-self --manifest-path crates/clone-self/Cargo.toml` or let Cargo refresh `Cargo.lock`.
  - In `judge.rs`: implement `parse_extra_headers` using `serde_json::Value`; valid header-name chars are ASCII alphanumeric or `!#$%&'*+-.^_`|~`; reject empty name, non-string key/value, CR/LF/other control chars in values, and `authorization` case-insensitively. Error messages never contain header values. `from_env` reads the extra env and stores `extra_headers`. `call_judge` applies extra headers first, then standard `Content-Type`, `Accept`, and `Authorization` (key wins). Unit tests for each invalid case and no-value-echo.
  - In `parse_judge_content`, replace ungrounded error messages with `criterion '<id>' evidence #<n> is not grounded in content` and `hard-fail '<id>' evidence #<n> is not grounded in content` (loop with `enumerate()`); no quote interpolation.
- [ ] **Step 4: Run tests and commit**
  - `cargo test --manifest-path crates/clone-self/Cargo.toml` → all PASS.
  - Commit the plan file, version bump, judge changes/tests with changelog bullet: `feat(clone-self): add judge extra headers and stop echoing quotes (v0.3.0)`.

---

### Task 2: Optional self-report template + Skill/prompt updates

**Files:**
- Create: `clone-self/templates/self_report.md`
- Modify: `clone-self/SKILL.md`, `clone-self/prompts/self_intake.md`, `clone-self/prompts/self_analyzer.md`, `CHANGELOG.md`
- Modify: `crates/clone-self/tests/skill_assets.rs`

**Interfaces:**
- Template sections: `## Thông tin tự khai`, `## MBTI (self-report, không bắt buộc)`, `## Giá trị và động lực`, `## Giọng viết ngoài thương hiệu`, `## Điều không muốn hồ sơ đại diện`, `## Ghi chú về nguồn`.
- Self-report is saved as a source note (e.g., `clones/<slug>/sources/self_report.md`), NOT one of the 7 required root files; validation ignores extra files.

**Steps:**

- [ ] **Step 1: Write failing tests**
  - `tests/skill_assets.rs`: add `templates/self_report.md` to REQUIRED; assert saved file list for filled-template validation excludes `self_report.md` (so root profile stays 7 files); add assertions that `self_report.md` contains `MBTI`, `self-report`, `không bắt buộc`, `không suy diễn`; `SKILL.md` body mentions `templates/self_report.md`; combined prompts lower contains `self-report` and `mbti`.
- [ ] **Step 2: Run skill asset test to confirm RED**
  - `cargo test --manifest-path crates/clone-self/Cargo.toml --test skill_assets` → fails on missing self-report template/mentions.
- [ ] **Step 3: Create template and update Skill/prompts**
  - Write `self_report.md` as a fill-in template with clear "không bắt buộc" and "chỉ ghi nếu chính bạn nêu rõ; không suy diễn từ chữ viết" instructions; no placeholders that could accidentally validate as a profile (it is a source note, not a profile file).
  - In `SKILL.md`: route/creation step says optionally ask owner to fill `templates/self_report.md`, save at `clones/<slug>/sources/self_report.md`, and cite as a source if used; checklist mention.
  - In `prompts/self_intake.md`: point 7 and step 4 mention optional self-report file; keep existing "im lặng" and "không suy diễn" text intact.
  - In `prompts/self_analyzer.md`: note that self-report content, when provided, is evidence with source label, not a license to invent other facts.
- [ ] **Step 4: Run tests and commit**
  - `cargo test --manifest-path crates/clone-self/Cargo.toml` → all PASS.
  - Commit with changelog bullet: `feat(clone-self): add optional self-report intake template`.

---

### Task 3: CLI fallback coverage and poisoned judge env for `--judge off`

**Files:**
- Modify: `crates/clone-self/tests/cli_judge.rs`, `CHANGELOG.md`

**Interfaces:** tests only; production behavior unchanged from Task 1.

**Steps:**

- [ ] **Step 1: Add tests first and run to confirm they pass/fail appropriately**
  - In `tests/cli_judge.rs` add `malformed_judge_schema_falls_back_to_rules_only` with a table built from `judge_json([22,23,26,19], PASS_EVIDENCE, json!([]))`:
    - out-of-range: `criteria[0].score = 99`;
    - unknown criterion: `criteria[0].id = "mystery"`;
    - duplicate criterion: `criteria[1].id = "voice"`;
    - missing criterion: remove `criteria[0]`;
    - unknown hard-fail: `hard_fails = [{"id":"made_up","reason":"x","evidence":["một ý duy nhất"]}]`.
    Each case via mock server; assert exit success, `mode == "rules_only"`, `verdict == "NEEDS_JUDGE"`, `score` null, `judge_error` non-null, no `test-key` in outputs.
  - Add `judge_off_ignores_poisoned_judge_env`: run `eval content/pass.md --profile fixture --judge off --format json` with env `CLONE_SELF_JUDGE_BASE_URL=http://127.0.0.1:9/v1`, `CLONE_SELF_JUDGE_MODEL=poison-model`, `CLONE_SELF_JUDGE_API_KEY=poisoned-key-CLONE-SELF`, `CLONE_SELF_JUDGE_EXTRA_HEADERS=not-json`; assert success, `mode == "rules_only"`, `verdict == "NEEDS_JUDGE"`, `judge_error` null, output does not contain `poisoned-key-CLONE-SELF`.
- [ ] **Step 2: Run test file**
  - `cargo test --manifest-path crates/clone-self/Cargo.toml --test cli_judge` → all PASS (these pin behavior added in v1/Task 1; if any fails, fix the production cause under systematic debugging).
- [ ] **Step 3: Commit**
  - Commit tests + changelog bullet: `test(clone-self): cover judge malformed-schema fallback and poisoned env`.

---

### Task 4: Real LLM-judge smoke test and rubric calibration

**Files:**
- Create: `docs/calibration/2026-12-27-duc-self-calibration.md`
- Modify local-only (gitignored): `clones/duc-self/rubric.md` (thresholds/notes only if calibration justifies), `clones/duc-self/profile.yaml`/`corrections.md` if profile version changes
- Modify: `CHANGELOG.md`, `CLONE_SELF.md` (calibration link)

**Real judge transport (no secrets printed):**
- Run a PowerShell helper from `%TEMP%` that reads OpenCode service state at `~/.local/state/opencode/service.json`, gets the active `opencode` OAuth token and metadata (`orgID`) via the loopback API (Basic auth only in-process), reads model from `~/.config/opencode/scripts/graphify_opencode_env.py`, builds `CLONE_SELF_JUDGE_EXTRA_HEADERS` JSON `{"User-Agent":"opencode/2.6.6","x-opencode-org-id":"<orgID>","x-opencode-session":"clone-self-smoke"}`, sets `CLONE_SELF_JUDGE_BASE_URL=https://opencode.ai/inference/go/openai/v1`, `CLONE_SELF_JUDGE_MODEL=<session model>`, `CLONE_SELF_JUDGE_API_KEY=<token>` only in the child process env, runs the release/debug `clone-self` binary, and prints only report fields. Never echo token or headers.
- Pre-check: a small chat completion probe returned `{"ok":true}` with this transport (2026-12-27).

**Calibration inputs (all in `%TEMP%`, never committed):**
- 3 ready-to-publish Facebook hero posts extracted from the approved schedule file `CALOTRACK_7_DAY_CONTENT_SCHEDULE_2026-10-12.md` (Mon/Tue/Wed 12:00 posts), stripped of Markdown `> ` markers.
- 1 synthetic generic-negative post written for calibration (e.g., “5 bí quyết thay đổi cuộc sống… hãy tin vào bản thân…” with action marker but no concrete proof, no hard-fail phrase).
- Run for each input with `--profile clones/duc-self`:
  1. `eval <file> --judge off --format json` (offline findings);
  2. `eval <file> --judge llm --format json` (real judge) with real env only in child process.
- Record for each item: label/source description, word count, offline verdict/findings, judge mode/verdict/total, per-criterion scores, judge_error (if any), and one-line observation. Do not include raw post text in the report.

**Calibration rule:**
- Expected: 3 good real posts should be `PASS` or high `REVISE`; generic negative should be `REVISE`/`REJECT` and score materially lower.
- If a good real post is below `pass` while the negative is clearly separated and the judge reasons are sound, consider lowering `pass` (e.g., 78) or keeping 80 with documented reason; if generic negative scores above `revise`, consider raising `revise`/tightening criterion guidance. Apply any threshold change to `clones/duc-self/rubric.md` (local) and explain in report; never weaken hard-fail rules just to make content pass.
- If real judge fails due external service, record the exact error category (no secrets), keep thresholds, and mark calibration blocked in the report and final message. Do not fabricate scores.

**Steps:**

- [ ] **Step 1: Extract temp inputs and run offline + real judge** (script in `%TEMP%`; guard/clear env in `finally`; parse JSON only, never print token).
- [ ] **Step 2: Write calibration report** with metadata (date, model, profile version, 4 inputs, score table, threshold decision, limitations) and no raw content/owner/path/secret.
- [ ] **Step 3: Update local Duc-self calibration note/version only if justified**; validate with `clone-self validate --profile clones/duc-self`; ensure local files remain gitignored.
- [ ] **Step 4: Commit report + changelog bullet** (`docs(clone-self): add Duc-self real judge calibration report`); if report blocked, still commit honest BLOCKED status and do not change thresholds.

---

### Task 5: Docs, version cleanup, full verification, push, CI, final review

**Files:**
- Modify: `CLONE_SELF.md`, `CHANGELOG.md`, `docs/calibration/...` as needed
- Verify unchanged: `package.json`, root `SKILL.md` version `1.0.0`, `README.md` diff only blockquote

**Steps:**

- [ ] **Step 1: Update `CLONE_SELF.md`**
  - Version references `0.2.0` → `0.3.0` (repo map/VERSION line).
  - Judge env table: add `CLONE_SELF_JUDGE_EXTRA_HEADERS` row (optional JSON object of extra request headers; Auth forbidden; values never logged).
  - Skills/templates: mention optional `templates/self_report.md` saved as local source note; no MBTI inference.
  - Add calibration report link and brief summary.
- [ ] **Step 2: Complete `CHANGELOG.md` `[0.3.0] - 2026-12-27`**
  - Added: extra headers env, optional self-report template, calibration report, CLI malformed-schema/poisoned-env tests.
  - Fixed: judge errors no longer echo model-supplied quotes; CLI fallback pinned for malformed schema.
  - Changed: version 0.3.0; documented real-judge transport.
- [ ] **Step 3: Run full verification and record**
  - `cargo test --manifest-path crates/clone-self/Cargo.toml --locked` → all PASS.
  - `node bin/distilly.mjs --check-package` → valid.
  - `uv run --python 3.13 --with pytest --with requests python -m pytest tests/test_translation_sync.py tests/test_skill_entrypoint_docs.py tests/test_owner_profile.py tests/test_skill_writer.py -q` → all PASS.
  - `clone-self validate --profile clones/duc-self` → `OK`; optional export scan clean.
  - `git diff 0afc45c -- README.md` → only blockquote; `git diff 0afc45c -- package.json` empty; root `SKILL.md` version still `1.0.0`.
  - `git status --short --ignored` confirms `clones/duc-self` and `crates/clone-self/target` ignored, no stray temp/raw content staged; scan committed files for secret patterns and raw content markers.
- [ ] **Step 4: Commit, push, CI, independent final review**
  - Commit docs/changelog (and any cleanup) on `dot-skill`; push `origin dot-skill`; wait for Clone-Self CI on the new HEAD to pass (Rust + package check; upstream Python suite).
  - Dispatch one fresh independent reviewer for the v1.1 range `68a4120..HEAD` with the plan, Review Focus, and ledger rulings; fix Critical/Important with TDD, re-run suite, push again, wait CI.
  - Record rulings/deferred minors; delete this plan's `.superpowers/sdd/...` workspace; leave tree clean and synced.

---

## Self-Review

- Coverage: deferred minor 2 (CLI fallback/poisoned env) → Task 3; deferred minor 3 (judge_error quote echo) → Task 1; optional self-report/MBTI → Task 2; real judge smoke + calibration → Task 4; docs/version/CI/review → Task 5; extra headers transport needed for real smoke → Task 1.
- Interfaces consistent: `JudgeConfig.extra_headers`, `parse_extra_headers`; env var name `CLONE_SELF_JUDGE_EXTRA_HEADERS` used in Task 1 tests, Task 4 real smoke, Task 5 docs.
- No raw content/credentials in committed files; Task 4 report holds aggregate scores only.
