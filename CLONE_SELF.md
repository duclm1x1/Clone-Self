# Clone-Self

Clone-Self là một fork của [Distilly](README.md): giữ nguyên phần distill con người thành Person Profile của upstream, và bổ sung một lớp sản phẩm riêng để **tự distill có bằng chứng** rồi **đánh giá content bằng Rust + Markdown**.

Clone đầu tiên và là ca sử dụng chính: **Duc-self** — hồ sơ local nằm ở `clones/duc-self/` (không commit lên repo public).

> **Mới bắt đầu?** Đọc [Hướng dẫn cài đặt Clone-Self từ A đến Z](docs/MANUAL_SETUP_CLONE_SELF.md).

## Clone-Self làm gì

- **Self-distill có bằng chứng:** tạo hồ sơ về chính chủ sở hữu từ nguồn họ đồng ý cung cấp, mỗi nhận định trỏ tới `[E#]`, có mức bằng chứng và độ tin cậy.
- **Rubric chấm content:** tiêu chí có trọng số, hard-fail, checks cấu trúc; offline chỉ dùng rule, không bịa điểm ngữ nghĩa.
- **CLI Rust `clone-self`:** `validate`, `eval --judge off`, `eval --judge llm`, `export --share`, `mcp --profile <dir>`.
- **MCP server stdio:** agent hỗ trợ MCP kết nối local, gọi `get_evaluation_lens` và `evaluate_content` để đánh giá content bằng lăng kính của bạn.
- **Semantic judge tuỳ chọn:** gọi endpoint OpenAI-compatible; Rust kiểm tra schema, kiểm tra quote có trong bài, tự tính lại tổng điểm và áp verdict.
- **Share-safe export:** chỉ xuất metadata công khai + rubric; không xuất `self`, `persona`, `evidence`, `conflicts`, `corrections`, owner hay đường dẫn nguồn.

Clone-Self **không** nhập vai chủ sở hữu, không tự đăng bài, không thay chủ sở hữu quyết định, không xây web UI, không có tính năng đầu độc dữ liệu (decoy/pollution/poison).

## Bản đồ repo

```text
Clone-Self/
├── SKILL.md                        # Distilly upstream; có thêm một dòng route sang Clone-Self
├── README.md                       # README gốc của Distilly; thêm một blockquote Clone-Self
├── CHANGELOG.md                    # lịch sử thay đổi của Clone-Self
├── VERSION                         # version của Clone-Self (hiện 0.4.1)
├── CLONE_SELF.md                   # tài liệu này
├── clone-self/                     # Agent Skill thuần Markdown
│   ├── SKILL.md                    # name: clone-self
│   ├── prompts/                    # intake, analyzer, mental models, rubric, correction
│   └── templates/                  # 7 template hồ sơ + self_report.md tuỳ chọn
├── crates/clone-self/              # Rust crate + binary `clone-self`
│   ├── prompts/judge_system.md     # system prompt cho semantic judge
│   ├── src/                        # gồm mcp.rs (MCP stdio server)
│   └── tests/
├── clones/                         # hồ sơ cá nhân, đã gitignore (chỉ giữ .gitkeep)
├── docs/MANUAL_SETUP_CLONE_SELF.md # hướng dẫn cài đặt Clone-Self từ A→Z
├── docs/calibration/               # báo cáo calibration
└── docs/superpowers/               # spec + plan của Clone-Self
```

`clone-self/` là payload Agent Skill sạch, không chứa `Cargo.toml`, `src/`, `target/` hay fixture. Crate Rust nằm riêng ở `crates/clone-self/`.

## Build

Yêu cầu: Rust stable (edition 2021). Trên Windows với toolchain GNU, cần `gcc` và `dlltool` của MinGW-w64 trên `PATH` để build các dependency có thành phần native.

```bash
cargo build --release --manifest-path crates/clone-self/Cargo.toml
# binary: crates/clone-self/target/release/clone-self (hoặc clone-self.exe trên Windows)
# hoặc chạy trực tiếp:
cargo run --manifest-path crates/clone-self/Cargo.toml -- --help
```

### Hồ sơ đầu tiên

Cách nhanh nhất để tạo/cập nhật hồ sơ là nhờ agent đọc `clone-self/SKILL.md`. Nếu làm thủ công:

