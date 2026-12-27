# Rubric Builder — rubric chấm content

Mục tiêu: tạo `rubric.md` hợp lệ, phản ánh hồ sơ và chấm được cả offline lẫn với semantic judge.

## 1. Frontmatter bắt buộc

```yaml
---
schema_version: 1
thresholds:
  pass: 80
  revise: 60
criteria:
  - id: voice
    label: "Giọng & cách diễn đạt"
    max: 25
  - id: values
    label: "Giá trị & ranh giới"
    max: 25
  - id: thinking
    label: "Cách nghĩ & chất lượng lập luận"
    max: 30
  - id: impact
    label: "Tác động & hành động"
    max: 20
hard_fails:
  - id: guaranteed_result
    label: "Hứa kết quả chắc chắn / bịa số liệu"
    severity: critical
    patterns:
      - '(?i)\bđảm bảo\b'
      - '(?i)\b100\s*%\b'
  - id: clickbait
    label: "Giật tít rẻ"
    severity: warning
    patterns:
      - '(?i)\b(sốc|bí mật|kinh hoàng)\b'
  - id: lecturing_tone
    label: "Giọng dạy đời, phán xét"
    severity: warning
    patterns: []
checks:
  min_words: 30
  max_avg_sentence_words: 26.0
  max_emoji: 2
  require_action_markers: ["thử", "gửi", "bắt đầu", "chọn"]
---
```

Quy tắc schema:

- `schema_version: 1`; `thresholds.pass > thresholds.revise`, cả hai trong 1..=100.
- `criteria`: ID dạng `^[a-z][a-z0-9_]*$`, không trùng, mỗi `max > 0`, **tổng `max` đúng bằng 100**.
- `hard_fails`: ID cùng quy tắc, không trùng; `severity` chỉ là `critical` hoặc `warning`; `label` không rỗng; `patterns` là danh sách regex hợp lệ (có thể rỗng nếu muốn judge tự bắt lỗi ngữ nghĩa).
- `checks` (tuỳ chọn): `min_words > 0`; `max_avg_sentence_words > 0`; `max_emoji >= 0`; `require_action_markers` là danh sách cụm từ không rỗng.

## 2. Cách chọn tiêu chí, trọng số

- Bốn tiêu chí mặc định: `voice` 25, `values` 25, `thinking` 30, `impact` 20. Chỉ đổi khi người dùng yêu cầu hoặc hồ sơ có lý do rõ; nếu đổi, tổng vẫn phải 100.
- Mỗi tiêu chí phải diễn đạt được bằng bằng chứng trong content. Tránh tiêu chí không thể quan sát hoặc trùng nghĩa.
- Phần Markdown sau frontmatter giải thích cho người đọc: ý nghĩa từng tiêu chí, hard-fail nào chặn `PASS`, ghi chú rằng rule chỉ là tín hiệu.

## 3. Hard-fail và checks

- `critical` dùng cho lỗi nghiêm trọng (bịa số, hứa kết quả chắc chắn, xúc phạm người đọc, nội dung trái giá trị cốt lõi).
- `warning` dùng cho lỗi cần sửa nhưng không phá vỡ hoàn toàn (giật tít, dạy đời, thiếu hành động).
- Pattern regex nên hẹp để tránh bắt oan; pattern rỗng hợp lệ cho lỗi ngữ nghĩa mà judge sẽ đánh giá. Không đưa secret hay dữ liệu cá nhân vào pattern/comment.
- Checks cấu trúc: `min_words`, `max_avg_sentence_words`, `max_emoji`, `require_action_markers`. Đây là cảnh báo (`rule_*`), không thay thế phán đoán ngữ nghĩa.

## 4. Verdict cần ghi rõ trong phần giải thích

- **Offline (`--judge off`):** finding `critical` → `REJECT`; chỉ có `warning` → `REVISE`; không có finding → `NEEDS_JUDGE`; `score = null`. Không bao giờ tự cho điểm ngữ nghĩa khi chưa có judge.
- **Có judge:** `critical` hoặc tổng < `revise` → `REJECT`; tổng < `pass` hoặc có `warning` → `REVISE`; còn lại `PASS`. Tổng do Rust tính lại từ trọng số, không tin tổng do model trả về.

## 5. Đầu ra và kiểm tra

- Ghi `rubric.md` vào `clones/<slug>/rubric.md`.
- Chạy `clone-self validate --profile clones/<slug>`; nếu lỗi regex, trọng số hay ngưỡng, sửa rubric thay vì bỏ qua cảnh báo.
- Nếu rubric thay đổi cách chấm, ghi một dòng vào `corrections.md` (ngày, lý do, before → after).
