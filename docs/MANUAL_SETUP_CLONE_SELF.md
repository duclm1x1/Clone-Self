# Hướng dẫn cài đặt Clone-Self từ A đến Z

Tài liệu này dành cho người mới bắt đầu: từ máy chưa có gì đến một **Clone-Self hồ sơ cá nhân** chạy được, được validate, chấm content offline/LLM, kết nối với agent qua **MCP**, và xuất bản share an toàn.

> **Duc-self là bản local, độc lập.** Hồ sơ Duc-self nằm ở `clones/duc-self/` trên máy và **không** được commit lên repo. Manual này dùng `<slug>` / `<PROFILE_DIR>` chung để bạn tạo Clone-Self của riêng bạn. Repo chỉ chứa code, prompt, template, test và tài liệu.

---

## 1. Clone-Self là gì?

Clone-Self biến **cách bạn nghĩ, cách bạn viết, giá trị và gu của bạn** thành một hồ sơ Markdown có bằng chứng, rồi dùng hồ sơ đó để đánh giá content:

- **Hồ sơ self** gồm 7 file: `profile.yaml`, `self.md`, `persona.md`, `rubric.md`, `evidence.md`, `conflicts.md`, `corrections.md`.
- **Rule engine** offline: bắt hard-fail bằng regex, kiểm tra cấu trúc; không bao giờ bịa điểm.
- **LLM judge tuỳ chọn**: chấm ngữ nghĩa qua endpoint OpenAI-compatible; Rust kiểm tra quote có trong bài, tính lại tổng điểm và áp verdict.
- **MCP server stdio**: agent nào hỗ trợ MCP cũng gọi được `get_evaluation_lens` và `evaluate_content` để “đánh giá như bạn”.
- **Share-safe export**: chỉ xuất metadata công khai + rubric; không xuất self/persona/evidence/owner/source path/secret.

Clone-Self không nhập vai bạn, không tự đăng bài, không thay bạn quyết định, không mở cổng mạng khi chạy MCP (stdio only).

---

## 2. Yêu cầu hệ thống

| Thành phần | Bắt buộc? | Ghi chú |
|---|---|---|
| Git | có | clone repo, cập nhật |
| Rust stable (edition 2021) | có | `cargo`, `rustc`; CI dùng bản stable mới |
| MinGW-w64 (`gcc`, `dlltool`) trên Windows GNU toolchain | chỉ Windows GNU | Cần để build dependency native (`ring`, `windows-sys`). Cài WinLibs/MSYS2 và thêm thư mục `bin` vào `PATH` |
| Python 3.13 + `uv` | không | Chỉ cần để chạy test Python upstream; CLI/MCP không cần Python |
| Một agent hỗ trợ MCP | không | Chỉ cần khi muốn agent khác dùng Clone-Self qua MCP |

Kiểm tra nhanh:

```bash
git --version
cargo --version
rustc --version
```

Windows GNU kiểm tra thêm:

```powershell
gcc --version
dlltool --version
```

---

## 3. Cài đặt và build

```bash
git clone https://github.com/duclm1x1/Clone-Self.git <REPO>
cd <REPO>
cargo build --release --manifest-path crates/clone-self/Cargo.toml
```

Binary sau khi build:

- Linux/macOS: `<REPO>/crates/clone-self/target/release/clone-self`
- Windows: `<REPO>\crates\clone-self\target\release\clone-self.exe`

Kiểm tra:

```bash
<REPO>/crates/clone-self/target/release/clone-self --help
```

Nếu chưa muốn build release, dùng `cargo run --manifest-path crates/clone-self/Cargo.toml -- <lệnh>`.
Trong manual này, `<BINARY>` là đường dẫn tới binary trên.

---

## 4. Tạo Clone-Self của bạn từ đầu

### 4.1 Tạo thư mục và chép template

Chọn slug viết thường, không dấu, dùng dấu gạch ngang (ví dụ `my-self`). Hồ sơ nằm ở `clones/<slug>/` (thư mục `clones/` đã được gitignore).

**macOS/Linux/Git Bash:**

```bash
mkdir -p clones/<slug>/sources
cp clone-self/templates/profile.yaml clone-self/templates/self.md \
   clone-self/templates/persona.md clone-self/templates/rubric.md \
   clone-self/templates/evidence.md clone-self/templates/conflicts.md \
   clone-self/templates/corrections.md clones/<slug>/
# Tuỳ chọn: nguồn tự khai
cp clone-self/templates/self_report.md clones/<slug>/sources/self_report.md
```