1. Chép 7 template hồ sơ (`profile.yaml`, `self.md`, `persona.md`, `rubric.md`, `evidence.md`, `conflicts.md`, `corrections.md`) vào `clones/<slug>/`.
2. Nếu muốn tự khai thêm, chép `clone-self/templates/self_report.md` vào `clones/<slug>/sources/self_report.md` và điền; đây là nguồn tuỳ chọn, không nằm trong 7 file hồ sơ.
3. Điền `profile.yaml`, `self.md`, `persona.md`, `evidence.md`, `rubric.md`, `conflicts.md`, `corrections.md`.
4. Chạy `clone-self validate --profile clones/<slug>`.

## Quick start

```bash
# 1. Kiểm tra hồ sơ
clone-self validate --profile clones/duc-self

# 2. Chấm rule-only (không cần mạng, không bịa điểm)
clone-self eval bai-viet.md --profile clones/duc-self --judge off

# 3. Chấm với semantic judge (cần biến môi trường, xem bên dưới)
clone-self eval bai-viet.md --profile clones/duc-self --judge llm

# 4. Xuất bản chia sẻ (thư mục output phải mới hoặc đang rỗng)
clone-self export --profile clones/duc-self --share --output dist/duc-self-share
```

Không có binary sẵn? Thay `clone-self` bằng `cargo run --manifest-path crates/clone-self/Cargo.toml --`.

## MCP server (cho mọi agent hỗ trợ MCP)

```bash
clone-self mcp --profile clones/<slug>
```

