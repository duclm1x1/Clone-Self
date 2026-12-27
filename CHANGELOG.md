# Changelog

All notable changes to Clone-Self are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and Clone-Self follows [Semantic Versioning](https://semver.org/).

Clone-Self versions are independent from the upstream Distilly version pinned in
`package.json` and `SKILL.md`. Upstream version fields are left untouched.

## [0.4.1] - 2026-12-27

### Changed

- MCP tool definitions now declare `outputSchema` for both tools; `evaluate_content` with `format:"markdown"` returns two text items (Markdown report then JSON report) while `structuredContent` remains the JSON report matching `outputSchema`, and `format:"json"` returns one JSON text item.
- MCP protocol negotiation now reads `SUPPORTED_PROTOCOL_VERSIONS` instead of duplicating the list.
- MCP stdio integration tests use bounded waits with kill-on-timeout instead of blocking forever on a hung server.
- Setup manual documents `arguments` omission/null handling, `additionalProperties:false` tool errors, markdown/json text item shapes, UTF-8 PowerShell piping, `CLONE_SELF_JUDGE_EXTRA_HEADERS` env examples for Bash/PowerShell, `owner` export exclusion, real-agent OpenCode MCP smoke test, exact `is not a valid regex` error text, and `line` vs `quote` semantics for findings.
- Bumped Clone-Self to `0.4.1` (`VERSION`, `crates/clone-self/Cargo.toml`, `Cargo.lock`, `clone-self/SKILL.md`, `tests/skill_assets.rs`); upstream Distilly metadata stays `1.0.0`.

### Fixed

- MCP `tools/call` treats omitted or `null` `arguments` as `{}` for both tools and enforces `additionalProperties:false`: `get_evaluation_lens` rejects extra keys and `evaluate_content` rejects keys outside `content`, `judge`, `format` with a generic tool error that never echoes argument names or values.
- MCP invalid requests without a valid `method` or with a non-object shape now return JSON-RPC `-32600` with `id:null` even when `id` is absent; valid notifications still produce no response (and blank lines are still ignored).

## [0.4.0] - 2026-12-27

### Added

- Local stdio MCP server (`clone-self mcp --profile <dir>`): JSON-RPC 2.0 `initialize`, `ping`, `tools/list`, `tools/call`, notifications, and error codes; tools `get_evaluation_lens` (rubric + self/persona lens, no owner/source paths/regex) and `evaluate_content` (rules-only or LLM judge, Markdown/JSON report plus structured content).
- MCP unit tests for protocol negotiation, notifications, tool schemas, lens privacy, offline evaluation verdicts, JSON output, bad arguments, and JSON-RPC errors.
- MCP stdio integration tests: spawned `clone-self mcp --profile <fixture>` session covering initialize, notification (no response), tools/list, lens, evaluate_content in Markdown and JSON, unknown tool error, malformed JSON parse error, stdout protocol-only, EOF exit, and invalid-profile startup failure.
- Complete setup manual at `docs/MANUAL_SETUP_CLONE_SELF.md` (Vietnamese): build, create a Clone-Self profile from templates, optional self-report/MBTI, validate, evaluate offline/LLM judge, connect MCP agents (OpenCode/Claude/Codex), share export, corrections, troubleshooting, checklist.
- MCP LLM-judge integration tests in `crates/clone-self/tests/mcp_judge.rs`: mock success (canonical `Authorization`, custom extra header, Rust-recomputed PASS 90) and fallback for missing env/closed port (tool success, `rules_only`, `score=null`, `judge_error` set, secret not echoed).
- Manual/security docs: OpenCode `environment` judge wiring, Codex judge env table, explicit LLM-judge egress/privacy warning, MCP profile-reload note, and complete version-bump steps including `Cargo.lock` and the `skill_assets.rs` version pin.

### Changed

- Bumped Clone-Self to `0.4.0` (`VERSION`, `crates/clone-self/Cargo.toml`, `Cargo.lock`, `clone-self/SKILL.md`); upstream Distilly metadata stays `1.0.0`.
- Updated `CLONE_SELF.md` and `clone-self/SKILL.md` for the MCP server, manual link, and 0.4.0 version.

## [0.3.0] - 2026-12-27

### Added

- Optional `CLONE_SELF_JUDGE_EXTRA_HEADERS` JSON env for OpenAI-compatible gateways that require routing headers; it rejects `Authorization` overrides, invalid names, empty/non-string values, and control characters, and never echoes header values.
- Unit tests for extra-header parsing and CLI tests for custom headers plus canonical `Authorization`.
- Optional `templates/self_report.md` for owner self-disclosure (values, voice outside work, and self-reported MBTI only); saved as a local source note under `clones/<slug>/sources/`, never required for validation and never inferred.
- Real-judge calibration report at `docs/calibration/2026-12-27-duc-self-calibration.md`: `deepseek-v4.1-flash` via OpenCode Go on three ready-to-publish CaloTrack posts and one synthetic generic-negative post; thresholds 80/60 retained (PASS 83/87, REVISE 78, REJECT 22).

### Fixed

- Judge validation errors for ungrounded quotes now reference criterion/hard-fail ID and evidence index only; raw model-supplied quote text is no longer echoed in `judge_error`, stdout, or stderr.
- Added CLI-level regression coverage for rules-only fallback on malformed judge schema (out-of-range, unknown/duplicate/missing criteria, unknown hard-fail) and for `--judge off` ignoring poisoned judge environment variables.
- Extra header values and `CLONE_SELF_JUDGE_API_KEY` are now restricted to printable ASCII; judge schema type errors no longer echo model-supplied values, and transport errors are reduced to a safe error category/status without raw request details.
- Calibration report paraphrases judge observations without verbatim post fragments, title phrases, or the source schedule filename.

### Changed

- Bumped Clone-Self to `0.3.0` (`VERSION`, `crates/clone-self/Cargo.toml`, and `clone-self/SKILL.md`); upstream Distilly package metadata stays `1.0.0`.
- Updated `CLONE_SELF.md` with the extra-header env var, optional self-report source note, real-judge transport notes, and the calibration report link.

## [0.2.0] - 2026-12-27

### Added

- Implementation plan for Clone-Self v1 at `docs/superpowers/plans/2026-12-27-clone-self-v1.md`.
- Rust crate `clone-self` (`crates/clone-self`, version `0.2.0`) with independent version pin.
- Profile, evidence, and rubric validation: Markdown/YAML parsing, evidence references, regex compilation, secret-pattern screening, and collected validation errors.
- Deterministic rule engine, Markdown/JSON evaluation reports, and `clone-self validate` / `eval --judge off` CLI with golden fixture coverage.
- Hidden non-serialized `rubric_criteria` on reports so offline Markdown can show the max-points table without emitting scores.
- Optional OpenAI-compatible LLM judge (`eval --judge llm`) with strict response validation, quote grounding, Rust-side total recomputation, merged hard-fails, and rules-only fallback on any judge failure.
- Share-safe `export --share` bundle (`README.md`, `profile.yaml`, `rubric.md`) that excludes private profile files, owner identity, source paths, evidence, and regex patterns from the summary; refuses non-empty output and secret-like content.
- Clone-Self Agent Skill (`clone-self/SKILL.md`), five Vietnamese-first prompts (intake, analyzer, mental models, rubric builder, correction handler), and seven Markdown/YAML templates with validation tests.
- Local-only Duc-self v0 profile built from the four approved content/brand sources (4 sources, 14 evidence entries); validated and kept in gitignored `clones/duc-self`, not committed.
- Documentation in `CLONE_SELF.md`, a Clone-Self blockquote in `README.md`, a Clone-Self route in root `SKILL.md`, and `.github/workflows/clone-self.yml` running Rust tests, the Distilly package check, and the full upstream Python suite on Ubuntu.

### Fixed

- Share export now refuses any bundle where a generated file (including the copied rubric body) contains the owner name, a private source path, a private sentinel marker, or secret-like content; errors name only the file and category.
- Validation errors redact secret-like values and no longer include raw regex parser details, so invalid rubric patterns, slugs, or evidence fields cannot echo secrets into stderr or reports.
- Restored the original README image alt text so the root README change is only the Clone-Self blockquote.

## [0.1.0] - 2026-12-27

### Added

- Design spec for Clone-Self / Duc-self at `docs/superpowers/specs/2026-12-27-clone-self-design.md`.
- Independent Clone-Self version source at `VERSION`.
- Recorded the Windows baseline for the inherited Distilly test suite in the design spec.
- Recorded the source, license, and borrow boundary for the eight ecosystem repositories reviewed for Clone-Self.

## Upstream baseline

- Forked `titanwings/distilly` at commit `0afc45c` (branch `dot-skill`, upstream package version `1.0.0`).
