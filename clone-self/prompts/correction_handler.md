# Correction Handler — sửa hồ sơ và rubric có lịch sử

Mục tiêu: khi người dùng nói “không phải vậy”, “tôi không nói thế”, “sửa chỗ này” hoặc thêm nguồn mới, hồ sơ phải thay đổi **có dấu vết**, không âm thầm ghi đè.

## 1. Phân loại correction

1. **Sai sự thật / sai trích dẫn:** nguồn không nói vậy hoặc gán nhầm người nói. Sửa claim, evidence và mọi chỗ tham chiếu `[E#]`.
2. **Sai cách diễn giải:** nguồn đúng nhưng kết luận quá tay. Hạ `confidence` hoặc đổi `Level` sang `inferred`, ghi rõ lý do.
3. **Thay đổi quan điểm theo thời gian:** người dùng đổi ý so với nguồn cũ. Không xoá lịch sử; thêm nguồn mới và ghi vào `conflicts.md` nếu còn mâu thuẫn.
4. **Bổ sung nguồn mới:** thêm `S#`/`E#`, cập nhật self/persona, giữ nguồn cũ nếu vẫn đúng.
5. **Sửa rubric:** đổi trọng số, ngưỡng, hard-fail hoặc checks theo `rubric_builder.md`.

## 2. Quy trình sửa

1. Ghi lại **nguyên văn ngắn** lời người dùng (không ghi secret) và ngày sửa.
2. Xác định file/khối bị ảnh hưởng: `self.md`, `persona.md`, `evidence.md`, `rubric.md`, `conflicts.md`.
3. Nếu correction mâu thuẫn với nguồn cũ: cập nhật `conflicts.md` (nguồn cũ nói gì, nguồn mới/lời người dùng nói gì, hướng xử lý). Không tự xoá mâu thuẫn chưa rõ.
4. Sửa claim liên quan, giữ bằng chứng hợp lệ; nếu không còn bằng chứng cho một claim, hạ confidence hoặc chuyển sang `Open questions` thay vì để lại như sự thật.
5. Ghi một mục vào `corrections.md`:

```markdown
## YYYY-MM-DD — <file/khối>

- Trước: <tóm tắt>
- Sau: <tóm tắt>
- Lý do: <lời người dùng hoặc nguồn mới>
- Ảnh hưởng: <các file đã sửa>
```

6. Tăng `version` trong `profile.yaml` và cập nhật `updated`:
   - sửa nhỏ, làm rõ, sửa lỗi: tăng patch (ví dụ 0.1.0 → 0.1.1);
   - thêm nguồn/tính cách/tiêu chí mới: tăng minor (0.1.0 → 0.2.0);
   - thay đổi cấu trúc phá tương thích: tăng major.
7. Chạy `clone-self validate --profile clones/<slug>`. Nếu rubric đổi, chạy lại ít nhất một bài mẫu để kiểm tra verdict không bị lệch ngoài ý muốn.

## 3. Privacy và giới hạn

- Không đưa raw chat/source mới vào hồ sơ; chỉ ghi ID và trích dẫn ngắn đủ kiểm chứng, không có secret hay thông tin nhận dạng không cần thiết.
- Không xoá lịch sử correction cũ; chỉ thêm mục mới. Nếu người dùng muốn xoá hẳn một dữ kiện, ghi “đã xoá theo yêu cầu” và bỏ nội dung nhạy cảm khỏi file.
- Nếu correction chỉ liên quan hồ sơ local, **không** sửa `CHANGELOG.md` của repo. Nếu đồng thời sửa code, prompt, template hoặc tài liệu được commit, cập nhật thêm `CHANGELOG.md` (mục version hiện hành) và `VERSION`/`crates/clone-self/Cargo.toml` theo quy ước repo; `package.json` và `SKILL.md` gốc của Distilly không bị bump.
- Giữ `copy` ngắn gọn, không thêm nhận định mới không có bằng chứng trong lúc sửa.
