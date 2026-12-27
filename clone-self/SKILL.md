---
name: clone-self
description: "Build, update, validate, and use an evidence-grounded self profile and rubric such as Duc-self: self-distill, update the profile, evaluate content against it, and export a share-safe bundle."
argument-hint: "[create|update|rubric|eval|share] [profile-dir]"
version: "0.4.1"
user-invocable: true
allowed-tools: Read, Write, Edit, Bash
---

# Clone-Self

Skill này tạo và dùng một **hồ sơ về chính chủ sở hữu** (self), rồi dùng hồ sơ đó để đánh giá content. Nó không nhập vai chủ sở hữu, không giả làm người thật và không thay chủ sở hữu quyết định.

- **Ngôn ngữ:** trả lời bằng ngôn ngữ của người dùng; thuật ngữ schema giữ nguyên tiếng Anh (`evidence`, `confidence`, `rubric`, `hard_fail`, …).
- **Skill root:** trước khi đọc prompt hay chạy lệnh, xác định thư mục chứa `SKILL.md` này. Trong tài liệu dưới đây, `{clone_self_skill_root}` là thư mục đó. Không đoán đường dẫn nếu host không cung cấp.
- **CLI:** crate Rust nằm ở `crates/clone-self/` của repo Clone-Self, binary tên `clone-self`. Chạy từ repo root: `cargo run --manifest-path crates/clone-self/Cargo.toml -- <lệnh>` hoặc dùng binary đã build.
- **Hồ sơ local:** đặt dưới `clones/<slug>/` (thư mục `clones/` đã được gitignore) hoặc đường dẫn người dùng chỉ định. Không đặt hồ sơ cá nhân trong `clone-self/`, `skills/` hay bất kỳ thư mục được commit công khai.

## Route theo yêu cầu

| Người dùng nói | Đọc prompt | Kết quả |
|---|---|---|
| “tạo hồ sơ”, “self-distill tôi”, “clone-self cho tôi”, “làm Duc-self” | `prompts/self_intake.md` → `prompts/self_analyzer.md` → `prompts/mental_models.md` → `prompts/rubric_builder.md` | Bộ 7 file hồ sơ hợp lệ trong `clones/<slug>/` |
| “cập nhật hồ sơ”, “tôi không nói vậy”, “sửa chỗ này”, “thêm nguồn” | `prompts/correction_handler.md` (và prompt phân tích liên quan) | Hồ sơ mới version cao hơn, có log correction/conflict |
| “làm rubric”, “sửa rubric”, “đổi trọng số” | `prompts/rubric_builder.md` | `rubric.md` hợp lệ, tổng điểm tối đa 100 |
| “chấm bài này”, “đánh giá content”, “bài này có giống tôi không” | Quy trình **Chấm content** bên dưới | Báo cáo Markdown/JSON có lý do và bằng chứng |
| “chia sẻ hồ sơ”, “export bản công khai” | Quy trình **Share** bên dưới | Thư mục chỉ có `README.md`, `profile.yaml`, `rubric.md` |
| “validate hồ sơ” | Chạy `clone-self validate` | Lỗi cụ thể hoặc `OK` |

## Quy tắc chung

1. **Privacy và consent:** chỉ đọc nguồn người dùng đã chọn; không đọc thêm email, chat, tài chính, sức khoẻ hay thư mục cá nhân ngoài phạm vi được phép. Không ghi API key, token, mật khẩu, số giấy tờ, địa chỉ nhà hay dữ liệu bên thứ ba vào hồ sơ. Không đưa raw source vào repo public; hồ sơ local nằm trong `clones/` đã ignore.
2. **Bằng chứng trước:** mỗi nhận định về con người, giọng nói hoặc giá trị phải trỏ được về `[E#]` trong `evidence.md`. Không bịa tính cách, MBTI, trải nghiệm hoặc trích dẫn. Nếu nguồn im lặng, ghi vào `Open questions`.
3. **Không copy nội dung bên thứ ba:** prompt và hồ sơ là nội dung gốc; không dán nguyên văn tài liệu nguồn dài vào hồ sơ.
4. **Không dùng anti-distill độc hại:** không tạo trap, decoy, poison hay dữ liệu đầu độc. Chỉ dùng nguyên tắc bảo vệ dữ liệu: tách bản riêng tư khỏi bản chia sẻ.
5. **Validate trước khi báo xong:** sau khi tạo/sửa hồ sơ, chạy:
   ```bash
   clone-self validate --profile clones/<slug>
   ```
   hoặc `cargo run --manifest-path crates/clone-self/Cargo.toml -- validate --profile clones/<slug>`.
6. **Không tự bịa điểm:** khi không chạy được CLI, có thể theo rubric để nhận xét thủ công nhưng phải ghi rõ `manual mode — no CLI score`; không suy ra điểm số hoặc verdict thay CLI.

## Tạo hồ sơ mới

