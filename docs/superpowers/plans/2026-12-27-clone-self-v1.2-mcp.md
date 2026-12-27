# Clone-Self v1.2 (v0.4.0) — MCP server + complete setup manual

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Turn Clone-Self into a local MCP server any MCP-capable agent can connect to and use as the owner's evaluation lens, add a complete user manual for setting up any Clone-Self, keep Duc-self local/standalone, and release `0.4.0`.

**Architecture:** Add `mcp.rs` to the Rust crate and a `clone-self mcp --profile <dir>` CLI subcommand serving JSON-RPC 2.0 MCP over stdio (newline-delimited messages; stdout protocol-only). Tools: `get_evaluation_lens` (rubric + self/persona lens) and `evaluate_content` (rule-only or judge-backed, reuses v1 engine). No network listener, no new dependencies. Docs live in `docs/MANUAL_SETUP_CLONE_SELF.md` and `CLONE_SELF.md`. Private `clones/duc-self` stays gitignored and untouched.

**Tech Stack:** existing Rust crate (`serde_json`, `clap`), stdio MCP transport, Markdown docs, GitHub Actions.

**Spec context:** `docs/superpowers/specs/2026-12-27-clone-self-design.md`; v1.1 plan: `docs/superpowers/plans/2026-12-27-clone-self-v1.1.md`.

## Global Constraints

- Version becomes `0.4.0` in `VERSION`, `crates/clone-self/Cargo.toml`, `Cargo.lock`, and `clone-self/SKILL.md`; upstream `package.json` and root `SKILL.md` stay `1.0.0`.
- `CHANGELOG.md` gets `## [0.4.0] - 2026-12-27`; each task commit appends its bullet.
- No new crate dependencies; MCP server uses existing `serde_json` and stdlib only.
- `mcp` transport is stdio (newline-delimited JSON-RPC 2.0). `stdout` MUST contain only protocol messages; errors/logs go to stderr; process exits 0 on EOF, non-zero on invalid profile.
- MCP tools: exactly `get_evaluation_lens` and `evaluate_content`. Tool names, argument names, and result shape are pinned in Task 1.
- `get_evaluation_lens` returns public-to-the-local-agent lens data: profile metadata (no owner), criteria, thresholds, hard-fail id/label/severity (no regex patterns), checks, `self_md`, `persona_md`, `rubric_guide` (body), evidence/source counts. No evidence raw text, source paths, or secrets.
- `evaluate_content` requires non-empty string `content`; optional `judge` in `off` (default) | `llm`; optional `format` in `markdown` (default) | `json`. Invalid arguments return tool result `isError: true` (not JSON-RPC error). `--judge`/LLM behavior, fallback, scores, and verdicts reuse the v1 engine unchanged.
- Unknown tool → JSON-RPC error `-32602`; unknown method → `-32601`; invalid request → `-32600`; parse error → `-32700` with `id: null`.
- `clones/` remains gitignored; Duc-self local files are untouched by this feature. No raw Duc content, secrets, or tokens in committed files or tests.
- README root diff stays only the Clone-Self blockquote. No upstream Python tools changed.

## Review Focus

- MCP framing: blank lines ignored, malformed JSON returns parse error, notifications never produce a response, stdout stays one JSON object per line, multiple sequential requests work, stdin EOF exits cleanly. Pinned in Task 2.
- Protocol edge cases: `initialize` negotiates known versions (`2024-11-05`, `2025-03-26`, `2025-06-18`; unknown falls back to `2024-11-05`), `ping`, unknown method/tool, invalid params/arguments, missing/empty content, invalid `judge`/`format`. Pinned in Task 1/2.
- Tool result integrity: lens exposes no owner, source path, regex pattern, or secret; evaluate returns the same verdict/score semantics as CLI and structured report equals JSON text; judge `llm` fallback never echoes secrets via `judge_error`. Pinned in Task 1/2.
- Manual completeness: a new user can go from zero to a working profile, validated, evaluated offline and with judge, connected to an MCP agent, shared/exported, and updated with corrections; commands are copy-pasteable and paths are placeholders. Pinned in Task 3 review.
- GitHub standalone replacement: only perform if the credential can delete/recreate; otherwise stop and report the exact missing permission without bypassing or losing repo history.

---

### Task 1: MCP core + CLI subcommand + version 0.4.0

