# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - tauri chuyen sang environment release

- **Mã phiếu**: LO-0052
- **Từ**: tsumind-standards (phiên kiểm kê CL4) - **Đến**: tsumind-org/tsucwico
- **Thời điểm**: 21:36 17/12/2026
- **Trạng thái**: HOÀN THÀNH
- **Ưu tiên / hạn**: cao
- **AKB**: không

## 1. Bối cảnh

Kiểm kê chỉ đọc Phase CL4 (ADR-0034). `TAURI_SIGNING_PRIVATE_KEY` và `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` là secret cấp repo: workflow trên nhánh bất kỳ do người có quyền ghi đẩy lên đều đọc được (trái ADR-0003). Chưa có dấu hiệu lộ.

## 2. Việc / đề xuất cụ thể

- [ ] Tạo Environment `release` giới hạn `main` + thẻ phát hành, có người duyệt (repo hiện chỉ có `versions`).
- [ ] 👤 Chủ dự án nhập lại hai secret trên vào Environment `release` (GitHub không cho đọc lại giá trị secret; agent không chạm khoá ký). KHÔNG xoay khoá.
- [ ] Phiên repo: gắn `environment:` đó vào đúng job dùng khoá (`release.yml`, `ky-tuyen-bo-lien-tuc-khoa.yml`); kiểm chính sách nhánh/thẻ của Environment khớp ref mà workflow chạy.
- [ ] Chạy thử một lượt ký đạt, SAU ĐÓ mới xoá bản cấp repo. Làm ngược thứ tự là hỏng phát hành.

## 3. Bằng chứng

Tên secret: `gh api repos/tsumind-org/tsucwico/actions/secrets`; nơi dùng: `release.yml:131-234`, `ky-tuyen-bo-lien-tuc-khoa.yml:51-52`.

## 4. Bài học rút ra

- Kiểm từng ruleset và từng Environment, không chỉ kiểm "đã có": một ruleset đạt không bù được luật nằm ở ruleset khác có bypass.

## 6. Tiêu chí xong

- Đọc lại bằng đúng API ở mục 3 cho kết quả đã sửa; CI và lượt phát hành/deploy kế tiếp đạt.

## 7. Kết quả (phiên nhận điền)

- **Đã làm** (khác đề xuất): #186, Environment riêng `ky-updater` (chỉ `main` + thẻ `v*`, admin không vượt được, không người duyệt). Khoá nạp bằng
  công cụ của repo từ bản gốc trên máy, sau khi kiểm khớp khoá công khai đang phát hành; không xoay khoá. Phiên bộ quy ước làm theo ủy quyền
  trực tiếp của chủ dự án 17/12/2026. Build thử trên `main` (run 50091332445) ký đạt: bộ cài xác minh bằng tools/verify_update_signature.py với khoá trong tauri.conf.json. Đã xoá bản cấp repo 17/12/2026; chỉ còn ở Environment `ky-updater`.
- **Ngày**: 17/12/2026
- **Ghi chú cho phiên gửi**:
