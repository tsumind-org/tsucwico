# ARCHITECTURE.md - TsuCwico

> Quyết định kiến trúc lớn nằm ở `docs/adr/`. Tệp này ghi hiện trạng: stack, phân loại dữ liệu, nơi app đặt tệp trên máy
> người dùng, website. Cập nhật mỗi khi đổi bộ cài, định danh app hoặc thư mục dữ liệu.

## 1. Stack

| Phần | Công nghệ | Ghi chú |
| --- | --- | --- |
| Lõi | Rust - `crates/cwico-core` | quét, lập kế hoạch, chặn cứng (`guard`), bản kê phiên bản (`integrity`), xuất dữ liệu |
| Windows | Rust - `crates/cwico-win` | registry, dịch vụ, AppX, điểm khôi phục, sao lưu `.reg` |
| CLI | Rust - `crates/cwico-cli` (`cwico.exe`) | phát hành rời (`*_windows-x64-cli.exe`, gói Scoop `tsucwico`) |
| App | Tauri 2 - `app/src-tauri` (`cwico.exe`) + giao diện `ui/` (TypeScript `strict`) | WebView2 |
| Bộ cài | Tauri NSIS, theo máy (ADR-0004) | hook `app/src-tauri/installer/hooks.nsh` |
| Website | Astro tĩnh - `website/`, Cloudflare Workers (tài sản tĩnh) | `cwico.tsudev.com` (sẽ là `cwico.tsumind.com`, TM7-B10) | <!-- TMNC-EXCEPTION: tên miền cũ còn phục vụ tới TM7-B10 -->

Mức phân loại dữ liệu cao nhất: **D1** (danh sách phần mềm trên máy người dùng, chỉ nằm trên máy đó).

## 2. Vị trí cài đặt và dữ liệu (`INSTALL_LOCATIONS.md`)

