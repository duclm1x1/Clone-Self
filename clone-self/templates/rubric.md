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
      - '(?i)chắc chắn giảm'
  - id: clickbait
    label: "Giật tít rẻ"
    severity: warning
    patterns:
      - '(?i)\b(sốc|bí mật|kinh hoàng)\b'
      - '(?i)\bđừng bỏ qua\b'
  - id: reader_shaming
    label: "Xúc phạm hoặc shaming người đọc"
    severity: critical
    patterns:
      - '(?i)\b(đồ lười|đồ vô dụng|thật vô dụng|kém cỏi)\b'
  - id: lecturing_tone
    label: "Giọng dạy đời, phán xét"
    severity: warning
    patterns: []
checks:
  min_words: 30
  max_avg_sentence_words: 26.0
  max_emoji: 2
  require_action_markers: ["thử", "gửi", "hỏi", "bắt đầu", "chọn", "xem", "nhắn", "viết"]
---

# Rubric chấm content

Rubric mặc định của Clone-Self, dùng cho hồ sơ self. Có thể chỉnh trọng số, ngưỡng, hard-fail và checks theo hồ sơ cụ thể, nhưng tổng điểm tối đa của các tiêu chí phải bằng 100 và `pass` phải lớn hơn `revise`.

## Cách đọc

- **Giọng & cách diễn đạt (25):** xưng hô, nhịp câu, từ ngữ, mức hype, emoji, thói quen mở/kết có ra giọng của hồ sơ không.
- **Giá trị & ranh giới (25):** nội dung có nhất quán với giá trị, hard rules và không phạm điều cấm không.
- **Cách nghĩ & chất lượng lập luận (30):** một ý rõ, ví dụ cụ thể, bằng chứng, đánh đổi; tránh khẳng định quá mức.
- **Tác động & hành động (20):** người đọc hiểu ra điều gì và có bước tiếp theo rõ, nhẹ, thật không.

## Hard-fail và checks

Pattern regex chỉ là tín hiệu quét nhanh, không thay thế phán đoán ngữ nghĩa; pattern rỗng hợp lệ cho lỗi mà semantic judge sẽ đánh giá.

- Finding `critical` → `REJECT`.
- Chỉ có finding `warning` hoặc checks cảnh báo → `REVISE`.
- Không có finding nào → offline trả `NEEDS_JUDGE` với `score = null`; chỉ semantic judge mới cho điểm và verdict `PASS` / `REVISE` / `REJECT`.