**Windows PowerShell:**

```powershell
New-Item -ItemType Directory -Force "clones\<slug>\sources" | Out-Null
'profile.yaml','self.md','persona.md','rubric.md','evidence.md','conflicts.md','corrections.md' |
  ForEach-Object { Copy-Item "clone-self\templates\$_" "clones\<slug>\$_" }
# Tuỳ chọn: nguồn tự khai
Copy-Item "clone-self\templates\self_report.md" "clones\<slug>\sources\self_report.md"
```

> `self_report.md` **không phải** file hồ sơ bắt buộc và không nằm trong 7 file gốc. Nó là nguồn tham khảo tuỳ chọn.

### 4.2 Điền `profile.yaml`

```yaml
schema_version: 1
name: "Tên hiển thị của clone"
slug: "my-self"                 # khớp tên thư mục, ^[a-z0-9][a-z0-9-]*$
owner: "Tên bạn"                # không được xuất khi export (Owner không có trong share bundle)
language: "vi"
version: "0.1.0"
updated: "2026-12-27"           # YYYY-MM-DD
visibility: "local"             # local | shared | public
```

### 4.3 Điền `evidence.md` — sổ bằng chứng

Mọi nhận định trong `self.md`/`persona.md` phải trỏ tới `[E#]` trong file này. Không copy raw chat/tài liệu dài; chỉ ghi kết luận ngắn + nguồn + vị trí.

```markdown
# Evidence

## Sources

### S1 — Nguồn đầu tiên
- Path: <đường dẫn hoặc mô tả nguồn>
- Type: <artifact | interview | user file | …>

## Evidence

### E1 — Nhận định ngắn
- Source: S1
- Level: artifact
- Confidence: medium
- Locator: <mục/đoạn/ngày>
- Note: <diễn giải ngắn>
```

Quy tắc:

- `Level`: `verbatim` (lời trực tiếp) > `artifact` (tài liệu do bạn tạo) > `impression` (người khác kể) > `inferred` (suy luận, phải ghi rõ).
- `Confidence`: `high` (nhiều nguồn/tự xác nhận), `medium` (một nguồn rõ), `low` (mơ hồ/suy luận).
- ID nguồn `S1`, `S2`…; ID bằng chứng `E1`, `E2`…; không trùng.
- Không ghi secret, mật khẩu, token, dữ liệu nhạy cảm không cần thiết.
- Chưa có bằng chứng thì **không tạo claim**.

### 4.4 Điền `self.md` — con người và giới hạn

Các mục tối thiểu:

1. `Identity and scope` — vai trò, bối cảnh, phạm vi hồ sơ đại diện được.
2. `Hard rules` — luôn làm / không bao giờ làm / bottom line.
3. `Values` — giá trị ưu tiên, kèm `[E#]`.
4. `Decision style` — cách cân nhắc, bằng chứng, tốc độ.
5. `Blind spots and contradictions` — điểm mù, mâu thuẫn.
6. `Self memory` — dự án/trải nghiệm/bài học có nguồn.
7. `Source map` — nguồn → bằng chứng → dùng ở đâu.
8. `Open questions` — điều chưa biết, không suy diễn.

Không viết như đang nhập vai. Không khẳng định MBTI/tính cách nếu không có nguồn hoặc tự khai.

### 4.5 Điền `persona.md` — lăng kính đánh giá content

Các mục:

1. `Voice and expression DNA` — xưng hô, nhịp câu, từ hay dùng/từ cấm, emoji, thói quen mở/kết.
2. `Mental models` — chỉ mô hình đã kiểm tra (lặp lại ở ≥2 ngữ cảnh, có tính sinh, không phải kiến thức phổ thông); không đủ thì ghi “chưa đủ bằng chứng”.
3. `Decision heuristics` — “Khi X thì Y”, có ví dụ thật.
4. `Anti-patterns` — điều cần tránh.
5. `Honesty boundaries` — không khẳng định gì thay bạn; khi nào nói “chưa đủ dữ kiện”.
6. `Evaluation lens` — câu hỏi đầu tiên khi nhìn một bài.

