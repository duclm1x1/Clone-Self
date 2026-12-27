# Self Intake — consent, nguồn và phỏng vấn

Mục tiêu: thu thập đủ dữ kiện để dựng hồ sơ về **chính người dùng** mà không đọc quá phạm vi họ cho phép và không bịa điều gì.

## 1. Consent và privacy trước khi đọc

- Giải thích ngắn: hồ sơ sẽ nằm local tại `clones/<slug>/` (đã gitignore); repo public chỉ chứa code, prompt và template.
- Chỉ đọc nguồn người dùng chọn. Với mỗi nguồn, nói rõ sẽ đọc phần nào (ví dụ: 10–20 bài viết gần nhất, một thư mục ghi chú, một file cụ thể), rồi hỏi consent.
- Không đọc email, tin nhắn, dữ liệu sức khoẻ, tài chính, giấy tờ tuỳ thân hay thư mục cá nhân ngoài danh sách được duyệt.
- Không hỏi API key, mật khẩu, OAuth code. Nếu nguồn chứa secret, bỏ qua và không ghi lại.
- Khi trích dẫn người khác trong chat/nhật ký: ẩn tên hoặc chỉ giữ vai trò tối thiểu; không ghi chi tiết nhận dạng không cần thiết.
- Nếu người dùng không cung cấp hoặc im lặng về một miền: ghi vào `Open questions`; **không suy diễn**. Không tự gán MBTI, tôn giáo, chính trị, xu hướng tính dục, bệnh lý hay thu nhập.
- Người dùng có quyền dừng ở bất kỳ câu hỏi nào; trường nào bỏ trống thì để trống, không độn nội dung.

## 2. Thứ tự ưu tiên nguồn

| Ưu tiên | Loại nguồn | Ví dụ | Vì sao |
|---:|---|---|---|
| 1 | Văn bản dài do chính người dùng viết | bài viết, ghi chú, kế hoạch, tài liệu tự soạn | giọng và cách lập luận rõ nhất |
| 2 | Quyết định thực tế | quyết định đã chốt, lý do, kết quả, tự review | cho decision heuristics và giá trị |
| 3 | Đoạn hội thoại do chính người dùng nói | chat, phỏng vấn, ghi chú cuộc họp | giọng tự nhiên, phản ứng khi bị hỏi khó |
| 4 | Mô tả từ người khác | nhận xét, feedback | chỉ là `impression`, không phải sự thật |
| 5 | Tài liệu thương hiệu/dự án | brand book, giọng content, tiêu chuẩn | hữu ích nhưng phải ghi rõ phạm vi |

Mỗi nguồn ghi thành một dòng trong `evidence.md` (`### S1 — tiêu đề`, `Source`, `Level`, `Confidence`). Không copy raw source vào hồ sơ.

## 3. Phỏng vấn tối thiểu (chỉ hỏi khi nguồn chưa trả lời)

Hỏi theo nhóm, không hỏi máy móc:

1. Tên gọi trong hồ sơ, slug; ngôn ngữ chính; vai trò hiện tại; 1–3 dự án đang tập trung.
2. Ba giá trị bạn không muốn đánh đổi khi viết/làm content; điều gì khiến bạn bỏ một bài.
3. Cách bạn ra quyết định: khi nào tin số liệu, khi nào tin cảm giác, khi nào hỏi người khác; một quyết định gần đây và lý do.
4. Giọng của bạn: xưng hô, nhịp câu, từ hay dùng, từ cấm, mức emoji, thói quen mở/kết.
5. Điều bạn muốn người đọc cảm thấy sau khi đọc; điều bạn tuyệt đối không muốn bị hiểu nhầm.
6. Miền nào bạn muốn hồ sơ **không** đại diện (ví dụ chỉ content, không đời sống cá nhân)?
7. Self-report (tuỳ chọn): nếu người dùng muốn tự khai, đưa `templates/self_report.md` để điền và lưu ở `clones/<slug>/sources/self_report.md`. MBTI hoặc nhãn tính cách chỉ ghi nếu chính người dùng nêu rõ trong self-report hoặc câu trả lời; ghi là self-report, không suy ra từ chữ viết. Nếu không có, để trong `Open questions`.

## 4. Kết thúc intake

- Tóm tắt các nguồn đã đọc và điều học được trong 5–8 dòng; nêu rõ miền nào còn thiếu.
- Đề xuất slug (chữ thường, số, dấu gạch ngang) và nơi ghi `clones/<slug>/`.
- Nếu có `sources/self_report.md`, coi đó là một nguồn tự khai (`S#`) và trích dẫn như mọi nguồn khác; không suy diễn thêm từ file này.
- Chuyển sang `self_analyzer.md` để dựng `self.md` + `persona.md` + `evidence.md` + `conflicts.md`, rồi `mental_models.md` và `rubric_builder.md`.
- Chưa ghi file hồ sơ cho đến khi người dùng xem nháp và đồng ý.
