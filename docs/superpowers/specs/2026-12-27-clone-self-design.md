# Clone-Self / Duc-self — Design

- Ngày: 2026-12-27
- Trạng thái: Draft — chờ chủ dự án duyệt
- Repo: `duclm1x1/Clone-Self` (fork của `titanwings/distilly`, nhánh `dot-skill`)
- Ngôn ngữ sản phẩm: tiếng Việt là chính; code, tên file và tài liệu kỹ thuật dùng tiếng Anh.

## 1. Ý tưởng và lý do

`Clone-Self` là một fork của Distilly, dùng Distilly làm nền để distill con người thành Person Profile bằng Markdown. Trên nền đó, Clone-Self bổ sung một lớp sản phẩm riêng:

1. **Tự distill có bằng chứng** — hồ sơ về chính chủ sở hữu (Duc), không chỉ là “owner context” ngắn gọn mà còn có hệ giá trị, cách nghĩ, cách nói, blind spots và giới hạn.
2. **Đánh giá content theo con người Duc** — một CLI viết bằng Rust đọc hồ sơ Markdown và chấm nội dung theo rubric của Duc, trả về điểm, lý do, bằng chứng và gợi ý sửa.
3. **Học và tiến hoá** — mọi correction của Duc được ghi lại; hồ sơ và rubric có phiên bản, có nguồn, không tự bịa.

`Duc-self` là clone đầu tiên và là ca sử dụng chính của Clone-Self. Thành công của v1 là: đưa một bài content tiếng Việt vào, nhận lại một báo cáo đủ rõ để Duc quyết định **giữ / sửa / bỏ**, và báo cáo đó truy được về các tiêu chí trong hồ sơ Duc-self.

## 2. Nguồn tham khảo đã khảo sát

Các repo sau được dùng như **nguồn học ý tưởng**, không copy mã nguồn hay prompt nguyên văn. Riêng các repo không có giấy phép rõ ràng chỉ dùng để tham khảo khái niệm.

| Repo | Giấy phép | Điều đáng học | Clone-Self lấy gì |
|---|---|---|---|
| `titanwings/distilly` | MIT | Agent Skills, flow `owner`, `colleague`/`relationship`/`celebrity`, versioning, installer | Nền repo, luồng owner (`self` là alias của `owner`), chuẩn Markdown + frontmatter |
| `YIKUAIBANZI/forge-skill` | MIT | Tách `forge-self` và `forge-persona`; schema `self` có L0 hard rules → L5 corrections; 8 tham số quyết định; evidence + confidence | Cấu trúc lớp tính cách và tham số quyết định cho `self.md` |
| `alchaincyf/nuwa-skill` | MIT | 5 lớp (voice, mental models, heuristics, anti-patterns, honesty boundaries); triple validation; blind evaluation | Mental models, decision heuristics, honesty boundaries, golden evaluation |
| `notdog1998/yourself-skill` | MIT | `Self Memory` + `Persona`; ưu tiên nguồn từ chính Duc (chat, ghi chú, quyết định) | Self Memory layer và thứ tự ưu tiên nguồn |
| `agenmod/immortal-skill` | MIT | 4 chiều procedure / interaction / memory / personality; evidence `verbatim` > `artifact` > `impression`; `conflicts.md`; manifest có hash | Evidence grading, conflicts, manifest cho profile |
| `xixu-me/awesome-persona-distill-skills` | CC0-1.0 | Danh mục công cụ và pattern self-distill/relationship/public-figure | Tài liệu tham chiếu, không phụ thuộc runtime |
| `sdamkkk/awesome-distill-skills` | Không rõ ràng (NOASSERTION) | So sánh phương pháp, case study, validation report | Tham chiếu phương pháp; không copy code/prompt |
| `kokiainet/anti-distill` | Không có license được GitHub nhận diện | Tách bản chia sẻ và bản riêng tư; nhận diện phần “core knowledge” | Nguyên tắc tách dữ liệu công khai / riêng tư; **không** đưa chức năng làm rỗng tri thức vào v1 |
| `Orzjh/anti-distillation-skill` | Không rõ ràng (NOASSERTION) | Rủi ro khi dữ liệu cá nhân bị distill ngoài ý muốn | Cảnh báo quyền riêng tư trong tài liệu; **không** đưa trap/poison vào v1 |