### 4.6 Tuỳ chọn: `sources/self_report.md`

Nếu bạn muốn tự khai, điền `clones/<slug>/sources/self_report.md` từ `clone-self/templates/self_report.md`. Có thể bỏ qua mọi câu hỏi.

- MBTI **chỉ ghi khi chính bạn nêu rõ**; không bắt buộc; không suy diễn từ chữ viết.
- Khi dùng, thêm một nguồn `S#` trong `evidence.md` trỏ tới file này (`Level: verbatim`, `Confidence: medium`) và trích dẫn `[E#]` như mọi nguồn khác.

### 4.7 Điền `rubric.md` — tiêu chí chấm

`rubric.md` gồm YAML frontmatter và phần giải thích. Mẫu mặc định: 4 tiêu chí `voice 25`, `values 25`, `thinking 30`, `impact 20`; ngưỡng `pass 80`, `revise 60`.

- ID tiêu chí/hard-fail: `^[a-z][a-z0-9_]*$`, không trùng.
- Tổng `max` của các tiêu chí **phải bằng 100**.
- `thresholds`: `1 <= revise < pass <= 100`.
- `hard_fails`: `severity` là `critical` hoặc `warning`; `patterns` là danh sách regex hợp lệ, có thể rỗng nếu muốn judge tự bắt lỗi ngữ nghĩa.
- `checks` tuỳ chọn: `min_words`, `max_avg_sentence_words`, `max_emoji`, `require_action_markers`.

Ý nghĩa verdict:

- Offline (`--judge off`): `critical` → `REJECT`; chỉ `warning` → `REVISE`; không finding → `NEEDS_JUDGE`; `score = null`.
- Có judge: `critical` hoặc tổng < `revise` → `REJECT`; tổng < `pass` hoặc có `warning` → `REVISE`; còn lại `PASS`.
- Rule regex chỉ là tín hiệu; judge xử lý ngữ nghĩa.

### 4.8 Điền `conflicts.md` và `corrections.md`

- `conflicts.md`: ghi mâu thuẫn thật giữa các nguồn (nguồn A nói gì, nguồn B nói gì, hướng xử lý tạm thời). Chưa có thì ghi rõ “Chưa phát hiện mâu thuẫn…”.
- `corrections.md`: lịch sử sửa hồ sơ/rubric. Chưa có thì ghi “Chưa có correction nào”.

### 4.9 Validate

```bash
<BINARY> validate --profile clones/<slug>
```

Kỳ vọng: `OK: <name> (<slug>) v<version> - ... criteria, ... sources, ... evidence`.

Nếu lỗi, đọc từng dòng: file nào, lỗi gì. Lỗi validate không in lại secret; sửa file rồi chạy lại.

---

## 5. Chấm content

### 5.1 Offline (không cần mạng, không bịa điểm)

```bash
<BINARY> eval bai-viet.md --profile clones/<slug> --judge off
<BINARY> eval bai-viet.md --profile clones/<slug> --judge off --format json
<BINARY> eval bai-viet.md --profile clones/<slug> --judge off --format json --output report.json
```

- `--format` mặc định `md`; `md` in báo cáo Markdown, `json` in JSON.
- `--output` ghi báo cáo ra file; stdout rỗng.
- File content rỗng/toàn khoảng trắng bị từ chối (exit khác 0).

### 5.2 Với LLM judge (tuỳ chọn)

Cần endpoint OpenAI-compatible. Đặt biến môi trường trong shell hoặc cấu hình của agent; **không ghi key vào repo**.

> **Cảnh báo quyền riêng tư:** `--judge llm` (CLI) / `judge:"llm"` (MCP) gửi `self.md`, `persona.md`, nhãn tiêu chí, nhãn hard-fail và **toàn bộ nội dung cần chấm** tới endpoint `CLONE_SELF_JUDGE_BASE_URL`. Chỉ dùng endpoint/provider bạn tin cậy. `--judge off` / `judge:"off"` giữ toàn bộ xử lý local và không gọi mạng.

