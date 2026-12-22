# PHIẾU XOAY KHOÁ - Khoá updater Tsu Cwico đã đi qua Zalo

> Mẫu theo `SECURITY_BASELINE.md` mục 12.3. KHÔNG ghi giá trị bí mật, kể cả một phần, vào phiếu này.

- **Mã phiếu**: 20261222-XK3
- **Trạng thái**: MỞ
- **Người phát hiện**: phiên agent repo `qlld` (quét điện thoại M32 qua adb, chủ dự án ủy quyền quét + xoá) - **Thời điểm**: 22/12/2026 tối
- **Mức độ**: Cao (khoá ký updater + tệp mật khẩu của nó - agent KHÔNG BAO GIỜ tự xoay)

## 1. Bí mật

Gói `tsudev-cwico-updater-20261104.zip` (2.787 byte, 6 tệp) gồm `updater.key`, `updater.key.password`, `updater.key.pub` (thư mục
`tsudev-cwico-updater-20261104/`). Agent chỉ liệt kê TÊN tệp trong zip, không giải nén, không đọc.

## 2. Lộ ở đâu, khi nào

- Tệp nằm trong thư mục tệp nhận/gửi của **Zalo** trên điện thoại M32 (`Android/data/com.zing.zalo/files/zalo/file_resource/<id>/`),
  ngày 04/11/2026 ⇒ đã đi qua máy chủ Zalo, nằm trong lịch sử chat và mọi thiết bị đăng nhập cùng tài khoản Zalo. Khoá riêng đi kèm
  mật khẩu ⇒ lớp mật khẩu không còn tác dụng. Coi như ĐÃ LỘ.
- Phiếu `20261201-XK2` (đã đóng) chỉ nói bản mã hoá hiện trong phiên, không nói vụ Zalo này.
- 22/12/2026: agent đã xoá bản trên điện thoại (`adb rm`), bản chép tạm để nhận diện đã `shred`. Bản trên máy chủ Zalo và máy khác: chưa.

## 3. Việc của chủ dự án

- [ ] So `updater.key.pub` trong gói (nếu còn bản ở nơi khác) với khoá công khai đang nhúng trong app (`tauri.conf.json`/bản kê
      updater): trùng ⇒ khoá đang dùng đã lộ
- [ ] Nếu trùng: quyết phương án xoay khoá updater. Đổi khoá = bản đã cài KHÔNG kiểm được bản mới ký khoá mới ⇒ cần một bản chuyển
      tiếp (ký khoá cũ, nhúng khoá công khai mới) trước khi bỏ khoá cũ; trong lúc chờ, giám sát Release xem có bản lạ
- [x] Xoá tin nhắn/tệp trong Zalo ở mọi phía (thu hồi nếu còn được), trên mọi máy đăng nhập Zalo (Zalo PC: `Documents\Zalo Received Files`)
- [ ] Ghi kết quả vào mục 4, đổi Trạng thái -> ĐÓNG

## 4. Kết quả

- 22/12/2026 - phiếu mở; bản trên điện thoại M32 đã xoá - phiên `qlld`
- 22/12/2026 (khuya) - chủ dự án báo đã xoá mọi tệp trong Zalo; agent quét lại M32 (tên, nội dung, thùng rác, thư mục Zalo): sạch.
  Agent KHÔNG kiểm được bản trên máy chủ Zalo/máy khác. Việc xoá khỏi Zalo coi như xong; bí mật vẫn coi là ĐÃ LỘ ⇒ phiếu chờ xoay.

## Bài học rút ra

Không gửi khoá ký/khoá updater qua ứng dụng nhắn tin; chuyển bằng bản `age -p` qua kênh riêng, mật khẩu gửi kênh khác.
