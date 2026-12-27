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
  - id: reader_shaming
    label: "Xúc phạm người đọc"
    severity: critical
    patterns:
      - '(?i)\b(đồ lười|vô dụng)\b'
checks:
  min_words: 25
  max_avg_sentence_words: 28.0
  max_emoji: 3
  require_action_markers: ["thử", "gửi", "bắt đầu", "chọn"]
---

# Demo rubric

This synthetic rubric mirrors the shape of the Clone-Self content rubric:
four weighted criteria, deterministic hard-fail patterns, and structural checks.
The text below the frontmatter is for humans; the CLI reads only the frontmatter.
