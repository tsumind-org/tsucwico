# Sổ antivirus / báo nhầm - TsuCwico

Theo `.standards/docs/DISTRIBUTION_TRUST.md` mục 3, 3.1 và mẫu `.standards/docs/templates/TRUST_TICKET.md` mục D.
Phiếu: `logs/handover/20261122-AV1_bao-nham-antivirus.md`, `logs/handover/20261119-VT1_*`.
Đo bằng VirusTotal API `/api/v3/files/<sha256>` (khoá ở `~/.config/tsudev/virustotal.env`, không in).

## 1. Kết quả đo (cập nhật 01/01/2027)

| Bản | Tệp | SHA-256 | VirusTotal | Engine gắn cờ | Lượt quét |
| --- | --- | --- | --- | --- | --- |
| 26.11.1002 (Latest) | `tsudev-cwico_26.11.1002_x64-cli.exe` | `53d9967a0736aa6e96e5d3d9031a2b0a24cade9168354d15ee3c07e084dea5de` | **3/74** | Bkav `W32.Malware.CE07F1E`, Google `Detected`, Ikarus `Trojan.Win64.Spy` | 22/11/2026 15:22 UTC |
| 26.11.1002 | `tsudev-cwico_26.11.1002_x64-setup.exe` (NSIS) | `ebd71b9415c7aa97bd851da76bc8e1081372ed7671a7f6b0cb2e284fcb93df28` | **3/74** | CrowdStrike `win/grayware_confidence_60% (D)`, APEX `Malicious`, Trapmine `suspicious.low.ml.score` | 22/11/2026 15:23 UTC |
| 26.11.1002 | `tsudev-cwico_26.11.1002_x64_en-US.msi` | `9ac86c74702ceabe11711c9b5304a8051db5345bd84e3f30ab8ad8cc5931f821` | 0/74 | - | 22/11/2026 15:23 UTC |
| 26.11.1901 (nháp) | `tsucwico_26.11.1901_windows-x64-cli.exe` | `b56bf4bcf9f94d69debdcfc8bb48bb79f8783030ec6beb03a477440c5f908bf6` | 0/74 | - | 19/11/2026 13:26 UTC |
| 26.11.1901 (nháp) | `tsucwico_26.11.1901_windows-x64-setup.exe` (NSIS) | `28d7b74c990bdf54d94e4921217f6a8181eb609a65b3dc021f7a43d47add2537` | **3/74** | CrowdStrike `win/grayware_confidence_60% (D)`, APEX `Malicious`, Trapmine `malicious.moderate.ml.score` | 25/11/2026 04:36 UTC |
| 26.11.1901 (nháp) | `tsucwico_26.11.1901_windows-x64.msi` | `cef57526eb122854ba01e34ff36f1fa3886ab47ed81dcd042323ff6a44fc4eaa` | 0/74 | - | 19/11/2026 13:33 UTC |
| 27.1.0102 (nháp) | `tsucwico_27.1.102_windows-x64-setup.exe` (NSIS) | `619a246f6b23f9d62ed3b35e398fb1d65702c112b5157f10a759b748706def68` | **4 cờ** | APEX `Malicious`, CrowdStrike `win/grayware_confidence_60% (D)`, Microsoft `Trojan:Win32/Wacatac.B!ml`, Trapmine `malicious.moderate.ml.score` | 01/01/2027 |
| 27.1.0102 (nháp) | `tsucwico_27.1.102_windows-x64-cli.exe` | `e586b98c0a1fab5a94360d209b778b6a1e628478ec80ba59219cfdb899e9b2d2` | **2 cờ** | APEX `Malicious`, Bkav `W32.Malware.BDBF561A` | 01/01/2027 |

