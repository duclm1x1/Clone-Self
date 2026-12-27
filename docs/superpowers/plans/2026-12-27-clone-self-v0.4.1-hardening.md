# Clone-Self v0.4.1 — MCP hardening + docs polish

**Goal:** Close all 10 deferred minors from the v1.2 review, release `0.4.1`, re-verify tests/CI/real-agent MCP, then hand over usage guidance.

**Tech Stack:** Rust crate `crates/clone-self` (serde_json/std only for MCP), Markdown manual/docs.

## Global Constraints

- Version `0.4.1` in `VERSION`, `crates/clone-self/Cargo.toml`, `Cargo.lock`, `clone-self/SKILL.md`; upstream `package.json`/root `SKILL.md` stay `1.0.0`.
- `CHANGELOG.md` gains `## [0.4.1] - 2026-12-27`; README diff stays only Clone-Self blockquote; `clones/` remains ignored/untouched.
- No new crate dependencies; MCP stdio-only; stdout protocol-only; tool success/error contracts preserved except fixes below.
- Manual/docs contain no secrets/raw owner content; no tokens in outputs.
- Complete when cargo tests pass, node package check valid, CI succeeds, and OpenCode MCP demo works against Duc-self.

## Task 1: MCP minor fixes (10 items)

1. Treat omitted/null `arguments` as `{}` for both tools.
2. Enforce `additionalProperties: false`: lens rejects any argument; evaluate_content rejects keys outside `content,judge,format` with a tool `isError:true` result (generic message, no key echo).
3. Invalid requests without `id`/valid method return JSON-RPC `-32600` with `id:null`; only valid notifications stay silent.
4. Use `SUPPORTED_PROTOCOL_VERSIONS` inside `negotiate_protocol_version`.
5. Add `outputSchema` for both tools; for `format:"markdown"`, return two text items (Markdown report + JSON report) while `structuredContent` stays the report; `json` format keeps one JSON text item.
6. Add bounded timeout waits to `tests/mcp_stdio.rs` (and `mcp_judge.rs` helper) with kill-on-timeout.

**Files:** `crates/clone-self/src/mcp.rs`, `tests/mcp_stdio.rs`, `tests/mcp_judge.rs`, version files, `tests/skill_assets.rs`, `CHANGELOG.md`.

**TDD:**
- Write/update unit tests first: Omitted/null args lens success; evaluate null → missing-content error; unknown lens/eval args → isError; invalid no-id requests → -32600; protocol const round-trip; outputSchema presence/type/required; markdown content has 2 items with second parsing equal to structuredContent; JSON format one item; tools schema `required` unchanged.
- Run targeted `cargo test -j 1 ... --lib mcp` to see RED where behavior missing.
- Implement `mcp.rs` fixes.
- Update integration tests to use `wait_with_output_timeout` and assert markdown second JSON text.
- Run `cargo test -j 1 --manifest-path crates/clone-self/Cargo.toml` and commit.

## Task 2: Manual fixes (items 7–10 + doc polish)

- `findings`: `line` only for rule findings; `quote` for both rule and judge.
- Troubleshooting symptom: `is not a valid regex`.
- PowerShell MCP piped test: `$OutputEncoding = [Text.UTF8Encoding]::new()` + `Get-Content -Encoding utf8`; mention pwsh 7 preference.
- Extra headers example: add bash export + PowerShell env assignment for `CLONE_SELF_JUDGE_EXTRA_HEADERS`.
- profile.yaml owner comment: `# không được xuất khi export`.
- MCP docs: mention `arguments` optional/null tolerated, markdown result has Markdown + JSON text items, starter guide for agents; update CLONE_SELF version refs to `0.4.1`.
- Update CHANGELOG `[0.4.1]` with Fixed/Changed entries.
- Commit docs; verify version refs/scans; push; wait CI; run OpenCode real-agent smoke again in temp; final review; record rulings/deferred (should be none); clean workspace.

## Verification

- `cargo test -j 1 --manifest-path crates/clone-self/Cargo.toml --locked` all pass (expect 115+ tests).
- `node bin/distilly.mjs --check-package` valid.
- Targeted upstream pytest 55+13.
- `clone-self validate --profile clones/duc-self` OK; temp MCP handshake + OpenCode `opencode mcp list`/`opencode run --standalone --auto` calling lens + evaluate_content.
- `git diff 0afc45c -- README.md package.json` only blockquote/empty; secret/raw scan clean; `git status` clean; CI green.
