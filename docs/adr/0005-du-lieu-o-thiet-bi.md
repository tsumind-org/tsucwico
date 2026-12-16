# ADR-0005 - Dữ liệu ở thiết bị: gỡ Pro và đăng nhập, khai đường mạng

- **Trạng thái**: chấp nhận, 16/12/2026
- **Căn cứ**: bộ quy ước ADR-0008, ADR-0030, ADR-0038; phiếu HD-0100, NB1R, HD-0227
- **Thay**: phần Pro và đăng nhập tuỳ chọn của ADR-0002

## Quyết định

1. Gỡ hẳn TsuMIND Pro và đăng nhập TsuMIND khỏi app. Chưa ai mua Pro nên không di trú quyền lợi.
2. Mỗi lần mở, app xoá refresh token trong Windows Credential Manager và `account.json` mà bản cũ để lại
   (`app/src-tauri/src/legacy_cleanup.rs`). Không đọc giá trị, không gọi mạng để thu hồi.
3. Đường mạng của sản phẩm khai trong `network-egress.json`: E1 kiểm phiên bản (`versions.json` đã ký, `latest.json`)
   và E2 tải gói đã ký. Không còn đường nào khác.
4. Mọi lối ra trình duyệt qua modal xác nhận và lệnh Rust `mo_ngoai`, danh sách trắng ghim ở
   `cwico_core::external` (`https`, `tsumind.com` và tên miền con).
5. Góp tiền tự nguyện chỉ qua nút "Đồng hành" ở Giới thiệu, dẫn tới `tsumind.com/ung-ho?app=tsucwico`.

## Kết nối của WebView2

Cửa sổ app chạy trên WebView2 Evergreen Runtime, bật các cờ tắt mạng nền theo ADR-0008 mục 2.7
(`additionalBrowserArgs` trong `tauri.conf.json`), CSP `connect-src` chỉ `'self'` và IPC. Số đo tham chiếu của hệ
(03/12/2026, tsuguard ADR-0014): tiến trình `msedgewebview2.exe` giữ một kết nối TCP tới Microsoft khi WebView2 đang
sống và không cờ nào tắt được. App không có khay, nên kết nối đó chỉ có khi cửa sổ mở. CLI không dùng WebView2.

**Chưa đo trên chính TsuCwico.** Việc đo (`Get-NetTCPConnection` theo tiến trình) làm cùng lượt kiểm trên Windows
trước khi phát hành.

## Hệ quả

- Bản cài lại về phiên bản cũ sẽ ở trạng thái chưa đăng nhập.
- `426`/`403 untrusted_client` chỉ còn có thể tới từ yêu cầu tải bản kê phiên bản; cổng cập nhật giữ nguyên.