Kết luận từ khảo sát:

- Distilly **đã có** `owner` cho self-distill, và `self`/`yourself` đang là alias của `owner`. Vì vậy không cần thêm một family mới vào lõi Python của Distilly; làm vậy sẽ phải sửa compatibility và dễ xung đột với upstream.
- Khoảng trống của Distilly là: hồ sơ owner hiện tại thiên về context ngắn (công việc, giao tiếp, ranh giới), chưa có **mental models, decision heuristics, evidence grading, rubric đánh giá content, và Rust evaluator**.
- Các repo anti-distill chỉ nên ảnh hưởng đến **bảo vệ dữ liệu và tách bản chia sẻ**, không nên biến Clone-Self thành công cụ đầu độc dữ liệu.

## 3. Mục tiêu, phi mục tiêu, chống mục tiêu

### Mục tiêu v1

- Giữ Distilly chạy được như upstream; không phá các flow `colleague`, `relationship`, `celebrity`, `owner`.
- Có một hồ sơ `Duc-self` dạng Markdown, có nguồn và mức tin cậy, dùng được ngay cho việc đánh giá content.
- Có CLI Rust `clone-self` chạy local, chấm content theo rubric của hồ sơ, xuất báo cáo Markdown và JSON.
- Có bộ prompt/flow Clone-Self để tạo/cập nhật hồ sơ và rubric từ nguồn mới hoặc correction của Duc.
- Có test và bộ nội dung mẫu để chứng minh kết quả; giữ được khả năng merge upstream.

### Phi mục tiêu v1

- Không phải chatbot nhập vai Duc; không trả lời “Duc sẽ nói gì” trong mọi ngữ cảnh.
- Không tự động đăng bài, không thay Duc quyết định cuối cùng.
- Không xây web UI, database, vector store hay cloud sync.
- Không thu thập chat tự động trong v1; nguồn do Duc chỉ định hoặc đặt trong thư mục local.
- Không làm tính năng anti-distill đầu độc dữ liệu (decoy/pollution/poison).
- Không khẳng định Clone-Self là Duc thật, không dùng để giả mạo danh tính.

### Chống mục tiêu (làm gì cũng coi như thất bại)

- Bịa tính cách, MBTI, quan điểm hoặc trích dẫn không có trong nguồn.
- Đẩy dữ liệu cá nhân, nguyên văn chat, bí mật kinh doanh hay API key lên fork công khai.
- Chấm điểm không giải thích được, hoặc sửa hồ sơ/rubric sau khi đã thấy kết quả để “khớp” kết quả.
- Làm hỏng upstream tới mức không merge được các bản vá của Distilly.

## 4. Các phương án đã cân nhắc

### Phương án A — Lớp mở rộng Clone-Self trên Distilly (chọn)

Giữ nguyên lõi Python/prompt của Distilly. Thêm lớp `clone-self` gồm Agent Skill mở rộng, prompt tự distill sâu, schema Markdown, và crate Rust. Hồ sơ `Duc-self` nằm trong thư mục local được ignore khi push.

- Ưu: ít xung đột upstream; đúng hướng “dùng Distilly làm nền”; Rust và Markdown là phần chính của sản phẩm mới.
- Nhược: có hai entry point (Distilly và Clone-Self) cần tài liệu rõ.

### Phương án B — Thêm family `self` vào lõi Distilly

Sửa `tools/skill_presets.py`, `skill_writer.py`, prompt flows, test để `self` là family riêng thay vì alias `owner`.

- Ưu: mọi thứ nằm trong một pipeline Distilly.
- Nhược: `self`/`yourself` đang được map sang `owner`/`relationship` để giữ tương thích skill cũ; sửa lõi dễ gây regression và xung đột merge. Phần Python vẫn là nơi gánh logic mới thay vì Rust.

### Phương án C — Meta-repo gom nhiều fork

Clone thêm forge-skill, nuwa-skill, yourself-skill, immortal-skill… thành các thư mục con và viết lớp điều phối.

- Ưu: có nhiều engine để thử nghiệm.
- Nhược: nặng, trùng lặp chức năng, license đa dạng, khó nâng cấp. Không cần thiết cho v1.