| Biến | Bắt buộc | Mặc định | Ý nghĩa |
|---|---|---|---|
| `CLONE_SELF_JUDGE_BASE_URL` | có | — | Base URL, ví dụ `https://api.example.com/v1`; CLI gọi thêm `/chat/completions` (hoặc dùng nguyên URL nếu đã kết thúc bằng `/chat/completions`) |
| `CLONE_SELF_JUDGE_MODEL` | có | — | Tên model |
| `CLONE_SELF_JUDGE_API_KEY` | không | — | Bearer token; phải là ASCII in được (0x21–0x7E); không bao giờ bị in/ghi log |
| `CLONE_SELF_JUDGE_TIMEOUT_SECS` | không | `60` | Timeout mỗi request (giây, số nguyên dương) |
| `CLONE_SELF_JUDGE_EXTRA_HEADERS` | không | — | JSON object `{"header":"value"}` gửi kèm request cho gateway cần routing header. Không được đặt `Authorization`; giá trị phải là ASCII in được (0x20–0x7E); lỗi transport không in header/URL |

Ví dụ Git Bash/macOS:

```bash
export CLONE_SELF_JUDGE_BASE_URL="https://api.example.com/v1"
export CLONE_SELF_JUDGE_MODEL="your-model"
export CLONE_SELF_JUDGE_API_KEY="<API_KEY>"     # đừng lưu dòng này vào file commit
<BINARY> eval bai-viet.md --profile clones/<slug> --judge llm --format json
```

Ví dụ PowerShell:

```powershell
$env:CLONE_SELF_JUDGE_BASE_URL = "https://api.example.com/v1"
$env:CLONE_SELF_JUDGE_MODEL    = "your-model"
$env:CLONE_SELF_JUDGE_API_KEY  = "<API_KEY>"
& <BINARY> eval bai-viet.md --profile clones/<slug> --judge llm --format json
```

Gateway cần header phụ (ví dụ OpenCode Go):

```json
{"User-Agent":"opencode/2.6.6","x-opencode-org-id":"<ORG_ID>","x-opencode-session":"clone-self-smoke"}
```

Đặt giá trị JSON đó vào `CLONE_SELF_JUDGE_EXTRA_HEADERS` (không đặt được `Authorization` trong biến này):

```bash
# Git Bash / macOS
export CLONE_SELF_JUDGE_EXTRA_HEADERS='{"User-Agent":"opencode/2.6.6","x-opencode-org-id":"<ORG_ID>","x-opencode-session":"clone-self-smoke"}'
```

```powershell
# PowerShell
$env:CLONE_SELF_JUDGE_EXTRA_HEADERS = '{"User-Agent":"opencode/2.6.6","x-opencode-org-id":"<ORG_ID>","x-opencode-session":"clone-self-smoke"}'
```

- `CLONE_SELF_JUDGE_EXTRA_HEADERS` là JSON object một dòng; tên header và giá trị phải là ASCII in được, `Authorization` bị từ chối để không ghi đè Bearer key.
- Judge trả JSON `{criteria:[{id,score,reason,evidence}], hard_fails:[...]}`.
- Rust kiểm tra đủ/không trùng tiêu chí, điểm trong `0..=max`, lý do/evidence không rỗng, **quote phải có trong bài** (bỏ qua khác biệt hoa/thường và khoảng trắng), hard-fail id phải có trong rubric; sau đó tự tính tổng từ trọng số.
- Mọi lỗi judge (thiếu env, mạng, HTTP, JSON, schema, quote bịa) → cảnh báo trên stderr và fallback báo cáo rule-only với `judge_error`; lệnh vẫn exit 0. `judge_error` không chép quote/header/URL.
- `--judge off` không đọc biến môi trường judge và không gọi mạng.

### 5.3 Đọc báo cáo

- `verdict`: `PASS` / `REVISE` / `REJECT` / `NEEDS_JUDGE`.
- `mode`: `rules_only` hoặc `llm_judge`.
- `score`: `null` khi rule-only; khi có judge gồm `total`, `max`, `criteria`.
- `findings`: hard-fail/cảnh báo. `line` chỉ có ở rule finding khi rule xác định được dòng (pattern match); `quote` có ở cả rule finding và judge finding (trích đoạn trong bài), có thể vắng nếu không có trích đoạn.
- `stats`: ký tự, từ, câu, đoạn, độ dài câu trung bình, emoji.
- `judge_error`: lý do fallback (nếu có).

---

## 6. Kết nối MCP cho agent