**Files:**
- Create: `crates/clone-self/src/mcp.rs`
- Modify: `crates/clone-self/src/lib.rs`, `crates/clone-self/src/main.rs`, `VERSION`, `crates/clone-self/Cargo.toml`, `clone-self/SKILL.md`, `crates/clone-self/tests/skill_assets.rs`, `CHANGELOG.md`, `docs/superpowers/plans/2026-12-27-clone-self-v1.2-mcp.md`

**Interfaces:**
- `mcp::negotiate_protocol_version(requested: Option<&str>) -> &'static str`
- `mcp::handle_request(profile: &Profile, request: &Value) -> Option<Value>`
- `mcp::handle_line(profile: &Profile, line: &str) -> Option<String>`
- `mcp::serve_stdio(profile: &Profile) -> Result<(), String>`
- Tools: `get_evaluation_lens`, `evaluate_content`.
- CLI: `clone-self mcp --profile <dir>`.

**Steps:**

- [ ] **Step 1: Write failing unit tests in `mcp.rs`** covering initialize (known + unknown protocol versions), notifications returning `None`, ping, tools/list names/schemas, lens content (criteria, no owner, no regex pattern `(?i)`, no source path, includes self/persona), evaluate offline for pass/revise/reject fixtures (structuredContent verdict/mode/score; markdown text), JSON format text, missing/empty content → `isError: true`, invalid judge/format → `isError: true`, unknown tool `-32602`, unknown method `-32601`, invalid request `-32600`, malformed line `-32700`.
- [ ] **Step 2: Run `cargo test -j 1 --manifest-path crates/clone-self/Cargo.toml --lib mcp` → RED** (module missing).
- [ ] **Step 3: Implement** version bump 0.4.0, `mcp.rs` per Global Constraints, `lib.rs` export, CLI subcommand `Mcp { profile }` that validates the profile and runs `serve_stdio`.
  - Tool schemas exact: `get_evaluation_lens` empty object with `additionalProperties: false`; `evaluate_content` object `{content: string required, judge: enum off|llm default off, format: enum markdown|json default markdown}`.
  - Tool success result: `{content:[{type:"text",text}], structuredContent:<lens-or-report-object>, isError:false}`. Tool argument errors: `{content:[{type:"text",text:<message>}], isError:true}`.
  - `initialize` result: negotiated `protocolVersion`, `capabilities:{tools:{listChanged:false}}`, `serverInfo:{name:"clone-self", version: env!("CARGO_PKG_VERSION")}`, `instructions`.
  - Lens object fields: `profile{name,slug,version,language,updated}`, `scope{evidence_entries,sources}`, `criteria[]`, `thresholds{pass,revise}`, `hard_fails[{id,label,severity}]`, `checks`, `rubric_guide`, `self_md`, `persona_md`.
- [ ] **Step 4: Run tests and commit** (`cargo test -j 1 ...`, all PASS) with changelog bullet.

---

### Task 2: MCP stdio integration tests

**Files:**
- Create: `crates/clone-self/tests/mcp_stdio.rs`
- Modify: `CHANGELOG.md`

**Interfaces:** unchanged.

**Steps:**

- [ ] **Step 1: Write `tests/mcp_stdio.rs`**
  - Spawn `env!("CARGO_BIN_EXE_clone-self")` with `mcp --profile <fixture profile>`, piped stdin/stdout/stderr.
  - Send newline-delimited lines: initialize id 1 (protocolVersion 2024-11-05), notifications/initialized, tools/list id 2, tools/call get_evaluation_lens id 3, tools/call evaluate_content pass.md offline markdown id 4, tools/call evaluate_content pass.md offline json id 5, tools/call unknown_tool id 6, invalid JSON line.
  - Close stdin, wait with timeout-safe `wait_with_output` (process exits at EOF), assert exit 0; parse each stdout line as JSON; expect exactly 7 responses in order (1,2,3,4,5,6,null); assert initialize serverInfo, tools list names, lens criteria label "Giọng & cách diễn đạt", markdown has "NEEDS_JUDGE", JSON text parses with verdict NEEDS_JUDGE, unknown tool error -32602, parse error -32700; stderr does not contain protocol JSON.
  - Add test: `mcp` with nonexistent profile exits non-zero and stderr mentions `profile.yaml`.
- [ ] **Step 2: Run `cargo test -j 1 --manifest-path crates/clone-self/Cargo.toml --test mcp_stdio` → confirm results; fix any production bug under systematic debugging.**
- [ ] **Step 3: Commit tests + changelog bullet.**

---

### Task 3: Complete setup manual + docs + final verification/push/CI/review