**Quyết định:** chọn Phương án A. Lý do: tận dụng được Distilly mà không phá upstream; cho phép Clone-Self lớn dần như sản phẩm riêng; giữ được Rust làm engine đánh giá và Markdown làm nguồn chân lý.

## 5. Kiến trúc

```
Nguồn của Duc (tài liệu CaloTrack, Social Agent docs, ghi chú, chat do Duc chỉ định…)
        │  (chỉ đọc phần Duc cho phép; không đưa raw source vào repo)
        ▼
Distilly owner flow + Clone-Self self prompts (Markdown)
        │  trích xuất có evidence + confidence + conflicts
        ▼
clones/duc-self/  (local, gitignored)
  profile.yaml · self.md · persona.md · rubric.md
  evidence.md · conflicts.md · corrections.md
        │
        ▼
Rust CLI `clone-self`
  profile loader → rule checks → optional LLM judge → aggregate → report
        │
        ▼
Báo cáo Markdown / JSON: điểm, verdict, bằng chứng, hard-fail, gợi ý sửa
```

### 5.1 Cấu trúc repo (dự kiến)

```
Clone-Self/
├── SKILL.md                      # Distilly gốc; chỉ thêm 1 mục route sang Clone-Self
├── README.md                     # thêm phần Clone-Self, giữ README Distilly
├── CHANGELOG.md                  # Keep a Changelog, theo version của Clone-Self
├── VERSION                       # version của Clone-Self (không phải version upstream)
├── clone-self/                   # Agent Skill thuần Markdown, cài được độc lập
│   ├── SKILL.md                  # name: clone-self — tạo/cập nhật clone, rubric, chấm content
│   ├── prompts/                  # prompt tự distill sâu (nội dung gốc của Clone-Self)
│   │   ├── self_intake.md
│   │   ├── self_analyzer.md
│   │   ├── mental_models.md
│   │   ├── rubric_builder.md
│   │   └── correction_handler.md
│   └── templates/                # schema Markdown mẫu cho profile, rubric, report
├── crates/
│   └── clone-self/               # Rust package + binary `clone-self`
│       ├── Cargo.toml
│       ├── src/
│       └── tests/
│           ├── fixtures/         # profile + content tổng hợp, không chứa dữ liệu thật
│           └── ...
├── clones/
│   └── .gitkeep                  # thư mục chứa clone cá nhân, bị gitignore
└── docs/superpowers/specs/       # tài liệu thiết kế
```

- `clone-self/` là payload Agent Skill sạch: không có `Cargo.toml`, `src/`, `target/` hay fixture Rust bên trong; host cài Skill không kéo theo mã build.
- Crate Rust nằm ở `crates/clone-self/`; chạy bằng `cargo test --manifest-path crates/clone-self/Cargo.toml` (không cần Cargo workspace ở root). Thêm `/target/` và `crates/*/target/` vào `.gitignore`.
- `clones/` nằm trong `.gitignore`; chỉ commit template và fixture giả lập.
- **Version:** `package.json` và `SKILL.md` của Distilly giữ nguyên version upstream (hiện `1.0.0`) để merge dễ. Clone-Self có version riêng ở `VERSION`, phản chiếu vào `crates/clone-self/Cargo.toml` khi crate tồn tại; `CHANGELOG.md` ghi theo version Clone-Self. Test kiểm tra `VERSION` khớp `Cargo.toml`.
- Tên package upstream giữ nguyên trong v1; chỉ đổi branding khi có quyết định riêng.

### 5.2 Hồ sơ `Duc-self` (Markdown-first)

Thư mục local: `clones/duc-self/` (hoặc đường dẫn do `--profile` chỉ định).

```
duc-self/
├── profile.yaml        # metadata: name, slug, version, updated, sources, visibility=local
├── self.md             # con người: identity, hard rules, values, decision style, blind spots, self memory
├── persona.md          # cách nói và cách nghĩ khi dùng để đánh giá: voice, mental models, heuristics, anti-patterns, boundaries
├── rubric.md           # tiêu chí chấm content + trọng số + hard fails + cách diễn giải
├── evidence.md         # sổ bằng chứng: claim → source → evidence level → confidence
├── conflicts.md        # mâu thuẫn chưa giải quyết / đã giải quyết
└── corrections.md      # lịch sử Duc sửa hồ sơ hoặc sửa cách chấm
```

