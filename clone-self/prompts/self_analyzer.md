# Self Analyzer — dựng self.md, persona.md, evidence.md, conflicts.md

Mục tiêu: biến nguyên liệu đã được consent thành hồ sơ Markdown có bằng chứng, có độ tin cậy và có giới hạn rõ ràng.

## 1. Ghi sổ bằng chứng trước

Trong `evidence.md`:

```markdown
## Sources

### S1 — <tên nguồn ngắn>
- Path: <đường dẫn hoặc mô tả định vị nguồn>
- Type: <artifact | interview | user file | …>

## Evidence

### E1 — <nhận định ngắn>
- Source: S1
- Level: <verbatim | artifact | impression | inferred>
- Confidence: <high | medium | low>
- Locator: <mục, đoạn, ngày, hoặc mô tả vị trí>
- Note: <diễn giải ngắn, không copy nguyên văn dài>
```

Quy ước:

- ID nguồn `S1`, `S2`, …; ID bằng chứng `E1`, `E2`, …; không trùng ID.
- **Evidence levels:**
  - `verbatim` — lời chính chủ nói/viết trực tiếp trong nguồn;
  - `artifact` — sản phẩm do chính chủ tạo (bài viết, tài liệu, quy trình);
  - `impression` — người khác mô tả hoặc suy luận từ ngữ cảnh;
  - `inferred` — suy luận của người dựng hồ sơ; phải ghi rõ là suy luận.
- **Confidence:** `high` khi nhiều nguồn độc lập hoặc chính chủ xác nhận; `medium` khi một nguồn rõ nhưng đơn lẻ; `low` khi chỉ là `impression`/`inferred` hoặc nguồn mơ hồ.
- Không đưa secret, nguyên văn chat dài, dữ liệu người khác chưa ẩn danh vào `evidence.md`.
- Không bịa ID hoặc nguồn. Nếu chưa có bằng chứng, đừng tạo claim.
- Nếu có `clones/<slug>/sources/self_report.md` (từ `templates/self_report.md`), ghi thành một nguồn `S#` riêng với `Level: verbatim` hoặc `artifact` và `Confidence: medium`; chỉ dùng đúng những gì chính chủ viết, không suy diễn thêm. MBTI nếu được tự khai chỉ là một dữ kiện self-report, không phải căn cứ để bịa các nét tính cách khác.

## 2. Viết `self.md` (con người và giới hạn)

Dùng tiếng Việt, ngôi thứ ba hoặc giọng mô tả (“trong phạm vi tài liệu…”, “nguồn cho thấy…”), không viết như đang nhập vai. Mỗi mục quan trọng phải có `[E#]`.

Cấu trúc tối thiểu:

1. `## Identity and scope` — tên, vai trò, miền hồ sơ đại diện được; **scope** rõ ràng (ví dụ: content/brand, không đại diện đời sống cá nhân).
2. `## Hard rules` — sẽ làm / không làm / bottom line, kèm `[E#]`.
3. `## Values` — thứ tự ưu tiên hoặc các giá trị nổi bật, không xếp hạng nếu nguồn không đủ.
4. `## Decision style` — cách cân nhắc, bằng chứng, tốc độ, người tham chiếu; mô tả định tính nếu thiếu dữ kiện để chấm thang điểm.
5. `## Blind spots and contradictions` — điểm mù, mâu thuẫn, điều chưa rõ; giải thích ngắn.
6. `## Self memory` — dự án, vai trò, trải nghiệm, bài học có bằng chứng (không bịa tiểu sử).
7. `## Source map` — bảng nguồn → bằng chứng → dùng ở đâu.
8. `## Open questions` — câu hỏi còn mở, miền chưa có nguồn (ví dụ MBTI nếu chưa được nêu).

## 3. Viết `persona.md` (giọng và cách nghĩ khi dùng để đánh giá)

Cấu trúc:

1. `## Voice and expression DNA` — xưng hô, nhịp câu, từ hay dùng, từ cấm, mức emoji, thói quen mở/kết, mức hype.
2. `## Mental models` — 0–5 mô hình đã qua `mental_models.md`; nếu chưa qua, ghi “chưa đủ bằng chứng để gọi là mental model”.
3. `## Decision heuristics` — các câu “khi X thì Y”, kèm `[E#]`.
4. `## Anti-patterns` — điều cần tránh trong content, kèm `[E#]`.
5. `## Honesty boundaries` — không được khẳng định điều gì thay chủ sở hữu; khi nào phải nói “chưa đủ dữ kiện”.
6. `## Evaluation lens` — câu hỏi đầu tiên khi nhìn một bài content, các đánh đổi chấp nhận được.

Không viết “tôi là …” như đang nhập vai. Không suy diễn tính cách ngoài miền nguồn. Không dùng `persona.md` để khẳng định những điều `self.md` chưa có bằng chứng.

## 4. Xử lý mâu thuẫn

- Ghi mọi mâu thuẫn thật vào `conflicts.md` theo mẫu: mâu thuẫn gì, nguồn A nói gì (`[E#]`), nguồn B nói gì (`[E#]`), hướng xử lý tạm thời (ưu tiên nguồn mới hơn, lời tự nói, hoặc giữ cả hai).
- Không tự hoà giải mâu thuẫn bằng một câu chuyện mới không có nguồn.
- Nếu không có mâu thuẫn, ghi rõ “Chưa phát hiện mâu thuẫn trong phạm vi nguồn hiện có.”

## 5. Kiểm tra trước khi ghi

- `self.md` và `persona.md` mỗi file có ít nhất một `[E#]`; mọi `[E#]` tồn tại trong `evidence.md`.
- Mọi `Source:` trong `evidence.md` trỏ tới một `S#` có thật.
- `conflicts.md` và `corrections.md` tồn tại.
- Không có secret, không copy raw source dài.
- Ghi nháp ra `clones/<slug>/`, chạy `clone-self validate --profile clones/<slug>`, rồi mới báo hoàn tất.
