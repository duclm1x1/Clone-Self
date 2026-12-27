# Duc-self v0.1.0 — Real-judge calibration report

- Ngày chạy: 2026-12-27
- Hồ sơ: `clones/duc-self` v0.1.0 (local, không commit) — 4 tiêu chí `voice 25 / values 25 / thinking 30 / impact 20`, ngưỡng `pass 80`, `revise 60`.
- Judge: `deepseek-v4.1-flash` qua gateway OpenCode Go (OpenAI-compatible), gọi bằng `clone-self eval ... --judge llm` với `CLONE_SELF_JUDGE_EXTRA_HEADERS` (header định tuyến của gateway). Token và header chỉ tồn tại trong biến môi trường của tiến trình con, không ghi vào repo hay báo cáo.
- Chế độ đối chiếu: mỗi input chạy offline (`--judge off`) và sau đó chạy real judge (`--judge llm`, `temperature: 0`).
- Đầu vào thô: chỉ nằm trong `%TEMP%` khi chạy, không commit. Báo cáo chỉ giữ số liệu tổng hợp và diễn giải, không trích lại nội dung bài.

## Inputs

| Nhãn | Nguồn / mô tả | Số từ |
|---|---|---:|
| `real_good_1` | Bài Facebook hero 12:00, Thứ 2 — nhóm Problem recognition — trích từ tài liệu lịch nội dung 7 ngày đã duyệt của CaloTrack | 76 |
| `real_good_2` | Bài Facebook hero 12:00, Thứ 3 — nhóm Education — cùng tài liệu | 83 |
| `real_good_3` | Bài Facebook hero 12:00, Thứ 4 — nhóm Product proof — cùng tài liệu | 62 |
| `generic_negative` | Bài tổng hợp viết cho calibration: tiêu đề dạng danh sách bí quyết chung chung, văn phong khẩu hiệu, không có proof cụ thể, có tín hiệu hành động và không chứa cụm từ hard-fail rõ ràng của rule | 64 |

## Kết quả

| Input | Offline verdict | Offline findings | Judge verdict | Tổng | voice | values | thinking | impact | Findings sau khi hợp nhất |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| `real_good_1` | `NEEDS_JUDGE` | — | `PASS` | 83 | 23/25 | 24/25 | 21/30 | 15/20 | — |
| `real_good_2` | `NEEDS_JUDGE` | — | `PASS` | 87 | 23/25 | 24/25 | 23/30 | 17/20 | — |
| `real_good_3` | `NEEDS_JUDGE` | — | `REVISE` | 78 | 22/25 | 23/25 | 18/30 | 15/20 | — |
| `generic_negative` | `NEEDS_JUDGE` | — | `REJECT` | 22 | 7/25 | 8/25 | 4/30 | 3/20 | `guaranteed_result` (critical, judge), `clickbait` (warning, judge) |

Tất cả bốn lượt đều `mode = llm_judge`, `judge_error = null`, không có lỗi transport. Ba bài thật đều sạch rule (không hard-fail, không cảnh báo cấu trúc); bài generic cũng sạch rule vì không dùng cụm từ bị regex bắt.

## Nhận xét từ judge (diễn giải, không trích nội dung)

- **`real_good_1` — 83, PASS.** Giọng bình tĩnh, thực tế, câu ngắn, có chi tiết nghề; không shaming, dùng cách nói tiết chế thay vì khẳng định tuyệt đối. Điểm mất chủ yếu ở `thinking` (chưa có proof/demo cụ thể trước lợi ích, chưa nêu giới hạn sai số) và `impact` (CTA nghiêng về mời bình luận, chưa nối rõ bước tiếp theo trong Zalo).
- **`real_good_2` — 87, PASS.** Một ý rõ về việc thiếu thông tin để theo dõi, không quy cho sự thiếu kiên trì; có ví dụ cụ thể về việc đoán khẩu phần; reframe không shaming. Điểm mất tương tự: thiếu proof/demo và giới hạn của phép ước lượng.
- **`real_good_3` — 78, REVISE.** Một ý rõ và ví dụ món Việt cụ thể, nhưng bài mỏng hơn: thiếu proof/demo trước CTA, tiêu đề hơi mạnh so với phần thân, CTA nghiêng về mời bình luận hơn là hành động dùng thử. Đây là tín hiệu sửa cụ thể, không phải lỗi hệ thống.
- **`generic_negative` — 22, REJECT.** Văn phong khẩu hiệu, nhiều tính từ hoa mỹ; tiêu đề hứa một danh sách bí quyết nhưng bài không triển khai mục nào; thiếu proof, CTA chung chung. Judge còn phát hiện hai hard-fail ngữ nghĩa mà rule không bắt: `guaranteed_result` (lời hứa kết quả tốt đẹp không kèm giới hạn/bằng chứng) và `clickbait` (tiêu đề dạng danh sách giật gân).

## Quyết định hiệu chỉnh

**Giữ nguyên ngưỡng `pass 80` / `revise 60`, trọng số 25/25/30/20 và toàn bộ hard-fail/checks.**

Lý do:

1. Hai bài thật mạnh nhất đạt `PASS` (83, 87); bài thật mỏng hơn đạt `REVISE` cao (78) với lý do khớp rubric (thiếu proof, CTA chưa rõ). Giữ ngưỡng 80 bảo toàn khả năng phân biệt giữa “bài đã đủ” và “bài cần thêm proof”.
2. Bài generic negative đạt 22, thấp hơn ngưỡng `revise` 38 điểm, và bị judge bắt thêm 2 hard-fail ngữ nghĩa dù rule-only sạch. Khoảng cách 56 điểm giữa bài thật yếu nhất (78) và generic negative (22) cho thấy ngưỡng chưa cần nới.
3. Hạ `pass` xuống 78 sẽ biến `real_good_3` thành `PASS`, làm mất cảnh báo “thiếu proof/CTA” — đúng loại cảnh báo mà rubric muốn giữ.

Không thay đổi `clones/duc-self/rubric.md`, `profile.yaml` hay `conflicts.md` sau calibration. Hồ sơ local vẫn ở v0.1.0.

## Giới hạn

- Chỉ dùng **một** model judge (`deepseek-v4.1-flash`), một lần chạy, `temperature: 0`; chưa đo độ ổn định giữa các model hay giữa các lần chạy.
- Chỉ có **3 bài thật** từ cùng một lịch nội dung và **1 bài negative tổng hợp**; chưa có nhãn blind từ nhiều người biên tập.
- Điểm của judge là phán đoán ngữ nghĩa có neo bằng chứng, không phải chân lý; các ngưỡng nên được hiệu chỉnh lại khi có thêm bài thật, correction của chủ hồ sơ và thêm model judge.
- Không có dữ liệu MBTI hay đời sống cá nhân trong calibration này; phạm vi vẫn là content/brand.