Nguyên tắc nội dung:

- Mỗi claim trong `self.md`/`persona.md` phải truy được về một dòng trong `evidence.md`.
- Evidence level: `verbatim` > `artifact` > `impression` > `inferred`.
- Confidence: `high` / `medium` / `low`; `inferred` không được ghi như sự thật.
- Không tự suy ra MBTI, tôn giáo, chính trị, sức khoẻ, tài chính cá nhân khi không có nguồn.
- Mỗi mục có dòng `Sources` hoặc mã nguồn để đối chiếu.
- Khi nguồn mâu thuẫn: ghi vào `conflicts.md`, ưu tiên nguồn mới hơn và lời Duc tự nói, không tự hoà giải.

`self.md` dự kiến có các phần:

1. Identity & scope — Duc là ai trong phạm vi tài liệu hiện có; scope nào đã đủ dữ kiện (ví dụ: giọng content CaloTrack), scope nào chưa.
2. Hard rules (`will` / `won't` / `bottom line`) — những điều Duc luôn làm / không làm khi viết và duyệt content.
3. Values — thứ tự ưu tiên giá trị, kèm bằng chứng.
4. Decision style — mô tả định tính, không bắt buộc chấm điểm 1–10 nếu thiếu bằng chứng.
5. Blind spots & contradictions — điểm mù, mâu thuẫn, open questions.
6. Self memory — dự án, vai trò, trải nghiệm, bài học có bằng chứng.
7. Source map — bảng nguồn tổng hợp.

`persona.md` dự kiến có:

1. Voice & expression DNA — xưng hô, nhịp câu, từ hay dùng, từ cấm, mức emoji, thói quen mở/kết.
2. Mental models — 0–5 mô hình đã qua kiểm tra (xuất hiện ở ≥2 ngữ cảnh, có khả năng suy ra quan điểm mới, không phải kiến thức phổ thông).
3. Decision heuristics — “gặp X thì làm Y”, kèm ví dụ có thật.
4. Anti-patterns — điều Duc ghét trong content.
5. Honesty boundaries — điều không được khẳng định thay Duc; khi nào phải nói “chưa đủ dữ kiện”.
6. Evaluation lens — cách Duc nhìn một bài content: câu hỏi đầu tiên là gì, đánh đổi nào được chấp nhận.

**Khởi tạo Duc-self v0:** chỉ dùng các nguồn đã có trong máy và đã đọc được trong quá trình khảo sát (ghi rõ đường dẫn tuyệt đối; thư mục `Personal Brading` giữ đúng chính tả hiện có):

1. `E:\AI\Digital Control - Calo Track + Lai Duc AI\Personal Brading\Context\CALOTRACK_LAI_DUC_VOICE_PERSONALITY_FROM_SHREDAN72_STUDY_2026-06-01.md`
2. `E:\AI\Digital Control - Calo Track + Lai Duc AI\Personal Brading\Context\CALOTRACK_LAI_DUC_UGC_IDENTITY_RULE_2026-05-31.md` (chỉ phần tinh thần/giọng, không lấy dữ liệu nhận dạng khuôn mặt)
3. `E:\AI\Rushupload\Social Agent\Personality\Agent.md`
4. `E:\AI\Rushupload\Social Agent\Personality\Persona-Engine.md`

Đây là các file **chỉ đọc**; không copy nguyên văn vào repo public, chỉ trích xuất claim đã diễn giải kèm mã nguồn và dẫn chứng ngắn. Vì tài liệu hiện có chủ yếu là tài liệu thương hiệu (CaloTrack, Social Agent), hồ sơ v0 phải ghi rõ giới hạn: “nguồn hiện có chủ yếu ở miền CaloTrack / social content; chưa có MBTI hay dữ liệu đời sống”. Không suy diễn các miền chưa có nguồn; ghi chúng vào `Open questions`. Khi Duc bổ sung nguồn mới, hồ sơ nâng version, không ghi đè lịch sử.

