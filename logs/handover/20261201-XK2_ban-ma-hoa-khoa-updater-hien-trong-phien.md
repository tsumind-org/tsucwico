# PHIẾU XOAY KHOÁ - khoá updater Tauri (bản ĐÃ MÃ HOÁ hiện trong output phiên agent)

> Mẫu `SECURITY_BASELINE.md` 12.3. **KHÔNG ghi giá trị bí mật vào phiếu.** KHOÁ KÝ PHÁT HÀNH: agent KHÔNG tự xoay.

- **Mã phiếu**: 20261201-XK2
- **Trạng thái**: ĐÓNG (02/12/2026)
- **Người phát hiện**: phiên agent điều phối `tsumind-standards` (khảo sát MH1) - **Thời điểm**: 01/12/2026
- **Mức độ**: Thấp (chỉ lộ bản mã hoá; mật khẩu KHÔNG lộ)

## 1. Bí mật

| Tên biến / loại | Dịch vụ + phạm vi | Nơi lưu | Nơi dùng |
| --- | --- | --- | --- |
| Khoá bí mật updater Tauri (rsign, đã mã hoá bằng mật khẩu) | Ký `latest.json` cho mọi bản đã cài | `~/.tsudev-cwico/updater.key` (600) | Secret CI + khoá công khai nhúng trong app |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | như trên | `~/.tsudev-cwico/updater.key.password` (600) - CÙNG thư mục với khoá | Secret CI |

## 2. Lộ ở đâu, khi nào

- Phiên agent điều phối 01/12/2026: `noleak-inspect.py` hiểu nhầm dòng base64 của tệp khoá là tên khoá và in nguyên văn.
  Lộ: bản MÃ HOÁ. KHÔNG lộ: mật khẩu. Không có trong git/log repo.
- Rủi ro sẵn có: khoá và mật khẩu cùng thư mục (bẫy tsufiles XK1) - phiếu MH1 của repo xử lý.

## 3. Việc của chủ dự án

- [x] Quyết định GIỮ khoá (khuyến nghị: mật khẩu 43 ký tự chưa lộ; xoay khoá updater phá cập nhật bản đã cài) hoặc lập vòng khoá dự phòng như tsufiles UQ3
- [x] Chuyển mật khẩu ra khỏi thư mục khoá (trình quản lý mật khẩu / `~/.config/tsumind/tsucwico-khoa-updater.env`)
- [x] Ghi quyết định vào mục 4, đổi Trạng thái -> ĐÓNG

## 4. Kết quả

- 02/12/2026: GIỮ khoá (không xoay). Mật khẩu chuyển sang `~/.config/tsumind/tsucwico-updater.env` (600), bản cũ cạnh
  khoá đã `shred -u` sau khi ký thử bằng tệp mới đạt. Khoá mã hoá `age` (`updater.key.age`); ký qua
  `scripts/ky-updater.sh`. Chi tiết + phần còn lại (xoá bản rõ `updater.key` sau khi 👤 sao AGE_IDENTITY ngoại tuyến):
  phiếu MH1 mục 4.

## Quyết định (phiên điều phối, theo ủy quyền chủ dự án 01/12/2026)

- **GIỮ** khoá updater (khoá ký phát hành, `MUST NOT` xoay; chỉ bản đã mã hoá lộ, mật khẩu không lộ).
- Tách tệp mật khẩu khỏi thư mục khoá (tệp `KEY=VALUE` 600 ở `~/.config/tsumind/`, sửa script build đọc chỗ mới), hoặc chỉ giữ mật khẩu trong
  GitHub Secrets nếu bản phát hành ký ở CI. Làm cùng phiếu MH1 của repo. Xong thì đóng phiếu.
