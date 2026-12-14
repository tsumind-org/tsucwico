# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - Gỡ khoá bản kê `tsu-versions-2026` khỏi mã ghim (HD-0198)

- **Mã phiếu**: HD-0198 (HD, tiếp HD-0029 và HD-0197)
- **Từ**: tsumind (website chính) - **Đến**: tsucwico
- **Thời điểm**: 11/12/2026
- **Trạng thái**: ĐÓNG (14/12/2026, chờ gộp PR)
- **Ưu tiên / hạn**: vừa - làm ở bản phát hành kế

## 1. Bối cảnh

Ngày 11/12/2026 máy chủ tsumind.com ĐÃ chuyển ký bản kê phiên bản sang `tsu-versions-2026b` và GỠ `tsu-versions-2026` khỏi JWKS `/.well-known/tsudev/versions-jwks.json` (khoá cũ nghi lộ, XK-0001; chủ dự án xác nhận chưa có người dùng thật). Bản kê nay chỉ ký bằng khoá mới. App ghim cả hai khoá vẫn chạy, nhưng khoá cũ không còn tác dụng hợp lệ và phải bị gỡ khỏi mã.

## 2. Việc / đề xuất cụ thể

- [ ] Gỡ `tsu-versions-2026` khỏi mã ghim (bảng khoá + `data/versions/jwks.json` hoặc fixture), chỉ giữ `tsu-versions-2026b`
- [ ] Test: bản kê ký bằng kid cũ bị TỪ CHỐI, kid mới được nhận; kid lạ bị từ chối
- [ ] Đưa vào bản phát hành kế (không cần phát hành riêng); đo JWKS production tải về khớp `x` đã ghim: `6WL-wocmhJK_ULIwy9UUcedAKT5jJZ3tEIliytVk4q0`

## 3. Bằng chứng

- `curl -s https://tsumind.com/.well-known/tsudev/versions-jwks.json | jq -r '.keys[].kid'` ra đúng `tsu-versions-2026b`; `versions.json.sig` mang kid mới. Deploy Render `dep-dce12qafngtc73bb3lp0`, tuyên bố liên tục khoá ký lại (run 48812646281), PR #592, #593 ở tsumind-org/tsumind.

## 4. Bài học rút ra

- Gỡ khoá nghi lộ khỏi mã ghim ngay sau khi máy chủ chuyển ký; để lại là để lại đường giả mạo bản kê nếu kẻ giữ khoá cũ chen được vào đường mạng.

## 5. Phương án và lý do

Không áp dụng (không xung đột).

## 6. Tiêu chí xong

- Mã ghim chỉ còn `tsu-versions-2026b`, test kid cũ bị từ chối đạt, ghi vào mục 7.

## 7. Kết quả (phiên nhận điền)

- **Đã làm**: nhánh `fix/hd-0198-go-khoa-ban-ke-cu` - `keys.rs` chỉ ghim `tsu-versions-2026b`, kid cũ vào `keys::RETIRED`;
  `data/versions/jwks.json` = JWKS production tải 14/12/2026 (so `cmp` trùng byte, `x` = `6WL-wocmhJK_ULIwy9UUcedAKT5jJZ3tEIliytVk4q0`);
  vector vàng mới `data/versions/versions-20261214.json(.sig)` (header `kid` = `tsu-versions-2026b`) được nhận; hai bản kê thật
  27/11 + 01/12 ký khoá cũ ⇒ `UnknownKey`; kid lạ ⇒ không có khoá; test chặn kid đã gỡ quay lại bảng/JWKS. `cargo test --workspace`
  đạt, clippy `-D warnings` đạt. CHANGELOG + ADR-0003 mục 3 sửa đổi. Vào bản phát hành kế (REL-TSU-1).
- **Ngày**: 14/12/2026