**Nhận xét:** CLI 26.11.1901 có tài nguyên thông tin phiên bản (CompanyName TsuMIND, FileVersion; #87) ⇒ 0/74, trong khi CLI
26.11.1002 (chưa có) bị 3/74 ⇒ bản 26.11.1901 tự gỡ cờ CLI khi Publish. Bộ cài NSIS bị cả ba engine **học máy** gắn cờ ở
cả hai bản (cùng khuôn NSIS của Tauri), MSI cùng nội dung luôn sạch ⇒ báo nhầm do heuristic của gói NSIS, không do mã.

## 2. Xác minh hành vi trước khi gửi khiếu nại (AV1 mục "Xác minh", 26/11/2026)

Rà `crates/cwico-cli`, `crates/cwico-win`, `crates/cwico-core`:

- **Mạng**: CLI không có thư viện HTTP/socket (không `reqwest`/`ureq`/`hyper`/`TcpStream`/WinHTTP/WinINet) - không gửi gì
  ra ngoài. (App GUI có kiểm tra cập nhật ở `github.com` qua updater Tauri; không gửi dữ liệu máy - `SECURITY.md`.)
- **Không** hook bàn phím/chuột (`SetWindowsHookEx`, `GetAsyncKeyState`), **không** chụp màn hình (`BitBlt`/`GetDC`),
  **không** đọc mật khẩu/cookie trình duyệt (`CryptUnprotectData`, `Login Data`, `Cookies`), **không** clipboard.
- **Không** packer/protector: bản release dựng bằng `rustc` thường, `opt-level = "z"`, LTO, `strip = true`
  (`Cargo.toml` `[profile.release]`). Không UPX.
- API Windows dùng (`crates/cwico-win/Cargo.toml`): Registry, Services, Task Scheduler, ToolHelp (liệt kê tiến trình),
  System Restore, Storage/FileSystem, Shell - đúng chức năng "rà quét phần mềm/dịch vụ/tác vụ/mục khởi động và gỡ mục người dùng
  chọn, tạo điểm khôi phục trước khi đổi". Tổ hợp này + tệp đã `strip` là lý do có thể khiến mô hình học máy gắn nhãn `Spy`/grayware.

**Mô tả sản phẩm (tiếng Anh, để gửi hãng):** TsuCwico is an MIT-licensed Windows debloater and software removal
tool: it lists installed programs, UWP/AppX packages, services, scheduled tasks and startup entries. It uninstalls
programs and packages, disables services and tasks, and removes startup entries, only for the items the user selects.
Before such a run it creates a System Restore point and exports the affected registry keys by default. The desktop app
also offers optional Windows settings changes, applied only when the user selects them; they do not create a restore
point, and all except the temporary file cleanup have a built-in revert option. The app uses the network only to check for updates
and download them: GitHub Releases, and a signed version manifest at tsumind.com, requested with only the app name,
version and install channel. The Microsoft WebView2 component may contact Microsoft on its own. The command-line version contains no
networking code. There is no account and no telemetry (source: https://github.com/tsumind-org/tsucwico).

Đoạn trên sửa ngày 01/01/2027 sau khi đối chiếu mã tại thẻ `v27.1.0102`: bản trước nói gộp là mọi thay đổi đều có điểm khôi
phục, trong khi phần tinh chỉnh Windows (`tweak_apply`) không tạo điểm khôi phục.

## 3. Hồ sơ gửi hãng (👤 gửi - agent không có hộp thư/tài khoản)

| Hãng / nền tảng | Tệp | Ngày gửi | Mã hồ sơ / link | Trạng thái | Lý do (nguyên văn) |
| --- | --- | --- | --- | --- | --- |
| SecureAge (APEX) | NSIS 26.11.1901 | 19/11/2026 (VT1) | | đã nộp | |
| CrowdStrike | NSIS 26.11.1901 | | | chờ 👤 (thư soạn sẵn ở phiếu điều phối AV1 mục 3) | |
| Trapmine | NSIS 26.11.1901 | | | chờ 👤 | |
| Bkav / Google / Ikarus | CLI 26.11.1002 | | | không cần nếu Publish 26.11.1901 (CLI mới 0/74) | |
| Microsoft WDSI (Software developer) | - | | | không bị Defender gắn cờ - chưa cần | |
| Trapmine | NSIS 26.11.1002 | 30/12/2026 | Gmail `1a2c554940b18c12` | đã gửi | |
| CrowdStrike | NSIS 26.11.1002 | 30/12/2026 | Gmail `1a2c554af0a4b370` | đã gửi | |
| VBA32 | NSIS 26.11.1002 | 30/12/2026 | Gmail `1a2c554be6d01884` | đã gửi | |
| Bkav | CLI 26.11.1002 | 30/12/2026 | Gmail `1a2c554c927f671a` | đã gửi | |
| Google | CLI 26.11.1002 | 30/12/2026 | Gmail `1a2c554d98a6f2fa` | đã gửi | |
| Ikarus | CLI 26.11.1002 | 30/12/2026 | Gmail `1a2c554f141c79e6` | hãng trả lời là báo nhầm và đã gỡ, chờ đo lại | |
| SecureAge (APEX) | NSIS 26.11.1002 | 30/12/2026 | biểu mẫu, không cấp mã | trang báo "Report Submitted" | |
| CrowdStrike | NSIS 27.1.0102 | 01/01/2027 | Resend `01a2d198-0cb7-7c6a-95a2-6dd47e7fe624` | đã gửi | |
| Trapmine | NSIS 27.1.0102 | 01/01/2027 | Resend `01a2d198-0e3f-7170-84b0-6977fffde59e` | đã gửi | |
| Bkav | CLI 27.1.0102 | 01/01/2027 | Resend `01a2d198-0fde-77d3-9e95-f01b1743937a` | đã gửi | |
| SecureAge (APEX) | NSIS và CLI 27.1.0102 | 01/01/2027 | biểu mẫu, không cấp mã | trang báo "Report Submitted" cho cả hai | |
| Microsoft WDSI (Software developer) | NSIS 27.1.0102 | 02/01/2027 | `3c177f22-72df-40f9-8166-8c6fe3ae160b` | đã nộp, `Pending`; xem kết quả bằng tài khoản đã nộp | |

Đo lại 30/12/2026 bản 26.11.1002: NSIS 4 cờ (APEX, CrowdStrike, Trapmine, VBA32), CLI 3 cờ (Bkav, Google, Ikarus). Đo lần kế từ 02/01 đến 06/01/2027.

Bản 27.1.0102: đo lại từ 04/01 đến 08/01/2027. Release giữ ở nháp tới khi hết cờ hoặc chủ dự án chấp nhận.

## 4. Quy trình bản sau

Release nháp → job VirusTotal trong `release.yml` → sạch mới Publish. Có cờ ⇒ so với bản trước làm đối chứng trước khi đổi
cách đóng gói (bài học tsuswico ISS-20261122-2153-055f). Đo lại 3-7 ngày sau khi gửi; hết cờ ⇒ ghi ngày gỡ vào mục 1.