- Transport: **stdio**, JSON-RPC 2.0 xuống dòng; stdout chỉ chứa protocol, EOF thoát 0, profile lỗi thoát khác 0. Không mở cổng mạng.
- Tool `get_evaluation_lens`: metadata hồ sơ (không owner), tiêu chí, ngưỡng, hard-fail (không regex), checks, `self.md`, `persona.md`, `rubric_guide`, số nguồn/bằng chứng. Không nhận tham số (`arguments` bỏ trống hoặc `null` được coi là `{}`).
- Tool `evaluate_content`: `{content, judge?: "off"|"llm", format?: "markdown"|"json"}` → tool error nếu key lạ/sai kiểu; thành công luôn có `structuredContent` là JSON report theo `outputSchema`. `markdown` trả 2 text item (Markdown + JSON report), `json` trả 1 text item JSON.
- Request JSON-RPC sai (thiếu/sai `method`, sai `jsonrpc`, không phải object) trả `-32600` với `id:null`; notification hợp lệ không nhận phản hồi.
- Cấu hình OpenCode (`mcp.servers`, `protocol: "legacy"`, `codemode: false`), Claude Desktop/generic `mcpServers`, Codex `[mcp_servers.clone-self]`, prompt mẫu, kiểm thử bằng agent thật và lưu ý bảo mật: xem [Manual mục 6](docs/MANUAL_SETUP_CLONE_SELF.md#6-kết-nối-mcp-cho-agent).

## Verdict và cách chấm

### Offline — `--judge off`

| Tình huống | Verdict | `score` |
|---|---|---|
| Có finding `critical` | `REJECT` | `null` |
| Chỉ có finding `warning` / checks cảnh báo | `REVISE` | `null` |
| Không có finding nào | `NEEDS_JUDGE` | `null` |

Offline tuyệt đối không cho điểm ngữ nghĩa. `NEEDS_JUDGE` nghĩa là “rule sạch, chưa kết luận PASS”.

### Có semantic judge — `--judge llm`

| Tình huống | Verdict |
|---|---|
| Có finding `critical`, hoặc tổng < `revise` | `REJECT` |
| Tổng < `pass`, hoặc có finding `warning` | `REVISE` |
| Tổng ≥ `pass` và không có finding chặn | `PASS` |

Judge chỉ đề xuất điểm từng tiêu chí và bằng chứng:

- Thiếu/ thừa/ trùng tiêu chí, điểm ngoài `0..=max`, lý do rỗng, evidence rỗng hoặc quote không có trong bài → judge bị coi là không hợp lệ.
- Hard-fail do judge đề xuất phải dùng ID có trong rubric và phải có quote hợp lệ.
- Tổng điểm luôn do Rust tính lại từ trọng số rubric.
- Mọi lỗi judge (thiếu env, mạng, HTTP, JSON, quote bịa) → in cảnh báo ra stderr, quay về báo cáo rule-only với `judge_error`; lệnh vẫn kết thúc 0 sau khi đã đánh giá xong. `judge_error` chỉ nêu id tiêu chí/hard-fail và thứ tự evidence, không chép lại quote do model sinh.

### Biến môi trường cho judge

| Biến | Bắt buộc | Mặc định | Ý nghĩa |
|---|---|---|---|
| `CLONE_SELF_JUDGE_BASE_URL` | có | — | Base URL OpenAI-compatible, ví dụ `https://api.example.com/v1`; CLI gọi thêm `/chat/completions` (hoặc dùng nguyên URL nếu đã kết thúc bằng `/chat/completions`) |
| `CLONE_SELF_JUDGE_MODEL` | có | — | Tên model |
| `CLONE_SELF_JUDGE_API_KEY` | không | — | Nếu có sẽ gửi `Authorization: Bearer …`; phải là chuỗi ASCII in được (0x21–0x7E); không bao giờ ghi vào report/log/lỗi. |
| `CLONE_SELF_JUDGE_TIMEOUT_SECS` | không | `60` | Timeout mỗi request (giây, số nguyên dương) |
| `CLONE_SELF_JUDGE_EXTRA_HEADERS` | không | — | JSON object ánh xạ tên header → giá trị chuỗi, gửi kèm request cho gateway cần routing header (ví dụ OpenCode Go). Không được đặt `Authorization`; tên header phải hợp lệ, giá trị phải là ASCII in được (0x20–0x7E) và không rỗng; lỗi transport chỉ nêu nhóm lỗi/HTTP status, không chép header hay URL; giá trị không bao giờ bị ghi vào lỗi/log/report. |

## Định dạng hồ sơ

Thư mục hồ sơ có đúng 7 file:

| File | Vai trò |
|---|---|
| `profile.yaml` | Metadata: `schema_version`, `name`, `slug`, `owner`, `language`, `version`, `updated`, `visibility` |
| `self.md` | Con người và giới hạn: identity/scope, hard rules, values, decision style, blind spots, self memory, open questions |
| `persona.md` | Lăng kính content: voice, mental models, heuristics, anti-patterns, honesty boundaries, evaluation lens |
| `rubric.md` | YAML frontmatter + giải thích: tiêu chí, trọng số, ngưỡng, hard-fail, checks |
| `evidence.md` | `## Sources` (`### S1 — …`) và `## Evidence` (`### E1 — …` với `Source`, `Level`, `Confidence`) |
| `conflicts.md` | Mâu thuẫn giữa các nguồn và hướng xử lý |
| `corrections.md` | Lịch sử sửa hồ sơ/rubric |

Ngoài 7 file gốc, hồ sơ có thể có nguồn tự khai tuỳ chọn `sources/self_report.md` (từ `templates/self_report.md`). File này không bắt buộc, không được tính vào 7 file hồ sơ, và MBTI chỉ được ghi khi chính chủ tự khai — không suy diễn từ chữ viết.

Quy tắc chính:

- `slug`: `^[a-z0-9][a-z0-9-]*$`; source ID `S\d+`; evidence ID `E\d+`.
- `self.md` và `persona.md` phải có ít nhất một `[E#]`; mọi `[E#]` phải tồn tại trong `evidence.md`; mọi `Source:` phải trỏ tới `S#` có thật.
- `Level`: `verbatim | artifact | impression | inferred`; `Confidence`: `high | medium | low`.
- `rubric.md`: `schema_version: 1`; ID tiêu chí `^[a-z][a-z0-9_]*$`; tổng `max` của các tiêu chí = 100; `1 <= revise < pass <= 100`; `hard_fails[].severity` là `critical` hoặc `warning`; mọi pattern là regex hợp lệ (danh sách rỗng được phép cho lỗi chỉ judge thấy).
- `checks` tuỳ chọn: `min_words`, `max_avg_sentence_words`, `max_emoji`, `require_action_markers`.
- `validate` quét secret pattern (`sk-…`, `ghp_…`, `AKIA…`, `xox…`, private key) và **không in lại** giá trị bí mật trong thông báo lỗi — kể cả khi secret nằm trong regex, slug, level, source ID hoặc trường evidence khác.

## Privacy và share

- Fork này là repo public. `clones/` đã được gitignore (trừ `.gitkeep`); hồ sơ cá nhân, evidence, nguồn, corrections không được commit.
- Chỉ commit code, prompt, template, fixture tổng hợp.
- `export --share --output <dir>`:
  - Output phải chưa tồn tại hoặc là thư mục rỗng.
  - Chỉ gồm đúng `README.md`, `profile.yaml`, `rubric.md`.
  - Không gồm `self`, `persona`, `evidence`, `conflicts`, `corrections`, owner, source path hay secret.
  - `README.md` chỉ có metadata công khai, bảng tiêu chí, ngưỡng và bảng hard-fail (ID/mô tả/mức) — không có regex pattern. `rubric.md` là bản rubric đầy đủ đi kèm.
  - Trước khi ghi, cả ba file được quét secret pattern, owner name, source path và sentinel; nếu phát hiện, lệnh từ chối xuất và chỉ báo tên file + loại vi phạm, không in lại giá trị.
- Clone-Self không có tính năng anti-distill đầu độc dữ liệu. Nguyên tắc bảo vệ duy nhất được áp dụng là tách bản riêng tư khỏi bản chia sẻ.

## Duc-self v0

- Nằm local tại `clones/duc-self/` (không commit), version `0.1.0`.
- Dựng từ bốn tài liệu content/brand đã được duyệt: CaloTrack voice personality, CaloTrack UGC identity rule, Social Agent `Agent.md`, Social Agent `Persona-Engine.md`.
- Có 4 nguồn, 14 bằng chứng, 4 tiêu chí rubric (25/25/30/20), ngưỡng 80/60.
- Phạm vi: content/brand. Không có dữ liệu về đời sống cá nhân hay MBTI; các miền đó nằm trong `Open questions` và `conflicts.md`, không bị suy diễn.

## Hiệu chỉnh rubric

- Báo cáo đầy đủ: [`docs/calibration/2026-12-27-duc-self-calibration.md`](docs/calibration/2026-12-27-duc-self-calibration.md).
- Ngày 2026-12-27, smoke test thật với `deepseek-v4.1-flash` qua OpenCode Go trên 3 bài CaloTrack đã duyệt và 1 bài generic negative: kết quả `PASS 83`, `PASS 87`, `REVISE 78`, `REJECT 22`; giữ nguyên ngưỡng `pass 80` / `revise 60`.
- Báo cáo chỉ chứa số liệu tổng hợp; raw content và token không được đưa vào repo.

## Tương thích upstream và version

- `package.json` và `SKILL.md` gốc của Distilly giữ `version: "1.0.0"` — không bump khi phát triển Clone-Self.
- Clone-Self có version riêng: `VERSION` và `crates/clone-self/Cargo.toml` (hiện `0.4.1`), ghi trong `CHANGELOG.md`.
- Remote: `origin` là fork `duclm1x1/Clone-Self`, `upstream` là `titanwings/distilly` (nhánh mặc định `dot-skill`).
- Không sửa `tools/` Python của upstream; chỉ thêm một dòng route trong `SKILL.md` và blockquote trong `README.md`.

## Kiểm thử

```bash
# Rust crate (version pin, parser/validator, rule engine, mock judge, export, skill assets)
cargo test --manifest-path crates/clone-self/Cargo.toml --locked

# Gói Distilly vẫn hợp lệ
node bin/distilly.mjs --check-package

# Các test upstream nhạy cảm với thay đổi README/SKILL/owner
uv run --python 3.13 --with pytest --with requests python -m pytest \
  tests/test_translation_sync.py tests/test_skill_entrypoint_docs.py \
  tests/test_owner_profile.py tests/test_skill_writer.py -q
```

- Trên Windows, full bộ test Python upstream có 12 fail do giả định POSIX (`chmod 0600`, `PATH=/usr/bin:/bin`, cách installer xử lý `HOME`). Không dùng full pytest trên Windows làm cổng regression; full suite chạy trên Linux qua workflow `.github/workflows/clone-self.yml`.
- WSL không có trên máy phát triển hiện tại; CI là môi trường Linux của dự án.

## Tài liệu

- **Hướng dẫn cài đặt từ A đến Z:** [`docs/MANUAL_SETUP_CLONE_SELF.md`](docs/MANUAL_SETUP_CLONE_SELF.md)
- Calibration: [`docs/calibration/2026-12-27-duc-self-calibration.md`](docs/calibration/2026-12-27-duc-self-calibration.md)
- Thiết kế: [`docs/superpowers/specs/2026-12-27-clone-self-design.md`](docs/superpowers/specs/2026-12-27-clone-self-design.md)
- Kế hoạch triển khai: [`docs/superpowers/plans/2026-12-27-clone-self-v1.md`](docs/superpowers/plans/2026-12-27-clone-self-v1.md), [`docs/superpowers/plans/2026-12-27-clone-self-v1.2-mcp.md`](docs/superpowers/plans/2026-12-27-clone-self-v1.2-mcp.md)
- Skill hướng dẫn agent: [`clone-self/SKILL.md`](clone-self/SKILL.md)
