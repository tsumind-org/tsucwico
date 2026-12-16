# PHIẾU BÀN GIAO - Phase HD-0100 làm dở (tsucwico)

- **Từ**: phiên HD-0100 (17/12/2026, dừng vì ngưỡng ngữ cảnh) - **Đến**: phiên kế tiếp của `tsumind-org/tsucwico`
- **Trạng thái**: MỞ
- **Nhánh/PR**: `feat/hd-0100-go-pro-dang-nhap`, PR **#177** (chưa duyệt, chưa gộp). #176 (quy ước v13.102.0) đã gộp.
- **Khoá file**: không còn dòng nào trong `logs/LOCKS.md`. Monitor đã kết thúc.

## 1. Đã xong (trên #177, đã đẩy)

- Gỡ Pro + đăng nhập: xoá `cwico_core::pro`, `account.rs`, `AccountPanel`, `RenewalNotice`, `TsuBadge`, phụ thuộc `p256`/`getrandom`; `keyring` chỉ còn để xoá mục cũ.
- `app/src-tauri/src/legacy_cleanup.rs`: mỗi lần mở xoá mục Credential Manager (`com.tsudev.cwico` / `tsudev-refresh-token`) + `account.json(.tmp)`.
- `cwico_core::external::allowed_external_url` + lệnh Rust `mo_ngoai` (https, cổng 443, `tsumind.com` và tên miền con); các lệnh `open_*` cũ bị bỏ. UI: `ui/src/external.ts`, `ExternalDialog` (dialog gốc, focus "Huỷ", Esc = Huỷ), `SupportButton` ("Đồng hành", nguyên văn mẫu mục 2). `open_update` chỉ còn trả hành động; đích GitHub bị thay bằng `DOWNLOAD_URL`.
- `network-egress.json`, cổng trong `ci.yml`, ADR-0005, cờ `additionalBrowserArgs` WebView2, bước CI "Tests without any network" (`unshare -n`), THREAT_MODEL (bỏ T1-T10, thêm T17/T18), ARCHITECTURE, CHANGELOG, `check-app-gate.mjs` thêm ca Huỷ/Esc/focus.
- Kiểm tại máy: clippy `-D warnings`, test Rust, 31 test UI, `check:app-gate` 8/8, cổng egress, `check-standards.sh` đạt. CI #177: các job đã chạy đều xanh; Engine tests và GitGuardian còn đang chạy lúc ghi phiếu, xem lại.

## 2. Việc kế tiếp (theo thứ tự)

1. **Rà độc lập opus diff #177** (chưa có kết quả: subagent `af3b7893a4a548121` dừng do giới hạn 5 giờ; phiên mới thì gọi lại subagent `model: opus`). Trọng tâm: lối mở URL không qua `mo_ngoai`; cách lách danh sách trắng; `legacy_cleanup` có xoá đúng thứ bản cũ ghi (đối chiếu `git show c4ac160^:app/src-tauri/src/account.rs`); modal chồng với màn khoá cập nhật; `additionalBrowserArgs` có hỏng app (bản nâng quyền dùng chung user-data, cờ mặc định của wry); bước `sudo unshare ... runuser` trong CI có thật sự chạy test không (đọc log).
2. Sửa phát hiện (nếu có), chờ CI xanh, rồi chạy ĐỨNG RIÊNG: `python3 ~/.claude/hooks/duyet-pr.py --repo tsumind-org/tsucwico --pr 177 --da-ra "..." --ra-doc-lap "..." --gop`.
3. Sau gộp: đánh `[x]` các mục HD-0100 trong `docs/PLAN.md` đã làm (mục 3), điền "Kết quả" ở phiếu `20261210_HD-0100_*` và `20261216_HD-0227.tsucwico_*`, đóng phiếu khi đủ, ghi AKB.
4. Phiếu **`WEB`** vào `logs/handover/` của repo `tsumind-org/tsumind` (`~/projects/tsudev`, mẫu `PHIEU_WEBSITE_CHINH.md`): app đã gỡ Pro, có nút Đồng hành; HD-0027 ghi "không áp dụng - đã gỡ đăng nhập"; rồi `ListAgents` → `SendMessage` phiên `tsumind`. Chỉ thêm tệp phiếu, không sửa repo đó.
5. Website sản phẩm: grep chỉ thấy chữ "Ủng hộ TsuMIND" (đã đổi thành "Đồng hành" trong #177). Còn rà `SECURITY.md` mục "Design commitments" và trang `bao-mat`; thêm câu "không thu thập, không gửi dữ liệu; mạng chỉ để kiểm phiên bản/tải cập nhật" ở trang quyền riêng tư nếu thiếu (chưa có trang `/privacy` riêng).

## 3. PLAN HD-0100: chưa đánh [x] mục nào

Đủ mã để đánh sau khi #177 gộp và rà đạt: gỡ Pro, ADR/THREAT_MODEL, nút Ủng hộ → Đồng hành, modal ra ngoài + test, `network-egress.json` + CI, chế độ máy bay (mức test lõi + CLI trong namespace không mạng; UI chưa đo), website bỏ Pro. Mục còn hở thật: **bảng kiểm kê NB1R chưa viết** (tạo từ `network-egress.json` + ADR-0005, ghi vào mục Kết quả phiếu NB1R); trang quyền riêng tư; dòng `tsudev.com` trong SECURITY.md chờ B10.

## 4. Chỉ kiểm được trên Windows thật (👤 hoặc phiên có Windows/Sandbox)

- Máy có token bản cũ, mở bản mới ⇒ mục Credential Manager + `account.json` biến mất.
- App chạy bình thường với `additionalBrowserArgs` mới (cả bản thường lẫn nâng quyền).
- Đo TCP theo tiến trình WebView2 (`Get-NetTCPConnection`), ghi vào ADR-0005 (hiện ghi "chưa đo").

## 5. Phiếu MỞ khác ở repo (chưa đụng, theo thứ tự PLAN tiếp nhận)

HD-0018 (chỉ tiếng Việt) → UT1 → HH1 → HD-0157 → HD-0007 → DP-0005 → TK1 → FUZZ1 → HD-0057. Phiếu mới chưa theo dõi (đang untracked ở thư mục làm việc, không phải của phiên này): HD-0211, HD-0214, HD-0217, HD-0220 (gỡ liên kết GitHub, 25 dòng; #177 đã bỏ phần app mở GitHub nhưng chưa chạy `check-lien-ket-github.py`), HD-0227 (phần Đồng hành đã làm, còn rà README), KN-0059, KN-0061.

## 6. Bài học rút ra

- Hook `quyen-guard` chặn lệnh có chuỗi trông như glob trong thân lệnh (docblock JS, ví dụ jq): viết lại cho khỏi giống glob, không lách hook.
- Cổng `check-network-egress.sh` đòi `os_components` là danh sách đối tượng có `name`, `when`, `adr`, `disclosed_in`, không phải chuỗi.

## 7. Kết quả (phiên nhận điền)

- **Đã làm**:
- **Ngày**:
