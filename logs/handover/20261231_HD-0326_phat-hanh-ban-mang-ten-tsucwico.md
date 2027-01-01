# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - phát hành bản mang tên Tsu Cwico

- **Mã phiếu**: HD-0326
- **Từ**: tsumind-standards (phiên điều phối trên `dell`) - **Đến**: tsucwico
- **Thời điểm**: 02:07 31/12/2026
- **Trạng thái**: MỞ
- **Ưu tiên / hạn**: vừa - trước 31/01/2027
- **AKB**: không

## 1. Bối cảnh

Bản mới nhất người dùng tải được vẫn là `tsudev-cwico-v26.11.10.2`; `v26.11.1901` còn ở dạng nháp từ 19/11/2026. Vì vậy `scoop-bucket` phải trỏ tới tên tệp cũ và đang dùng miễn trừ có hạn 31/01/2027
(`tsumind-org/scoop-bucket` #95). Từ 01/02/2027 cổng `check-ma-goi.py` chặn.

## 2. Việc cần làm

- [ ] Phát hành một bản mang tên `tsucwico` theo quy trình của repo (Environment ký do `nguyentrangtinhsu` duyệt tay), thay cho bản nháp cũ nếu bản nháp không còn dùng được.
- [ ] Báo lại phiên điều phối để đổi `bucket/tsucwico.json` sang tên mới và gỡ miễn trừ.

## 3. Bằng chứng

`bucket/tsucwico.json` dòng 8 và dòng 15 còn `tsudev-cwico`; `gh release list` ngày 31/12/2026.

## 4. Bài học rút ra

- Đổi tên sản phẩm chỉ xong khi có bản phát hành mang tên mới; bản nháp để lâu giữ tên cũ ở mọi kênh cài đặt.

## 6. Tiêu chí xong

- Bản mới nhất có tên tệp `tsucwico_*`; `scoop-bucket` đạt cổng khi không còn miễn trừ.

## 7. Tiến độ (01/01/2027, máy `dell`)

- Đã xong: phiên bản `26.12.3101` trên `main`, ghi chú phát hành tiếng Việt, CI kiểm mục CHANGELOG.
- Đã xong: khoá 2026B sinh qua kho khoá, máy `TSUMIND-DEV` mở được bản cất và ký thử đạt, secret đã vào Environment `ky-updater` (ADR-0006 bước 1).
- Đã xong: app ghim khoá mới và đọc `latest-2026b.json`, phiên bản nâng lên `27.1.0101` (ADR-0006 bước 2).
- Còn: gắn thẻ, 👤 duyệt Environment ký, thử nâng cấp trên Windows (`docs/RELEASING.md` mục 5), 👤 Publish. Bản nháp `v26.11.1901` không công bố.