**Files:**
- Create: `docs/MANUAL_SETUP_CLONE_SELF.md`
- Modify: `CLONE_SELF.md`, `clone-self/SKILL.md` (MCP note only if needed), `CHANGELOG.md`

**Manual requirements (Vietnamese, copy-pasteable):**
1. Clone-Self là gì; ai nên dùng; Duc-self là local/standalone, không nằm trong repo.
2. Yêu cầu hệ thống: Rust stable, Git; Windows GNU toolchain cần MinGW (`gcc`, `dlltool`) trên PATH; Python 3.13 + `uv` chỉ cần cho test upstream.
3. Cài đặt & build: `git clone`, `cargo build --release`, vị trí binary theo OS, `clone-self --help`.
4. Tạo hồ sơ Clone-Self từ đầu: copy 7 template; điền từng file (`profile.yaml`, `evidence.md`, `self.md`, `persona.md`, `rubric.md`, `conflicts.md`, `corrections.md`); self-report tuỳ chọn (MBTI chỉ khi tự khai); quy tắc evidence/level/confidence; `validate`.
5. Chấm content: offline và với judge; bảng env judge + `CLONE_SELF_JUDGE_EXTRA_HEADERS`; giải thích verdict, score, hard-fail, fallback.
6. Kết nối MCP cho agent: build binary, tạo `opencode.json` (OpenCode `mcp` local type/command array) và cấu hình generic `mcpServers` (Claude Desktop/many hosts) và Codex `[mcp_servers.clone-self]` TOML; lệnh kiểm tra thủ công bằng stdin; prompt mẫu cho agent (“gọi get_evaluation_lens rồi evaluate_content…”); cảnh báo bảo mật: server local, không mở cổng mạng, chỉ agent tin cậy, không chia sẻ profile local.
7. Share/export: lệnh, output gồm gì/không gồm gì, kiểm tra trước khi gửi.
8. Cập nhật hồ sơ: corrections, version hồ sơ, conflict, re-validate; version repo (VERSION/Cargo/CHANGELOG, upstream giữ 1.0.0).
9. Troubleshooting: lỗi thường gặp (missing file, invalid regex, weights ≠ 100, `dlltool`/`gcc` on Windows, MCP stdout bị bẩn, judge fallback, profile bị ignore).
10. Checklist cuối cùng và đường dẫn tới calibration report, spec, plan.

**Steps:**

- [ ] Write manual and update `CLONE_SELF.md`: MCP section (`clone-self mcp --profile <dir>`, tools, stdio-only, agent config snippet, manual link), version refs 0.3.0 → 0.4.0, repo map includes `mcp.rs`/manual.
- [ ] Update `CHANGELOG.md` `[0.4.0]`: MCP server, tools, stdio tests, manual, version bump; explain `With help` if needed.
- [ ] Verify: `cargo test -j 1 --manifest-path crates/clone-self/Cargo.toml --locked`; `node bin/distilly.mjs --check-package`; targeted upstream pytest; `clone-self validate --profile clones/duc-self`; MCP handshake against local Duc-self via redirected stdin; `git diff 0afc45c -- README.md package.json` only blockquote / empty; version refs 0.4.0; secret/raw scan clean; `clones/duc-self` untouched and ignored.
- [ ] Commit, push `origin dot-skill`, wait Clone-Self CI green on final HEAD.
- [ ] Independent final reviewer on range `73a8c56..HEAD`; fix Critical/Important via TDD and re-push/CI once.
- [ ] GitHub standalone check: attempt only the explicitly requested repo replacement if credential permits; current credential scopes observed: `gist, repo, workflow` (no `delete_repo`). If deletion is refused, do NOT bypass or rename/archive without approval — report the blocker with exact required action. If it succeeds, create public standalone repo `Clone-Self`, push branch, wait CI.
- [ ] Record rulings/deferred minors, delete `.superpowers/sdd/...` workspace, leave tree clean.

---

## Self-Review

- Coverage: “create MCP so any agent can connect” → Tasks 1–2 + Task 3 MCP docs; “complete manual way to setup a clone self” → Task 3 manual; “let setup Duc self stand alone” → Duc-self untouched/gitignored, manual is generic and profile path is a parameter; “remove GitHub repo / public standalone” → Task 3 explicit external check with permission stop.
- Interfaces consistent: `handle_request`/`handle_line`/`serve_stdio`; tool names/args match manual and tests; version 0.4.0 pinned in meta/skill tests.
- No new dependency; no raw private content in committed tests/docs; MCP tests use synthetic fixture only.
