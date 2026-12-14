# ADR-0004: Một bộ cài NSIS theo máy, bỏ MSI, lối tắt nhóm `TsuMIND`

- **Trạng thái**: Chấp nhận - 14/12/2026.
- **Quyết định chủ dự án (14/12/2026)**: **giữ cài theo máy (Program Files)**, không chuyển sang cài theo người dùng; gửi phiếu
  `XD-0066` tới bộ quy ước đề nghị mở mục 1A cho Tauri + nâng quyền theo yêu cầu. Không làm yếu bảo mật để đạt cổng.
- **Liên quan**: `.standards/docs/INSTALL_LOCATIONS.md` v1.3.0 mục 1, 1A, 2, 3; `APP_INTEGRITY.md` mục 2.7, 8.1; cổng
  `.standards/scripts/check-install-update.sh`; phiếu `HD-0073`, `DP-0003.tsucwico`; tiền lệ `XD-0059` (TsuSwico); ADR-0001 mục 3
  (một mục Add/Remove Programs sau khi đổi tên).

## Bối cảnh

Từ 26.8.19 tới 26.11.1901, mỗi bản phát hành có hai bộ cài, cả hai **theo máy**: MSI (WiX, `upgradeCode` ghim) và NSIS
(`installMode: "perMachine"`). Bộ quy ước (HD-0073) đòi cài theo người dùng, chỉ NSIS, lối tắt trong nhóm Start Menu `TsuMIND`, updater
`quiet`; cổng chặn merge từ 23/12/2026.

Tsu Cwico gỡ phần mềm, dịch vụ, gói AppX cho mọi người dùng, ghi HKLM, tạo điểm khôi phục - việc cần quyền quản trị. App chạy quyền
thường; khi người dùng bấm gỡ, app **mở lại chính tệp chạy bằng `runas`** (`relaunch_as_admin`, `app/src-tauri/src/lib.rs`). Nếu tệp chạy
nằm ở `%LOCALAPPDATA%\Programs` (người dùng ghi được), mã độc quyền thường thay tệp rồi chờ lần UAC kế = **leo thang quyền** - đúng lỗ hổng
XD-0059 mô tả. Mục 1A chỉ nhận manifest `requireAdministrator` và chưa nhận Tauri, nên không có đường nào vừa đạt cổng vừa giữ bảo mật.

## Quyết định

1. **Cài theo máy giữ nguyên** (`nsis.installMode: "perMachine"`, thư mục do Tauri đặt: `%ProgramFiles%\Tsu Cwico`). `app-integrity.json`
   khai trung thực `install_scope: "per-machine"` + `admin_required` (lý do, `elevation: "runas-theo-yeu-cau"`, `source`). Cổng còn TRƯỢT
   phần này tới khi bộ quy ước xử lý `XD-0066`.
2. **Bỏ MSI**: `bundle.targets: ["nsis"]`, xoá khối `wix` và ảnh WiX. Một bộ cài, một mục Add/Remove Programs, một đường cập nhật.
3. **Lối tắt** trong `Start Menu\Programs\TsuMIND\Tsu Cwico.lnk` (`startMenuFolder: "TsuMIND"`).
4. **Updater `quiet`**: `tauri-plugin-updater` chạy bộ cài bằng `ShellExecuteW("open")` ⇒ app chưa nâng quyền: một hộp UAC của Windows,
   không cửa sổ trình cài; app đã nâng quyền: không UAC.
5. **Cổng trong `release.yml`**: bước "Install and update gate" chạy `check-install-update.sh` trước khi tạo Release nháp (APP_INTEGRITY 8.1).
   Hệ quả chấp nhận: chưa phát hành được tới khi XD-0066 xong và luồng 2.7 + test 6 ca có (đằng nào REL-TSU-1 cũng đang chờ).

## Đường nâng cấp của máy đã cài (hook `app/src-tauri/installer/hooks.nsh`)

- **Máy cài MSI** (26.8.19 - 26.11.1901): `latest.json` không còn khoá `windows-x86_64-msi`; updater 2.10.1/2.14.1 tìm
  `{os}-{arch}-{installer}` rồi lùi về `{os}-{arch}` (đã đọc mã nguồn cả hai bản) ⇒ nhận bộ cài NSIS, nhận dạng gói theo nội dung (`infer`)
  nên chạy đúng kiểu NSIS. Hook `PREINSTALL` liệt kê sản phẩm cùng UpgradeCode `{96371EC9-5FCD-5EDB-A65D-8641D9975827}`
  (`MsiEnumRelatedProductsW`) và gỡ bằng `msiexec /x <ProductCode> /qn /norestart` (chấp nhận mã 0, 3010, 1605). Không dựa vào nhánh WiX
  sẵn có của mẫu Tauri: nó so `DisplayName` (MSI cũ tên `tsudev-cwico`) và chỉ chạy ở trang cài lại - cập nhật ngầm không hiện trang đó.
  MSI của Tauri không giữ dữ liệu người dùng trong thành phần ⇒ `%APPDATA%\com.tsudev.cwico` và bản sao lưu giữ nguyên.
- **Máy cài NSIS tên cũ `tsudev-cwico`**: như ADR-0001 (chạy trình gỡ cũ `/S /UPDATE`), thêm xoá lối tắt cũ trỏ vào tệp đã gỡ.
- **Lối tắt**: mẫu Tauri không tạo lối tắt ở chế độ `/UPDATE` ⇒ hook `POSTINSTALL` xoá `Start Menu\Programs\Tsu Cwico.lnk` ở gốc và tạo
  lối tắt trong `TsuMIND` khi đã gỡ bản cũ hoặc chuyển lối tắt.
- **winget**: manifest đổi `InstallerType: nullsoft`, `ProductCode: Tsu Cwico` (tên khoá gỡ cài đặt của NSIS Tauri), `Scope: machine`.
- Kiểm: `tools/sandbox/` (đường `msi` và `nsis`, đều nâng cấp bằng `setup.exe /P /UPDATE`): một mục ARP, dữ liệu giữ, lối tắt ở `TsuMIND`.

## Phương án đã loại

- **Cài theo người dùng, ghi rủi ro chấp nhận**: đạt cổng ngay nhưng tạo lỗ leo thang quyền; chủ dự án không chọn.
- **Tách lõi nâng quyền ký, đặt Program Files** (1A.1c): bảo mật tốt nhất nhưng cần trình cài theo máy cho lõi + IPC mới - nhiều Phase;
  xem lại nếu bộ quy ước từ chối XD-0066.
- **Giữ MSI thêm một bản làm cầu**: không cần - updater lùi về khoá chung và hook tự gỡ MSI.

## Hệ quả

- Còn mở (Phase HD-0073): luồng "Cập nhật ngay" 2.7 + test 6 ca, `silent_update`; bảng vị trí cài đặt (INSTALL_LOCATIONS mục 2-3) trong
  `docs/ARCHITECTURE.md`; `nang-ban-ke.py --dry-run`; thử trong Windows Sandbox.
- Dữ liệu vẫn ở `com.tsudev.cwico` - đổi định danh là việc của TM7-B8 (DL1), không ở ADR này.
