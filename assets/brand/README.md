# assets/brand - nhận diện TsuCwico

Dây chuyền duy nhất: `node website/scripts/brand-assets.mjs` (CI chạy `--check`; lệch nguồn ⇒ đỏ). Chuẩn:
tsumind-standards `BRAND_ASSETS.md` mục 15, phiếu `logs/handover/20261120-LG1_*`.

| Nguồn / cấu hình | Sinh ra |
| --- | --- |
| `source/logo-cwico.png` + `brand.json` | website `website/public/` (favicon, PWA, `og-image.png`, `brand/logo-cwico-*`); icon desktop `app/` (Tauri, bộ cài) |
| như trên | **app** `ui/public/brand/`: `favicon.ico` + `favicon-32.png` (trùng byte website), `logo-cwico-256.png` (header, Giới thiệu, màn trống, cập nhật, lỗi) |
| `tsumind/tsumind-symbol-256.png` (biểu tượng TsuMIND, chép từ bộ quy ước `assets/brand/tsumind/dist/symbol`, BRAND_ASSETS mục 16) | website `brand/logo-tsumind-{48,96,144}.{avif,webp}` + **app** `ui/public/brand/logo-tsumind-96.png` - chỉ cho khối "nhà làm" (chân trang, "Một sản phẩm của") |

`tsumind/tsumind-symbol-256.png`, `tsumind/tsumind-wordmark*.png` ở thư mục này chỉ dùng cho đầu README/SECURITY/CONTRIBUTING (ECOSYSTEM_IDENTITY
mục 2.1). KHÔNG cắt tay hay chép PNG rời vào `ui/` hay `website/`.

Tệp xuất của app: nhật ký giao dịch (JSON) và bản sao lưu `.reg` không có phần hình ⇒ không áp dụng logo. Trang
"Đã đăng nhập" mà app trả cho trình duyệt (đăng nhập TsuMIND) nhúng favicon dạng data URI.