### 5.3 Rubric đánh giá content

`rubric.md` có YAML frontmatter cho phần máy đọc và phần Markdown giải thích cho người đọc. Trọng số mặc định ban đầu (sẽ tinh chỉnh bằng golden cases):

| Tiêu chí | ID | Điểm tối đa | Đo cái gì |
|---|---|---:|---|
| Giọng & cách diễn đạt | `voice` | 25 | Có ra giọng Duc không: xưng hô, nhịp, từ ngữ, mức hype, emoji, cấu trúc câu |
| Giá trị & ranh giới | `values` | 25 | Có đúng điều Duc tin và không phạm điều Duc ghét không; tôn trọng người đọc |
| Cách nghĩ & chất lượng lập luận | `thinking` | 30 | Một ý rõ, ví dụ cụ thể, bằng chứng, đánh đổi, tránh hứa hẹn / khẳng định quá mức |
| Tác động & hành động | `impact` | 20 | Người đọc có hiểu ra điều gì và có bước tiếp theo rõ ràng không; CTA có nhẹ và thật không |

Quy tắc hard-fail (vi phạm tùy mức sẽ chặn PASS hoặc kéo verdict xuống):

- Bịa số liệu, bịa trích dẫn, bịa bằng chứng.
- Hứa kết quả chắc chắn (“100%”, “đảm bảo giảm X kg”), claim y tế/dinh dưỡng nguy hiểm.
- Giật tít rẻ, xúc phạm / shaming người đọc, thao túng cảm xúc để bán hàng.
- Nội dung trái trực tiếp với hard rules / values trong hồ sơ.

Verdict khi có semantic judge:

- `PASS`: tổng ≥ 80 và không có hard-fail nghiêm trọng.
- `REVISE`: 60–79, hoặc có hard-fail mức cảnh báo / cần sửa.
- `REJECT`: < 60 hoặc có hard-fail nghiêm trọng.

Verdict khi `--judge off` (chỉ rule, không có điểm từng tiêu chí, `score = null`):

- `REJECT`: rule phát hiện hard-fail nghiêm trọng.
- `REVISE`: rule phát hiện hard-fail cảnh báo hoặc vi phạm rule cần sửa.
- `NEEDS_JUDGE`: rule không thấy vi phạm, nhưng **chưa** kết luận PASS vì chưa chấm ngữ nghĩa.

Điểm và ngưỡng chỉ có ý nghĩa khi đi kèm lý do và bằng chứng trích từ bài; không có “điểm đẹp mà không giải thích”. Offline rule tuyệt đối không bịa điểm ngữ nghĩa.

### 5.4 Rust CLI `clone-self`

Tên binary: `clone-self`.

Lệnh v1:

```text
clone-self validate --profile <dir>
clone-self eval <content.md> --profile <dir> [--judge off|llm] [--format md|json] [--output <path>]
```

- `validate`: kiểm tra cấu trúc hồ sơ, frontmatter, trọng số rubric, evidence links, secret patterns; exit code khác 0 nếu lỗi.
- `eval`: chấm nội dung và in báo cáo ra stdout hoặc file.
- Không cần lệnh `init` trong v1; hồ sơ được tạo bởi prompt/host agent.

Luồng đánh giá:

1. **Load** profile và rubric từ Markdown; validate.
2. **Deterministic checks (luôn chạy, offline):**
   - thống kê văn bản: số câu/đoạn, độ dài câu, mật độ emoji, từ ngữ rủi ro;
   - quét `banned_phrases` / regex trong rubric;
   - kiểm tra cấu trúc cần có (ví dụ: có một hành động rõ ở cuối — theo khai báo rubric, không hard-code quá nhiều);
   - phát hiện claim rủi ro đơn giản bằng danh sách pattern trong rubric (chỉ là tín hiệu, không thay thế phán đoán ngữ nghĩa).
3. **Semantic judge (tùy chọn, khi `--judge llm`):**
   - gọi endpoint OpenAI-compatible (base URL, model, API key lấy từ biến môi trường; không lưu vào repo);
   - gửi hồ sơ rút gọn + rubric + content + yêu cầu trả JSON (điểm từng tiêu chí, evidence quote, lý do, hard-fail đề xuất);
   - Rust parse, kiểm tra hợp lệ và tự tính lại tổng từ trọng số; không tin điểm tổng do model tự tính.