Clone-Self có **MCP server stdio** local: agent khởi chạy tiến trình `<BINARY> mcp --profile <PROFILE_DIR>` và giao tiếp JSON-RPC 2.0 qua stdin/stdout. Không mở cổng mạng, không cần server nền.

### 6.1 Hai tool

| Tool | Việc làm |
|---|---|
| `get_evaluation_lens` | Trả metadata hồ sơ (không owner), tiêu chí, ngưỡng, hard-fail (id/nhãn/mức, không regex), checks, `self.md`, `persona.md`, `rubric_guide`, số nguồn/bằng chứng. Dùng để agent hiểu bạn đánh giá thế nào. Không nhận tham số (bỏ trống `arguments` hoặc `arguments:null` đều được; gửi key khác → tool error `Unknown argument`). |
| `evaluate_content` | Nhận `content` (bắt buộc), `judge` (`off` mặc định hoặc `llm`), `format` (`markdown` mặc định hoặc `json`). Key lạ hoặc sai kiểu → tool error `isError:true` (không echo giá trị). Mọi kết quả thành công có `structuredContent` là JSON report đúng `outputSchema`. `format:"markdown"` trả **2 text item**: Markdown report + JSON report; `format:"json"` trả **1 text item** JSON. Bỏ trống/`null` `arguments` được coi là `{}` nên thiếu `content` → tool error. |

Cả hai tool đều khai báo `inputSchema` (`additionalProperties:false`) và `outputSchema` trong `tools/list`. Request JSON-RPC sai (thiếu/sai `method`, sai `jsonrpc`, không phải object) trả `-32600` với `id:null`; notification hợp lệ (có `method`, không có `id`) không nhận phản hồi.

### 6.2 OpenCode

Tạo/sửa `opencode.json` (hoặc `opencode.jsonc`) ở project hoặc global. Với OpenCode V2, server đặt dưới `mcp.servers`; dùng `protocol: "legacy"` và `codemode: false` để gọi tool trực tiếp:

```jsonc
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "clone-self": {
        "type": "local",
        "command": [
          "<BINARY>",
          "mcp",
          "--profile",
          "<PROFILE_DIR>"
        ],
        "protocol": "legacy",
        "codemode": false,
        "environment": {
          "CLONE_SELF_JUDGE_BASE_URL": "https://api.example.com/v1",
          "CLONE_SELF_JUDGE_MODEL": "your-model",
          "CLONE_SELF_JUDGE_API_KEY": "{env:CLONE_SELF_JUDGE_API_KEY}"
        }
      }
    }
  }
}
```

- `environment` là string map truyền vào tiến trình MCP. OpenCode tự thay `{env:CLONE_SELF_JUDGE_API_KEY}` bằng biến môi trường **của OpenCode**; không viết `$CLONE_SELF_JUDGE_API_KEY` trong JSON và không dán key trực tiếp vào file.
- Nếu chỉ chấm offline (`judge: "off"`), bỏ khối `environment`. Nếu bật `judge: "llm"`, đặt `CLONE_SELF_JUDGE_API_KEY` trong môi trường OpenCode trước khi khởi động; xem cảnh báo quyền riêng tư ở mục 5.2.
- Nếu dùng bản OpenCode cũ, cấu hình có thể đặt trực tiếp dưới `mcp` (`"mcp": { "clone-self": { "type": "local", "command": [...] } }`); kiểm tra `opencode mcp list` và `/mcps` để xem server đã kết nối chưa. OpenCode đặt tên tool dạng `<server>_<tool>`, ví dụ `clone-self_evaluate_content`.

### 6.3 Claude Desktop / host dùng `mcpServers`

Nhiều host (Claude Desktop, Cursor, Windsurf tuỳ phiên bản, …) dùng cấu trúc:

```json
{
  "mcpServers": {
    "clone-self": {
      "command": "<BINARY>",
      "args": ["mcp", "--profile", "<PROFILE_DIR>"]
    }
  }
}
```

Nếu muốn server tự dùng LLM judge, thêm biến môi trường vào khối `env` của host (không cam kết mọi host hỗ trợ `env`):

```json
{
  "mcpServers": {
    "clone-self": {
      "command": "<BINARY>",
      "args": ["mcp", "--profile", "<PROFILE_DIR>"],
      "env": {
        "CLONE_SELF_JUDGE_BASE_URL": "https://api.example.com/v1",
        "CLONE_SELF_JUDGE_MODEL": "your-model",
        "CLONE_SELF_JUDGE_API_KEY": "<API_KEY>"
      }
    }
  }
}
```

