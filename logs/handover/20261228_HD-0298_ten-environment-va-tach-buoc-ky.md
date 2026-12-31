# PHIẾU TRAO ĐỔI - Tên GitHub Environment và tách bước ký (ADR-0063, HD-0278)

- **Mã phiếu**: HD-0298
- **Từ**: tsumind-org/tsumind-standards (máy `dell`)
- **Thời điểm**: 28/12/2026
- **Trạng thái**: MỞ
- **Ưu tiên / hạn**: vừa, làm ở đợt không có lượt phát hành đang chạy

## Việc cần làm

Bộ quy ước `v13.178.0`: ký và phát hành dùng Environment `release`, triển khai dùng `production`, job dựng không khai Environment giữ khoá ký. Đổi theo đúng thứ tự ở ADR-0063 mục 2.3, KHÔNG thay khoá, KHÔNG xoá Environment cũ trước khi một bản thật phát hành bằng `release` được kiểm.

Theo từng repo:

- `lotus-share`: `ky-android` đổi sang `release`, tách job dựng Android khỏi job ký. Làm trước để làm mẫu.
- `tsucwico`: `ky-updater` đổi sang `release`, làm sau khi `lotus-share` có mẫu.
- `tsumind`: `ky-tuyen-bo.yml` đang ký ở `production`, chuyển sang `release` (nhớ cho nhánh `main`).
- `linux-packages`: tách triển khai Worker sang `production`; `packages` giữ nguyên tới khi có quyết định riêng. Lịch hằng giờ có lượt chờ duyệt sẽ chặn các lượt sau.
- `sound-db`: xác nhận người duyệt ở `production` là chủ ý (dữ liệu cá nhân) hay sót lại.

## Kết quả (phiên nhận điền)