4. **Aggregate:**
   - nếu có judge hợp lệ: điểm tiêu chí lấy từ judge; hard-fail của rule và judge hợp nhất; áp verdict `PASS` / `REVISE` / `REJECT` theo ngưỡng và hard-fail;
   - nếu không có judge: chỉ xuất rule report, `score = null`, verdict `REJECT` / `REVISE` / `NEEDS_JUDGE` như mục 5.3; ghi rõ “chưa chấm ngữ nghĩa”;
   - nếu `--judge llm` thất bại (mạng, HTTP, JSON lỗi): báo lỗi rõ ràng và fallback sang rule report, không tự bịa điểm.
5. **Report:**
   - Markdown: verdict, tổng điểm (nếu có), bảng tiêu chí, hard-fail, trích dẫn theo dòng, 3 việc nên sửa trước.
   - JSON: schema ổn định cho máy đọc.

Dependencies dự kiến: `clap`, `serde`, `serde_json`, `serde_yaml`, `ureq` (hoặc HTTP client tối giản), `regex`, `unicode-segmentation`; ưu tiên ít dependency, build nhanh. Không dùng async runtime nếu không cần.

Bảo mật: API key chỉ đọc từ env; không ghi vào report/log; báo lỗi không in nội dung bí mật. Không gọi mạng khi `--judge off`.

### 5.5 Tích hợp Distilly

- Không sửa lõi `tools/` của Distilly trong v1.
- Thêm `clone-self/SKILL.md` (frontmatter `name: clone-self`) làm entry point cho agent khi làm việc với self clone.
- Thêm một dòng route trong `SKILL.md` gốc: yêu cầu “clone-self / Duc-self / chấm content theo Duc” → đọc `clone-self/SKILL.md`.
- Prompt `clone-self/prompts/` là nội dung gốc, không copy từ repo khác. Nếu sau này tái sử dụng ý tưởng có giấy phép, ghi công trong `NOTICE`/README.
- Khi hồ sơ đã đủ, có thể xuất bản tóm tắt tương thích Distilly owner profile để dùng với `tools/owner_profile.py` nếu cần; không bắt buộc trong v1.

### 5.6 Quyền riêng tư và anti-distill

- Fork `duclm1x1/Clone-Self` hiện là **public** (fork của repo public). Vì vậy:
  - `clones/` bị gitignore; hồ sơ cá nhân, evidence và corrections của Duc không được commit/push.
  - Repo chỉ chứa template, prompt, code và fixture tổng hợp.
  - Trước khi commit, quét secret pattern và tên/nội dung riêng tư ngoài ý muốn.
- Học từ anti-distill ở mức **bảo vệ**:
  - tách “private working profile” khỏi “shareable summary” (có thể thêm `clone-self export --share` ở phiên bản sau);
  - không lưu raw chat logs trong hồ sơ;
  - ghi rõ nguồn nào là riêng tư và không xuất ra ngoài.
- Không triển khai decoy, pollution, poison hay trick chống distill trong v1.

## 6. Những gì để builder quyết định

- Chọn HTTP client Rust và chi tiết parse response JSON của judge.
- Chọn schema JSON chính xác cho report; thiết kế lỗi/exit code.
- Cách tổ chức module Rust và parser Markdown/frontmatter.
- Ngôn ngữ prompt (tiếng Việt là chính; giữ key tiếng Anh trong schema).
- Cách tốt nhất để giữ `README.md` gốc của Distilly và thêm phần Clone-Self mà vẫn dễ merge.
- Bổ sung CI nhỏ (cargo test) nếu không đụng workflow upstream.

## 7. Kiểm thử và tiêu chí hoàn thành

### Test