### 6.4 Codex (`~/.codex/config.toml`)

```toml
[mcp_servers.clone-self]
command = "<BINARY>"
args = ["mcp", "--profile", "<PROFILE_DIR>"]
```

Nếu muốn MCP server tự gọi LLM judge, thêm bảng `env` (không commit file config có key):

```toml
[mcp_servers.clone-self.env]
CLONE_SELF_JUDGE_BASE_URL = "https://api.example.com/v1"
CLONE_SELF_JUDGE_MODEL = "your-model"
CLONE_SELF_JUDGE_API_KEY = "<API_KEY>"
```

### 6.5 Kiểm tra MCP thủ công

Tạo file `mcp-test.jsonl` (mỗi dòng một JSON):

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"manual-test","version":"1.0"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_evaluation_lens","arguments":{}}}
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"evaluate_content","arguments":{"content":"Nội dung cần chấm ở đây.","judge":"off","format":"markdown"}}}
```

Chạy:

```bash
<BINARY> mcp --profile clones/<slug> < mcp-test.jsonl
```

PowerShell (khuyến nghị dùng pwsh 7; đặt UTF-8 để tiếng Việt qua pipe không lỗi):

```powershell
$OutputEncoding = [Text.UTF8Encoding]::new()
Get-Content mcp-test.jsonl -Encoding utf8 | & <BINARY> mcp --profile "clones\<slug>"
```

Kỳ vọng: stdout chỉ có các dòng JSON phản hồi cho id 1, 2, 3, 4 (notification không phản hồi); stderr rỗng. Server thoát khi stdin đóng (EOF). Với id 4, `content` có 2 item (Markdown rồi JSON); `structuredContent` luôn là JSON report.

### 6.6 Kiểm thử MCP với agent thật (OpenCode)

Ngoài test giao thức bằng pipe ở trên, nên thử một agent thật gọi tool. Các bước dưới đây không sửa gì trong repo:

1. Tạo thư mục tạm ngoài repo, ví dụ `%TEMP%\clone-self-agent-demo`, và tạo `opencode.json` theo mẫu 6.2 với đường dẫn **tuyệt đối** tới `<BINARY>` và tới `clones\<slug>`; dùng `protocol:"legacy"`, `codemode:false`. Không cần khối `environment` nếu chỉ thử `judge:"off"`.
2. Mở terminal tại thư mục tạm đó (để OpenCode đọc config), kiểm tra kết nối. Bản OpenCode CLI có thể chỉ liệt kê MCP global ở lệnh sau; nếu nó báo “No MCP servers configured” dù config đúng, bỏ qua và xác nhận bằng bước 3:

```bash
opencode mcp list
```

3. Chạy một prompt thật để agent gọi cả hai tool (tuỳ phiên bản OpenCode, dùng `--standalone --auto` để không sửa file):

```bash
opencode run --standalone --auto "Dùng MCP server clone-self: gọi get_evaluation_lens một lần, rồi gọi evaluate_content với nội dung 'Đây là bài thử nghiệm ngắn để kiểm tra verdict.' judge=off format=json. Trả lời ngắn gọn verdict, profile slug, score và tên tool đã gọi."
```

Kỳ vọng: agent gọi được `clone-self_get_evaluation_lens` và `clone-self_evaluate_content`, báo profile `duc-self` (với hồ sơ Duc-self), verdict rules-only (`REVISE` với bài mẫu ngắn do rule `min_words`/`action markers`; `NEEDS_JUDGE` nếu bài không có finding), `score:null`; không có file nào trong repo bị thay đổi. Để thấy log kết nối, thêm `--print-logs --log-level debug` và tìm dòng `mcp connected` với `server=clone-self tools=2`. Nếu agent không thấy tool, xem hàng “OpenCode không kết nối MCP” ở mục 9.

### 6.7 Prompt mẫu cho agent

```text
Hãy dùng MCP server clone-self. Trước tiên gọi get_evaluation_lens để nạp lăng kính
đánh giá của chủ hồ sơ. Sau đó với mỗi bài content tôi đưa, gọi evaluate_content
với judge="llm" (hoặc "off" nếu tôi yêu cầu chỉ kiểm rule). Giải thích verdict,
điểm từng tiêu chí, bằng chứng và 3 việc nên sửa. Không tự bịa điểm nếu judge lỗi;
hãy nói rõ báo cáo đang là rule-only.
```

### 6.8 Bảo mật MCP

- Server chỉ chạy local qua stdio, không mở port. Không expose ra Internet khi chưa có lớp xác thực.
- `get_evaluation_lens` trả `self.md`/`persona.md` cho agent đang kết nối. Chỉ dùng agent tin cậy.
- Không đưa `--profile` trỏ tới thư mục công khai; hồ sơ cá nhân giữ trong `clones/` (gitignored).
- Không in key ra log; key chỉ nằm trong biến môi trường của tiến trình/host.
- **Egress khi dùng LLM judge:** `judge:"llm"` (MCP) hoặc `--judge llm` (CLI) gửi `self.md`, `persona.md`, nhãn tiêu chí, nhãn hard-fail và toàn bộ nội dung cần chấm tới `CLONE_SELF_JUDGE_BASE_URL`. Chỉ dùng endpoint/provider bạn tin cậy. `judge:"off"` / `--judge off` không gửi dữ liệu ra ngoài.
- MCP server validate và nạp hồ sơ **một lần lúc khởi động**. Sau khi sửa `profile.yaml`, `self.md`, `persona.md` hay `rubric.md`, hãy khởi động lại MCP server hoặc reconnect trong host để dùng bản mới.

---

## 7. Xuất bản chia sẻ an toàn

```bash
<BINARY> export --profile clones/<slug> --share --output dist/<slug>-share
```

- Output phải chưa tồn tại hoặc đang rỗng; lệnh từ chối ghi đè.
- Chỉ gồm đúng: `README.md`, `profile.yaml`, `rubric.md`.
- Không gồm `self.md`, `persona.md`, `evidence.md`, `conflicts.md`, `corrections.md`, owner, source path, sentinel hay secret.
- README không chứa regex pattern; `rubric.md` là bản rubric đầy đủ đi kèm.
- Nếu file sinh ra chứa owner name, source path, sentinel hoặc secret-like content, lệnh **từ chối** và chỉ báo tên file + loại vi phạm.
- Trước khi gửi, đọc lại `README.md` và `rubric.md`.

---

## 8. Cập nhật hồ sơ và version

Khi bạn muốn sửa hồ sơ hoặc rubric:

1. Ghi lại correction vào `corrections.md` (ngày, trước → sau, lý do, file ảnh hưởng).
2. Sửa evidence/self/persona/rubric liên quan; mâu thuẫn ghi vào `conflicts.md`.
3. Tăng `version` trong `profile.yaml`: sửa nhỏ → patch; thêm nguồn/tiêu chí mới → minor.
4. Chạy lại `validate`; nếu rubric đổi, chạy lại 1–2 bài mẫu để xem verdict có hợp lý không.
5. Nếu bạn sửa **repo code/docs** (không phải hồ sơ local): tăng version đồng bộ ở `VERSION`, `crates/clone-self/Cargo.toml` và `clone-self/SKILL.md` theo semver; cập nhật `Cargo.lock` (`cargo build --manifest-path crates/clone-self/Cargo.toml` không `--locked`, hoặc `cargo update -p clone-self --manifest-path crates/clone-self/Cargo.toml`); cập nhật literal version trong `crates/clone-self/tests/skill_assets.rs`; cập nhật `CHANGELOG.md`; chạy `cargo test -j 1 --manifest-path crates/clone-self/Cargo.toml --locked`. **Không** bump `package.json` / `SKILL.md` gốc của Distilly (giữ `1.0.0`).

Agent có thể hỗ trợ qua Skill `clone-self/SKILL.md` và các prompt trong `clone-self/prompts/`.

---

## 9. Troubleshooting

| Triệu chứng | Nguyên nhân thường gặp | Cách xử lý |
|---|---|---|
| `missing or unreadable required file …` | Thiếu 1 trong 7 file gốc hoặc sai thư mục `--profile` | Chép đủ template vào `clones/<slug>/`; kiểm tra đường dẫn |
| `criteria max points must sum to 100` | Trọng số cộng không bằng 100 | Sửa `max` trong `rubric.md`; mặc định 25/25/30/20 |
| `is not a valid regex` | Pattern sai cú pháp | Sửa pattern; hoặc để `patterns: []` nếu muốn judge tự bắt |
| `unknown evidence reference [E#]` | `[E#]` không có trong `evidence.md` | Thêm entry `E#` hoặc sửa tham chiếu |
| `secret-like content detected in …` | File chứa chuỗi giống token/key | Xoá secret khỏi hồ sơ; không commit; dùng biến môi trường |
| Build Windows lỗi `dlltool.exe`/`gcc.exe` not found | Thiếu MinGW trên `PATH` | Cài WinLibs/MSYS2, thêm thư mục `bin` chứa `gcc`, `dlltool` vào `PATH`, mở terminal mới |
| MCP không thấy tool / stdout có log lạ | Host in log hoặc server chạy sai lệnh | Đảm bảo lệnh là `<BINARY> mcp --profile <PROFILE_DIR>`; stdout chỉ được chứa JSON-RPC; xem stderr |
| OpenCode không kết nối MCP | Sai schema cấu hình (V2 dùng `mcp.servers`) hoặc thiếu `protocol: "legacy"` | Dùng đúng JSON mẫu mục 6.2; chạy `opencode mcp list`, `/mcps` |
| Judge luôn fallback `rules_only` | Thiếu env, URL/model sai, mạng lỗi, judge trả JSON sai/quote bịa | Đọc `judge_error`; kiểm tra biến môi trường; thử lại với `--judge off` để tách lỗi rule vs judge |
| `export` từ chối | Output dir không rỗng, hoặc phát hiện owner/source path/sentinel/secret trong output | Dùng thư mục mới/rỗng; sửa `rubric.md` để bỏ nội dung riêng tư (README không chứa regex pattern) |
| `clones/duc-self` không thấy trong git | Đúng thiết kế: `clones/` bị gitignore | Không `git add -f`; sao lưu local nếu cần |

---

## 10. Checklist hoàn tất

- [ ] Đã build `<BINARY>` và chạy được `--help`.
- [ ] `clones/<slug>/` có đủ 7 file; `profile.yaml` đúng schema.
- [ ] `self.md`/`persona.md` có `[E#]`; `evidence.md` có Source/Level/Confidence hợp lệ.
- [ ] `rubric.md` tổng max = 100, `pass > revise`.
- [ ] `<BINARY> validate --profile clones/<slug>` trả `OK`.
- [ ] `<BINARY> eval <bài> --profile clones/<slug> --judge off` cho verdict hợp lý, `score = null`.
- [ ] (Nếu dùng) `<BINARY> eval <bài> ... --judge llm` chạy được, hoặc fallback có `judge_error` rõ ràng.
- [ ] Nếu dùng LLM judge: đã xác nhận endpoint tin cậy và hiểu rằng `self.md`, `persona.md`, nhãn tiêu chí/hard-fail và nội dung cần chấm sẽ được gửi tới endpoint đó.
- [ ] Agent kết nối MCP, gọi được `get_evaluation_lens` và `evaluate_content`.
- [ ] `export --share` chỉ tạo `README.md`, `profile.yaml`, `rubric.md`; không lộ owner/path/secret.
- [ ] Không commit `clones/`, token hay nội dung riêng tư.

## Tài liệu liên quan

- Tổng quan repo: [`CLONE_SELF.md`](../CLONE_SELF.md)
- Skill cho agent: [`clone-self/SKILL.md`](../clone-self/SKILL.md)
- Calibration report: [`docs/calibration/2026-12-27-duc-self-calibration.md`](calibration/2026-12-27-duc-self-calibration.md)
- Thiết kế gốc: [`docs/superpowers/specs/2026-12-27-clone-self-design.md`](superpowers/specs/2026-12-27-clone-self-design.md)
- Kế hoạch v1.2 MCP: [`docs/superpowers/plans/2026-12-27-clone-self-v1.2-mcp.md`](superpowers/plans/2026-12-27-clone-self-v1.2-mcp.md)
- Kế hoạch v0.4.1 hardening: [`docs/superpowers/plans/2026-12-27-clone-self-v0.4.1-hardening.md`](superpowers/plans/2026-12-27-clone-self-v0.4.1-hardening.md)
