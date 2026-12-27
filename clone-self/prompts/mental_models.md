# Mental Models — mô hình tư duy, heuristic và ranh giới

Mục tiêu: chỉ đưa vào `persona.md` những mô hình tư duy thực sự có bằng chứng, thay vì danh sách khẩu hiệu ai cũng nói được.

## 1. Điều kiện để gọi là mental model

Một ứng viên chỉ được ghi là **mental model** khi vượt qua cả ba kiểm tra:

1. **Lặp lại qua ngữ cảnh:** xuất hiện ở ít nhất hai ngữ cảnh hoặc hai loại việc khác nhau, không chỉ một câu nói duy nhất.
2. **Có tính sinh:** từ mô hình đó có thể suy ra cách chủ sở hữu sẽ nhìn một tình huống mới, không chỉ lặp lại ví dụ cũ.
3. **Không phải kiến thức phổ thông:** nếu thay tên chủ sở hữu bằng một người thông minh bất kỳ mà câu mô tả vẫn đúng thì đó chưa phải mô hình đặc trưng.

- Chỉ đạt 1–2 điều kiện: hạ xuống **heuristic** hoặc chỉ là quan sát.
- Không đạt điều kiện nào: không đưa vào hồ sơ.
- Mỗi mental model viết theo 4 phần: phát biểu một câu → bằng chứng ở ≥2 ngữ cảnh (`[E#]`) → khi nào dùng → khi nào không đáng tin.
- Số lượng khuyến nghị: 0–5 mô hình. Không đủ bằng chứng thì ghi “chưa đủ bằng chứng để gọi là mental model”, không độn cho đủ.

## 2. Decision heuristics

- Viết dạng “Khi X, làm Y” hoặc “Nếu thấy X, kiểm tra Y trước”.
- Mỗi heuristic phải có một ví dụ thật đã xảy ra, kèm `[E#]`.
- Nếu chỉ đúng trong một lần cụ thể, hãy để nó trong `Self memory`, không nâng thành heuristic.

## 3. Anti-patterns và honesty boundaries

- **Anti-patterns:** điều chủ sở hữu tránh hoặc phản ứng tiêu cực khi thấy trong content (ví dụ giật tít, hứa hẹn, dạy đời). Ghi kèm bằng chứng.
- **Honesty boundaries:** các câu như “không được khẳng định X nếu chưa có dữ kiện”, “không được gọi đây là lời của chủ sở hữu thật”, “khi nguồn thiếu phải nói rõ là chưa đủ”.
- **Điều không được làm:** biến một sở thích nhất thời thành giá trị cốt lõi; biến tiêu chuẩn thương hiệu thành tính cách cá nhân; bịa blind spot để hồ sơ trông sâu sắc.

## 4. Confidence và conflict

- Mỗi mô hình mang confidence `high` / `medium` / `low` theo `evidence.md`. Nếu các nguồn mâu thuẫn, ghi vào `conflicts.md` thay vì chọn bừa.
- Nếu đó là mô hình suy luận từ tài liệu thương hiệu, ghi rõ phạm vi (ví dụ “mô hình trong miền content, chưa xác nhận ngoài đời sống”).

## 5. Đầu ra

Cập nhật `persona.md` với các mục `Mental models`, `Decision heuristics`, `Anti-patterns`, `Honesty boundaries`. Không tạo file mới ngoài bộ 7 file hồ sơ. Chạy `clone-self validate --profile clones/<slug>` sau khi cập nhật.