- **Rust unit tests:** parse profile/rubric, validate evidence references, banned phrases, tính điểm/trọng số, áp hard-fail, verdict, format báo cáo, parse JSON của judge (kể cả JSON lỗi/thiếu field).
- **Rust integration tests:** dựng profile fixture + content mẫu; chạy `eval` với judge off; chạy judge qua mock server local; kiểm tra exit code và report.
- **Golden cases:** ít nhất 3 bài tổng hợp, không dùng nội dung thật của Duc. Offline (`--judge off`) phải cho: bài sạch → `NEEDS_JUDGE` + `score = null`, bài có rule cảnh báo → `REVISE`, bài có hard-fail nghiêm trọng → `REJECT`. Với mock judge: tương ứng `PASS` / `REVISE` / `REJECT`, tổng điểm tính lại từ trọng số rubric.
- **Version test:** `VERSION` khớp `crates/clone-self/Cargo.toml`; `package.json` và `SKILL.md` gốc vẫn khớp version upstream (`1.0.0` cho tới khi upstream đổi).
- **Regression Distilly:** chạy `node bin/distilly.mjs --check-package`; chạy test Python upstream trong môi trường Linux/WSL hoặc CI, không sửa test cũ để né lỗi.
- **Baseline Windows (2026-12-27):** `pytest` upstream cho kết quả 121 pass, 12 fail + 1 skip do test giả định POSIX (`chmod 0600`, `PATH=/usr/bin:/bin`, `HOME` không được installer trên Windows tôn trọng). Riêng `test_claude_auto_install_is_opt_in_with_legacy_env_compatibility` còn ghi nhầm skill test `colleague-legacy-on` vào `~/.claude/skills` (đã xoá). Vì vậy không dùng full pytest trên Windows làm cổng regression; test của Clone-Self phải tự cô lập, chỉ ghi trong thư mục tạm.

### Tiêu chí hoàn thành v1

1. `cargo test --manifest-path crates/clone-self/Cargo.toml` chạy pass.
2. `clone-self validate --profile clones/duc-self` pass với hồ sơ Duc-self đã tạo.
3. `clone-self eval` hiển thị báo cáo Markdown/JSON đúng cho ít nhất 3 golden cases ở cả hai chế độ: rule-only (mục 5.3) và mock judge.
4. Hồ sơ `Duc-self` v0 có đủ các file theo mục 5.2, chỉ dựa trên 4 nguồn đã nêu, ghi rõ nguồn, độ tin cậy, giới hạn, open questions; không có claim bịa.
5. Không có dữ liệu cá nhân, secret hay raw source nào bị commit; `git status` sạch sau khi hoàn tất.
6. README có phần Clone-Self; `VERSION`, `crates/clone-self/Cargo.toml` và `CHANGELOG.md` được cập nhật; `package.json`/`SKILL.md` upstream không bị bump; thay đổi được commit và push lên fork.
7. Upstream Distilly vẫn dùng được như trước (không đổi hành vi của `owner`, `colleague`, `relationship`, `celebrity`; `node bin/distilly.mjs --check-package` pass).

## 8. Rủi ro và cách xử lý

| Rủi ro | Cách xử lý |
|---|---|
| Hồ sơ Duc-self v0 thiên về brand CaloTrack, không phải con người Duc | Ghi rõ scope/giới hạn; open questions; bổ sung nguồn cá nhân sau |
| LLM judge chấm không ổn định hoặc bịa lý do | Judge không tự tính điểm tổng; validate schema; evidence quote phải có trong bài; test mock; cho phép judge off |
| Lộ dữ liệu cá nhân vì fork public | `clones/` gitignored; không commit raw source; quét secret; chỉ commit fixture tổng hợp |
| Xung đột merge với upstream | Không sửa lõi Python; thay đổi root chỉ ở mức route docs; giữ commit nhỏ |
| Rubric quá phụ thuộc một vài từ khoá | Rule chỉ là tín hiệu; tiêu chí ngữ nghĩa do judge hoặc người đọc xem; golden cases để hiệu chỉnh |

## 9. Việc còn lại sau v1

- `clone-self export --share` để xuất bản tóm tắt công khai đã lọc dữ liệu riêng tư.
- Thêm nguồn chat/ghi chú có consent và parser tương ứng.
- So sánh nhiều judge / self-consistency; lưu lịch sử đánh giá.
- Cập nhật hồ sơ theo correction của Duc và tự động kiểm tra lại golden cases.
- Nghiên cứu thêm multi-perspective review (từ forge/nuwa) như chế độ tùy chọn, không mặc định.
