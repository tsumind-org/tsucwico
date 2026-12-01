# Phiếu MH1 - Mã hoá dữ liệu bí mật lúc lưu trữ (tsucwico)

- **Từ**: phiên điều phối tsumind-standards, 01/12/2026 (chủ dự án ủy quyền phát phiếu)
- **Phiếu gốc**: `~/projects/tsudev-standards/tsudev-standards/logs/handover/20261201-MH1_ma-hoa-du-lieu-bi-mat-luc-luu-tru-toan-he.md` (nhóm A-D, quy trình 6 bước, điều cấm). Mẫu đã làm: tsufiles PR #165 / XK1.
- **Nhóm áp dụng**: A, C
- **Trạng thái**: ĐÓNG (02/12/2026)

## 1. Tài sản phát hiện (khảo sát CHỈ siêu dữ liệu 01/12/2026)

- A: `~/.tsudev-cwico/updater.key` - mật khẩu đặt cùng thư mục với khoá: tách tệp mật khẩu ra nơi khác (vd. `~/.config/tsumind/tsucwico-updater.env`, 600) hoặc mã hoá `age`.
- C: bản trên ổ E: `ubnd-app-khoa/...` thuộc ubnd-app (phiếu XK5 ở đó) - repo này chỉ xác nhận không dùng.
- Phiếu XK2 (`20261201-XK2_ban-ma-hoa-khoa-updater-hien-trong-phien.md`): chủ dự án quyết GIỮ khoá updater (khoá ký, không xoay).

## 2. Việc cần làm

1. Kiểm kê lại bằng `python3 ~/.claude/hooks/noleak-inspect.py <tệp>` (bản đã sửa #135) - KHÔNG đọc nội dung tệp bí mật.
2. Khoá ký phát hành (nhóm A): mã hoá lại bằng `age` với CÙNG khoá - **KHÔNG BAO GIỜ xoay khoá ký/updater**. Ký thử một tệp mẫu
   và kiểm chữ ký bằng khoá công khai TRƯỚC khi `shred -u` bản rõ. Mật khẩu không nằm cùng thư mục với khoá.
3. Tệp `.env`/token (nhóm B): đúng `KEY=VALUE`, quyền 600, thư mục 700, chỉ trên ổ Linux.
4. Sao lưu (nhóm C): chỉ `.age`; bản rõ đã có `.age` tương ứng (kiểm giải mã được) thì `shred -u`.
5. Dữ liệu người dùng (nhóm D): quyền 600, không bản rõ ngoài máy.
6. Cần `age`/`minisign`: máy chưa cài - chủ dự án chạy `sudo apt install age minisign` (đã ghi STATE điều phối).

## 3. Tiêu chí xong

- Không còn khoá/bí mật bản rõ ngoài chuẩn 12.2; mọi tệp RAW_TOKEN đã KEY=VALUE; ký thử đạt; ghi kết quả + ngày giờ vào mục 4.
- Phát hiện nguy cơ lộ mới: phiếu XK theo `.standards/docs/templates/XOAY_KHOA.md`, báo chủ dự án.

## 4. Kết quả (agent repo điền)

- 01/12/2026 (phiên tsucwico-5a), chỉ siêu dữ liệu: `~/.tsudev-cwico/` 700, mọi tệp 600, ổ Linux. `updater.key.password` đúng
  `KEY=VALUE` (`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, dài 43). `noleak-inspect` báo RAW_TOKEN cho `updater.key` (định dạng khoá
  cố định của `tauri signer`/minisign - không chuyển `KEY=VALUE` được), `updater.key.pub` (khoá công khai, đã nhúng app) và
  `README.md` (ghi chú) ⇒ HARD STOP 4(a): đã DỪNG, báo chủ dự án, không đọc/đổi.
- Bản phát hành ký ở CI (GitHub Secrets) ⇒ bản trên máy chỉ là dự phòng. **Chờ 👤**: `sudo apt install age minisign`; rồi
  phiên sau `age -p` mã hoá `updater.key` (CÙNG khoá, ký thử + kiểm bằng `.pub` trước khi `shred -u`), chuyển tệp mật khẩu
  sang `~/.config/tsumind/tsucwico-khoa-updater.env` (600). Không xoay khoá (XK2).

### 02/12/2026 - phiên tsucwico-INT1-3 (chủ dự án xác nhận trực tiếp + chỉ thị điều phối: GIỮ khoá, không xoay)

- `updater.key` coi là tệp do công cụ tự quản (Tauri signer cần đúng định dạng): không đọc, không `--to-env`, không xoay.
  README.md + `updater.key.pub` (công khai) để nguyên.
- Bước 1 ✅ mật khẩu: `~/.config/tsumind/tsucwico-updater.env` (600, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, `cmp` trùng
  byte bản cũ). Bản cũ `~/.tsudev-cwico/updater.key.password` đã `shred -u` SAU khi ký thử bằng tệp mới đạt.
- Bước 2 ✅ `~/.tsudev-cwico/updater.key.age` (600, nguyên tệp, `age -r $AGE_RECIPIENT` của `backup-age.env`).
- Bước 3 ✅ kiểm chứng: (a) giải mã thử vào thư mục tạm 700 (tmpfs) - sha256 KHỚP bản rõ, đã shred; (b)
  `scripts/ky-updater.sh --kiem` (giải mã tạm `mktemp -d` 700, `trap` shred -u, mật khẩu qua biến môi trường) ký tệp mẫu,
  `tools/verify_update_signature.py` xác minh theo pubkey nhúng trong `tauri.conf.json` (key id `cee78b868e97053a`):
  "installed copies will accept this update"; (c) `updater.key.pub` khớp pubkey `tauri.conf.json`, tệp conf không đổi.
- ✅ 02/12/2026: chủ dự án đã sao `backup-age.env` (AGE_IDENTITY) ra nơi an toàn và đồng ý xoá ⇒ giải mã thử lần 2
  khớp sha256 ⇒ `shred -u ~/.tsudev-cwico/updater.key`. Ký thử lại chỉ từ `.age` (`ky-updater.sh --kiem`): bản đã cài
  chấp nhận. Còn trong `~/.tsudev-cwico/`: `updater.key.age`, `updater.key.pub`, `README.md` (700/600). **Phiếu ĐÓNG.**