1. Đọc `{clone_self_skill_root}/prompts/self_intake.md`; thực hiện bước discover nguồn và hỏi consent trước khi đọc.
2. Tuỳ chọn: đưa `{clone_self_skill_root}/templates/self_report.md` cho người dùng điền nếu họ muốn tự khai giá trị/giọng/MBTI. Lưu bản đã điền ở `clones/<slug>/sources/self_report.md` (không bắt buộc, không phải một trong 7 file hồ sơ); nếu dùng thì ghi thành nguồn `S#` trong `evidence.md`. Không suy diễn MBTI từ chữ viết.
3. Đọc `{clone_self_skill_root}/prompts/self_analyzer.md`; tạo nháp `profile.yaml`, `self.md`, `persona.md`, `evidence.md`, `conflicts.md`, `corrections.md` cùng `rubric.md` theo bước 5.
4. Đọc `{clone_self_skill_root}/prompts/mental_models.md`; chỉ giữ mental model đạt kiểm tra; ghi honesty boundaries.
5. Đọc `{clone_self_skill_root}/prompts/rubric_builder.md`; tạo `rubric.md` (mặc định 25/25/30/20; pass 80, revise 60).
6. Hiển thị toàn bộ nháp cho người dùng, áp dụng correction, rồi mới ghi vào `clones/<slug>/` (7 file). Chạy `clone-self validate --profile clones/<slug>`.
7. Báo cáo: đường dẫn hồ sơ, số nguồn/bằng chứng, giới hạn đã biết, câu hỏi còn mở.

## Chấm content

1. Xác nhận đường dẫn hồ sơ và file content. Chạy `clone-self validate --profile <profile-dir>` trước.
2. **Offline (mặc định, không cần mạng):**
   ```bash
   clone-self eval <content.md> --profile <profile-dir> --judge off
   ```
   Ghi rõ: `REJECT` nếu có finding `critical`; `REVISE` nếu có finding `warning`; `NEEDS_JUDGE` nếu rule sạch nhưng chưa chấm ngữ nghĩa; `score = null` trong mọi trường hợp offline.
3. **Có semantic judge (tuỳ chọn):** cần `CLONE_SELF_JUDGE_BASE_URL`, `CLONE_SELF_JUDGE_MODEL`, có thể có `CLONE_SELF_JUDGE_API_KEY`, `CLONE_SELF_JUDGE_TIMEOUT_SECS` (mặc định 60), `CLONE_SELF_JUDGE_EXTRA_HEADERS` (JSON object header phụ; không được đặt `Authorization`, không in giá trị). Không hỏi hoặc in giá trị key; người dùng tự đặt biến môi trường. Chạy:
   ```bash
   clone-self eval <content.md> --profile <profile-dir> --judge llm
   ```
   Judge chỉ đề xuất điểm và bằng chứng; Rust tính lại tổng, kiểm tra quote có trong bài và áp verdict `PASS` / `REVISE` / `REJECT`. Nếu judge lỗi, CLI fallback sang rule-only và ghi `judge_error`; không tự bịa điểm.
4. Báo cáo phải có: verdict, tổng điểm (nếu có), bảng tiêu chí, hard-fail/cảnh báo, trích dẫn dòng, 3 việc nên sửa trước. Khi giải thích thêm, chỉ dựa trên báo cáo và rubric, không thêm claim không có bằng chứng.

## Share

Chỉ xuất bản chia sẻ khi người dùng yêu cầu rõ ràng:

```bash
clone-self export --profile <profile-dir> --share --output <thu-muc-moi-hoac-rong>
```

- Thư mục output phải chưa tồn tại hoặc đang rỗng; lệnh từ chối ghi đè.
- Output chỉ gồm `README.md`, `profile.yaml`, `rubric.md`; không gồm `self`, `persona`, `evidence`, `conflicts`, `corrections`, owner, source path hay secret.
- Trước khi gửi đi đâu, người dùng vẫn nên đọc lại `README.md` và `rubric.md`.
- Không copy thủ công các file riêng tư sang thư mục share.

## MCP

Repo Clone-Self chạy được MCP server local qua stdio:

```bash
clone-self mcp --profile clones/<slug>
```

Agent gọi `get_evaluation_lens` để nạp lăng kính đánh giá (không nhận tham số; `arguments` có thể bỏ trống hoặc `null`), rồi `evaluate_content` (`judge: "off" | "llm"`, `format: "markdown" | "json"`; key lạ bị từ chối). `format:"markdown"` trả 2 text item (Markdown rồi JSON report); `format:"json"` trả 1 JSON item; `structuredContent` luôn là JSON report. Hướng dẫn cấu hình OpenCode, Claude Desktop và Codex, cùng kiểm thử với agent thật, nằm trong `docs/MANUAL_SETUP_CLONE_SELF.md` của repo Clone-Self (mục 6; file này không nằm trong payload Skill `clone-self/` khi cài lẻ). Server chỉ local, không mở cổng mạng; không đưa hồ sơ cá nhân cho agent không tin cậy.

## Checklist trước khi báo xong

- [ ] Hồ sơ nằm trong `clones/<slug>/` hoặc đường dẫn người dùng chỉ định, không nằm trong thư mục commit công khai.
- [ ] `clone-self validate --profile <dir>` trả `OK`.
- [ ] `self.md` và `persona.md` có `[E#]`; `evidence.md` có Source/Level/Confidence hợp lệ.
- [ ] `conflicts.md` và `corrections.md` đã được cập nhật nếu có thay đổi.
- [ ] Nếu dùng `templates/self_report.md`: file nằm ở `clones/<slug>/sources/self_report.md`, không nằm trong 7 file gốc; MBTI chỉ ghi khi người dùng tự khai, không suy diễn.
- [ ] Không có secret, raw chat, dữ liệu cá nhân ngoài phạm vi trong file được ghi.
- [ ] Nếu sửa code/docs của repo: `VERSION` khớp `crates/clone-self/Cargo.toml`, `CHANGELOG.md` đã cập nhật, `package.json` và `SKILL.md` gốc của Distilly vẫn giữ version upstream.