Đối chiếu ngày 14/12/2026 với mã ở `main` (sau #164) và bộ cài bản đang phát hành. Bộ cài: **Tauri NSIS**, `installMode: "perMachine"`.

### 2.1. Vì sao cài theo máy (ngoại lệ mục 1A)

TsuCwico gỡ phần mềm, dịch vụ, gói AppX cho mọi người dùng, ghi `HKLM` và tạo điểm khôi phục - những việc cần quyền quản trị. App chạy
quyền thường và tự mở lại bằng quyền quản trị (`ShellExecute` `runas`, `app/src-tauri/src/lib.rs`) khi người dùng bấm gỡ. Tệp chạy được
nâng quyền mà nằm ở `%LOCALAPPDATA%\Programs` (người dùng thường ghi được) thì mã độc quyền thường thay tệp rồi chờ lần UAC kế = leo thang
quyền. Vì vậy chương trình ở Program Files (chỉ quản trị viên ghi). Chủ dự án chốt 14/12/2026, ADR-0004; khai ở `app-integrity.json`
(`install_scope: "per-machine"`, `admin_required`).

Lõi nâng quyền tách riêng (mục 1A điểm 1c) chưa làm: cần ADR riêng. Mục 1A hiện chỉ nhận tệp chạy có manifest `requireAdministrator` và
ghi "Tauri chưa hỗ trợ ngoại lệ này" ⇒ phiếu **XD-0066** ở bộ quy ước đề nghị mở mục 1A cho Tauri + nâng quyền theo yêu cầu.

### 2.2. Bảng vị trí thật (Windows)

| Loại | Đường dẫn thật | Chuẩn (mục 1A/2) | Lệch ⇒ xử lý ở |
| --- | --- | --- | --- |
| Chương trình (app) | `%ProgramFiles%\Tsu Cwico\cwico.exe` + `uninstall.exe` (Tauri NSIS: `$PROGRAMFILES64\${PRODUCTNAME}`; bản đã cài giữ thư mục cũ qua `UninstallString`) | `%ProgramFiles%\TsuMIND\TsuCwico` | Tauri không cho đặt `InstallDir` trong cấu hình (chỉ qua mẫu NSIS riêng hoặc `/D=`) ⇒ chờ XD-0066; đổi thư mục của bản đã cài cần bước chuyển mục 6 | <!-- TMNC-EXCEPTION: đường dẫn thật theo productName, giữ tới TM7-B8 -->
| Chương trình (CLI) | Scoop: `~\scoop\apps\tsucwico\current\cwico.exe`; tải rời: nơi người dùng chọn | như bộ cài gốc / Scoop | đạt |
| Dữ liệu người dùng | `%LOCALAPPDATA%\tsudev-cwico\backups\` - tệp `.reg` sao lưu + nhật ký giao dịch mỗi lần gỡ (app và CLI dùng chung, hàm `data_root()`) | `%APPDATA%\TsuMIND\TsuCwico` | TM7-B8 (DL1: chép lần chạy đầu, giữ chỗ cũ tới TM11) | <!-- TMNC-EXCEPTION: đường dẫn dữ liệu thật, giữ nguyên tới TM7-B8 (DL1) -->
| Dữ liệu người dùng (WebView2) | `%LOCALAPPDATA%\com.tsudev.cwico\EBWebView\` - hồ sơ WebView2 (cài đặt giao diện trong `localStorage`) | `%APPDATA%\TsuMIND\TsuCwico` (định danh `com.tsumind.cwico`) | TM7-B8 (đổi `identifier`); `account.json` của bản cũ bị xoá khi mở app (ADR-0005) | <!-- TMNC-EXCEPTION: đường dẫn dữ liệu thật, giữ nguyên tới TM7-B8 (DL1) -->
| Bí mật | không có; mục Credential Manager của bản cũ bị xoá khi mở app (ADR-0005) | kho khoá hệ điều hành | đạt |
| Bộ đệm | `%LOCALAPPDATA%\tsudev-cwico\versions\` - bản kê phiên bản + `.sig` + dấu `426` (ADR-0003 mục 5) | `%LOCALAPPDATA%\TsuMIND\TsuCwico\Cache` | TM7-B8 (bộ đệm: không cần chép, tải lại được) | <!-- TMNC-EXCEPTION: đường dẫn dữ liệu thật, giữ nguyên tới TM7-B8 (DL1) -->
| Nhật ký | Không ghi tệp: `tracing` chỉ ra stderr (`CWICO_LOG`). Nhật ký giao dịch gỡ là dữ liệu người dùng (dòng `backups` ở trên) | `%LOCALAPPDATA%\TsuMIND\TsuCwico\Logs` | không có tệp nhật ký ⇒ không áp |
| Lối tắt | `%ProgramData%\Microsoft\Windows\Start Menu\Programs\TsuMIND\Tsu Cwico.lnk` (theo máy: `SetShellVarContext all`; `startMenuFolder: "TsuMIND"` + hook chuyển lối tắt cũ ở gốc Start Menu khi cập nhật) | `{commonprograms}\TsuMIND\...` (mục 1A điểm 3) | đạt nhóm `TsuMIND`; tên tệp theo `productName` "Tsu Cwico" (tên hiển thị) | <!-- TMNC-EXCEPTION: tên lối tắt thật theo productName -->
| Registry (bộ cài) | `HKLM\Software\Microsoft\Windows\CurrentVersion\Uninstall\Tsu Cwico`; `HKLM\Software\TsuDEV\Tsu Cwico` (khoá `MANUKEY` của Tauri theo `publisher`) | không có quy định riêng cho khoá của bộ cài | `publisher` → `TsuMIND` ở TM7-B10 (DP-0006) | <!-- TMNC-EXCEPTION: khoá registry thật do bộ cài đang phát hành tạo -->
| Registry (app) | Không có khoá cấu hình riêng | `HKCU\Software\TsuMIND\TsuCwico` khi cần | không áp |

Không có gì ghi vào Documents/Desktop/OneDrive hay cạnh tệp chạy (mục 4). Đường dẫn lấy từ biến môi trường `LOCALAPPDATA` (app, CLI) và
`app_local_data_dir()` của Tauri - lùi về thư mục tạm khi thiếu biến (chỉ xảy ra ngoài Windows/trong test).

### 2.3. Cập nhật và gỡ cài đặt

- **Cập nhật** ("Cập nhật ngay", `APP_INTEGRITY.md` 2.7, PLAN HD-0073): `tauri-plugin-updater` chỉ dùng để `check` + `download`
  (`requireSignedVersion: true`), gói NSIS ký minisign tải từ `latest.json` (`windows-x86_64`). App chưa nâng quyền mở lại chính nó bằng
  `runas` kèm `--cap-nhat` (một UAC); tiến trình nâng quyền tải (tiến trình + Huỷ), kiểm lại bằng `cwico_core::selfupdate`, đặt gói ở
  `<thư mục cài>\updates\` (chỉ khi trong Program Files) dưới handle chặn ghi/xoá, chạy bộ cài `/S /UPDATE /R` với `TEMP` = `updates\tmp`
  rồi thoát; bộ cài mở lại app bằng quyền người dùng, app mở lại đúng tab (`ui/src/resume.ts`). Không dùng `%TEMP%` của người dùng
  (THREAT_MODEL T15). Gỡ cài đặt xoá `updates\` (hook `NSIS_HOOK_POSTUNINSTALL`).
- **Từ bản cũ** (hook `NSIS_HOOK_PREINSTALL`): gỡ im lặng bản NSIS tên `tsudev-cwico` (`/S /UPDATE`, giữ dữ liệu) và mọi bản MSI cùng <!-- TMNC-EXCEPTION: tên bản cài cũ hook phải nhận ra -->
  UpgradeCode (`msiexec /x /qn`) ⇒ một mục trong Add/Remove Programs (ADR-0004).
- **Gỡ cài đặt**: không đụng `%LOCALAPPDATA%\tsudev-cwico` (sao lưu `.reg` còn nguyên). Tauri chỉ xoá `%APPDATA%\com.tsudev.cwico` và <!-- TMNC-EXCEPTION: đường dẫn dữ liệu thật, giữ nguyên tới TM7-B8 (DL1) -->
  `%LOCALAPPDATA%\com.tsudev.cwico` khi người dùng tự đánh dấu ô "xoá dữ liệu ứng dụng" (mặc định không đánh dấu) - đạt luật 3. <!-- TMNC-EXCEPTION: đường dẫn dữ liệu thật, giữ nguyên tới TM7-B8 (DL1) -->

### 2.4. Việc còn lại

| Việc | Ở đâu |
| --- | --- |
| Gom dữ liệu về `%APPDATA%\TsuMIND\TsuCwico`, bộ đệm về `%LOCALAPPDATA%\TsuMIND\TsuCwico\Cache`, `identifier` → `com.tsumind.cwico`, test nâng cấp từ 26.11.1901 | Phase TM7-B8 (CHỜ: chủ dự án chấp nhận đổi `identifier` + Sandbox chạy được) |
| Thư mục chương trình `TsuMIND\TsuCwico` | sau khi bộ quy ước trả lời XD-0066 |
| `publisher` `TsuDEV` → `TsuMIND` (khoá `HKLM\Software\TsuDEV`, mục Add/Remove Programs) | Phase TM7-B10 (DP-0006) | <!-- TMNC-EXCEPTION: publisher thật, đổi ở TM7-B10 -->

## 3. Website sản phẩm

Bố cục trang chủ (`website/src/pages/index.astro`), khác trang chủ sản phẩm khác (PRODUCT_POLICY mục 5.1):

- **Kiểu hero**: chữ bên trái + ảnh chụp màn quét thật (`scan-*-vi`, sáng/tối) trên nền hoạ tiết `luoi-quet` (lưới quét) - không thiết bị
  nghiêng, không video nền.
- **Thứ tự khối**: Ba lớp bảo vệ (số liệu CSDL an toàn) → Sáu nơi Windows giấu phần mềm → Bốn bước gỡ → Video 90 giây (phụ đề) → Từng bước
  nhìn thấy được (ảnh theo tính năng) → Nền tảng + tải về → Mã nguồn mở, chạy ngoại tuyến.
- **Điểm nhấn**: "đường lui" trước mỗi lần gỡ (điểm khôi phục + sao lưu `.reg`), chặn cứng thành phần hệ thống; trang riêng `/security/`,
  `/database/`, `/cli/`, `/tuning/`, `/changelog/`, `/security/`.

## 4. Nền tảng theo giai đoạn (`LANGUAGE_SELECTION.md` 5.3, ADR-0009 bộ quy ước)

Loại sản phẩm: **chỉ Windows** (gỡ phần mềm qua registry, dịch vụ và AppX của Windows). Thứ tự: website, rồi Windows. Nền tảng khác chỉ mở khi chủ dự án ấn định ngày.

Ngoại lệ ARM64: không có. Cách phát triển và chạy test: [`docs/vi/PHAT-TRIEN.md`](vi/PHAT-TRIEN.md).
