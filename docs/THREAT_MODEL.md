# Mô hình mối đe doạ - TsuCwico

> Phạm vi: cổng phiên bản (bản kê ký, dấu `426`, CLI - ADR-0003, APP_INTEGRITY 2), cập nhật một chạm và lối ra trình duyệt
> (ADR-0005). App không có tài khoản, không đăng nhập, không Pro.
> Phần gỡ phần mềm / dọn dẹp có lớp bảo vệ riêng ở `docs/SAFETY.md`. Cập nhật lần cuối: 16/12/2026 (HD-0100: bỏ T1-T10, thêm T17-T18).

## 1. Tài sản và ranh giới tin cậy

| Tài sản | Ở đâu | Ai đọc được |
| --- | --- | --- |
| Dữ liệu máy (danh sách phần mềm, kết quả quét, nhật ký) | chỉ trên máy | không bao giờ gửi đi (ADR-0002 mục 1) |
| Khoá công khai bản kê (`kid` → 32 byte Ed25519) | hằng trong mã `cwico_core::integrity::keys` | công khai; không tệp/biến môi trường/tham số nào đổi được |
| Bản kê đệm + `.sig`, dấu `426` | `%LOCALAPPDATA%\tsudev-cwico\versions\` (`versions.cache`, `server-lock.json`) | không bí mật; người dùng sửa được ⇒ kiểm lại chữ ký mỗi lần đọc | <!-- TMNC-EXCEPTION: thư mục dữ liệu giữ nguyên (DL1) -->

Ranh giới: web view (UI) ⇄ lõi Rust qua IPC Tauri. CSP của web view là `connect-src 'self' ipc:` - mọi lưu lượng mạng
của app đi từ Rust, tới các máy chủ khai trong `network-egress.json`.

## 2. Mối đe doạ và biện pháp

| # | Mối đe doạ | Biện pháp | Kiểm chứng |
| --- | --- | --- | --- |
| T11 | **Giả bản kê** - MITM, DNS giả hoặc sửa `versions.cache` để khoá hay mở app theo ý kẻ tấn công | Ed25519 (`ring`) trên `b64url(header).b64url(byte tải về)` TRƯỚC khi parse JSON; chỉ `alg = EdDSA`, `kid` có trong bảng ghim lúc dựng (không tải JWKS lúc chạy); trần 256 KiB/1 KiB; HTTPS tới host cố định, không theo chuyển hướng; bản đệm kiểm lại đầy đủ mỗi lần đọc. Khoá nghi lộ gỡ khỏi bảng ngay bản phát hành sau khi máy chủ chuyển ký (HD-0198). `url` của bản kê chỉ mở được khi nằm trong `ALLOWED_UPDATE_URLS` | `integrity::manifest::tests`, `integrity::keys::tests`, `integrity::tests::update_urls` |
| T12 | **Phát lại bản kê cũ** - đưa lại bản kê hợp lệ nhưng cũ (chưa có bản mới) để tránh bị khoá | `issued_at` phải ≥ bản đệm; `expires_at - issued_at` ≤ 7 ngày và `now < expires_at` ⇒ bản cũ hết hạn trong tối đa 7 ngày; cổng thật là `426` ở máy chủ (Kerckhoffs - app OPEN không giấu được logic) | `integrity::manifest::tests` (phát lại, cửa sổ > 7 ngày, hết hạn) |
| T13 | **Khoá oan** - mạng lỗi, bản kê hỏng, đồng hồ lệch, kênh khác hay bản tự dựng làm người dùng mất quyền dùng app | Mọi lỗi ⇒ mở (chỉ khoá khi bản kê đã qua chữ ký hoặc `426` thật); chỉ so `latest` của ĐÚNG sản phẩm + kênh mình; phiên bản ngoài khuôn ⇒ không kiểm; dấu `426` gắn phiên bản đang chạy, hết hạn 24 giờ, dấu tự nhận > 24 giờ bị bỏ; không cắt ngang lần gỡ đang chạy; modal luôn còn **Xuất dữ liệu** | `integrity::tests`, `integrity::store::tests`, `ui/test/gate.test.mjs` |
| T14 | **CLI lách cổng** - dùng `cwico` để gỡ khi app đã bị khoá | CLI không gọi mạng; đọc chung thư mục `versions` của app, kiểm lại chữ ký; biết có bản mới ⇒ từ chối `remove --apply` với mã thoát 3, lệnh chỉ đọc vẫn chạy. Xoá bản đệm thì mở lại được - chấp nhận (cổng chống dùng bản cũ vô tình, không phải ranh giới bảo mật; bảo vệ thật là `426` ở máy chủ) | `crates/cwico-cli/tests/version_gate.rs`, `integrity::tests::offline_gate_*` |
| T15 | **Thay bộ cài giữa lúc kiểm và lúc chạy (TOCTOU, leo thang quyền)** - bộ cài cập nhật chạy với quyền quản trị (cài theo máy, ADR-0004); `tauri-plugin-updater` `install()` ghi gói vào `%TEMP%` của người dùng rồi mới chạy ⇒ mã độc quyền thường thay tệp trong khe đó là có quyền quản trị | App KHÔNG gọi `install()`/`download_and_install`. "Cập nhật ngay" mở lại chính app (ở Program Files) bằng `runas` kèm `--cap-nhat` - một UAC; tiến trình nâng quyền tự tải, kiểm lại chữ ký bằng khoá ghim (`cwico_core::selfupdate`), ghi gói vào `<thư mục cài>\updates\` (chỉ khi thư mục cài nằm trong Program Files theo known folder HKLM; thư mục `updates` tạo lại với DACL bảo vệ chỉ SYSTEM + Administrators, không kế thừa ACL thư mục cài; từ chối reparse point), mở lại tệp chặn ghi/xoá, băm SHA-256 qua chính handle đó, chạy bộ cài khi còn giữ handle với `TEMP`/`TMP` = `updates\tmp` (DLL plug-in NSIS cũng ở thư mục chỉ quản trị ghi). Thư mục cài ngoài Program Files ⇒ không tự cập nhật, chỉ **Tải thủ công**; bản `--cap-nhat` mà không được nâng quyền (UAC tắt) ⇒ dừng, không mở lại lần nữa. Rủi ro còn lại: cài vào thư mục con ACL yếu của Program Files thì chính `cwico.exe` đã thay được (có từ trước, không do luồng này) | `tests/selfupdate.rs` ca (a), (b), (e), `a_linked_staging_folder_is_refused`; phần Windows (known folder, `runas`, handle) kiểm tay trên Windows Sandbox (PLAN HD-0073) |
| T16 | **Hạ cấp / phát lại gói cũ** - `latest.json` (không ký) bị sửa ghép số phiên bản mới với gói + chữ ký thật của bản CŨ | `plugins.updater.requireSignedVersion: true` (plugin) + `verify_package` (app): `version:` trong trusted comment của chữ ký (đã kiểm chữ ký toàn cục) phải BẰNG phiên bản công bố và LỚN HƠN bản đang chạy; thiếu `version:` ⇒ từ chối | `tests/selfupdate.rs` ca (c), (d), (f); `the_pinned_key_in_tauri_conf_decodes` giữ cờ bật |
| T17 | **URL ngoài danh sách trắng** - web view bị chiếm hoặc `url` trong dữ liệu ngoài đưa người dùng tới trang giả | Mọi lối ra qua modal xác nhận (focus ở Huỷ). Kiểm lại ở Rust trong `mo_ngoai`: chỉ `https` cổng 443 tới `tsumind.com` và tên miền con, mở chuỗi tuần tự hoá lại từ URL đã phân tích; web view không có quyền `opener` nào. Modal nằm ở web view nên web view bị chiếm bỏ qua được modal, nhưng không bỏ qua được danh sách trắng | `external::tests`, `ui/test/external.test.mjs` |
| T18 | **Tàn dư của bản có đăng nhập** - refresh token và `account.json` nằm lại trên máy sau khi gỡ tính năng | Xoá cả hai theo tên mỗi lần mở app, không đọc giá trị. App không gọi mạng để thu hồi: token còn hiệu lực phía máy chủ tới khi tự hết hạn (30 ngày) hoặc máy chủ thu hồi | `legacy_cleanup::tests`; phần Credential Manager kiểm tay trên Windows |


## 3. Đo đường mạng

Cổng tĩnh: `.standards/scripts/check-network-egress.sh` (chạy trong CI). Trên Windows: chạy app qua proxy ghi lại
(Fiddler / mitmproxy, `HTTPS_PROXY`), mở đủ 4 tab, quét một lần. Kỳ vọng: chỉ kiểm cập nhật
(`github.com/tsumind-org/tsucwico/releases/latest/...`) và `GET versions.json` + `.sig`, ngoài header chung của HTTP chỉ
thêm `User-Agent` + `X-Tsu-App: tsucwico/<phiên bản>/<kênh>`. CLI `cwico`: 0 request. Kết nối của WebView2: ADR-0005.

## 4. Việc kiểm còn mở

- [ ] Đo proxy + kết nối TCP theo tiến trình WebView2 trên Windows thật.
- [ ] Trên Windows: máy có token của bản cũ, mở bản mới ⇒ mục Credential Manager và `account.json` biến mất.

## 5. Rủi ro chấp nhận (rà quét RQ1, 14/12/2026)

| Cảnh báo | Lý do chấp nhận | Gỡ khi |
| --- | --- | --- |
| Dependabot #19-#21 `css-what` < 8.1.0 (trung bình), `website/package-lock.json` | Chỉ ở công cụ dựng website (`astro` → `svgo` 4.1.0 → `css-select` 6 → `css-what` 7). `svgo` chỉ xử lý SVG trong chính repo lúc build - không đầu vào không tin cậy, không chạy ở app hay trang đã triển khai. Bản vá là major `css-what` 8; ép `overrides` major vượt `css-select` ^7 có thể làm hỏng tối ưu SVG im lặng. | `svgo` nâng `css-select` 7 (dùng `css-what` ^8) ⇒ Dependabot tự đề xuất |
| `cargo audit` unmaintained: `chrono` (RUSTSEC-2026-0543), `proc-macro-error` (2024-0370), `zbus_names`/`zvariant`/`zvariant_derive` (2026-0370..0372) | Không lỗ hổng, không có bản thay thế được bảo trì ở phiên bản phụ thuộc hiện tại; đến từ Tauri/wry và cây dựng. 0 lỗ hổng (`cargo audit` 14/12). Bản yanked (`serde*` 1.0.229, `ecdsa` 0.17.0, `pin-project-lite` 0.2.17) đã nâng lên bản vá ở PR #162. | Tauri/upstream nâng phụ thuộc |
| `cargo audit` unsound: `glib` 0.18.5 (RUSTSEC-2024-0429) | Chỉ ở cây GTK Linux của Tauri (`gtk`, `gio`, `webkit2gtk`...); bản phát hành chỉ Windows (ADR-0009 dừng Linux) nên không vào gói người dùng; mã repo không gọi API `glib`. | Tauri chuyển `gtk-rs` 0.20+ |
| Scorecard `FuzzingID` (#25, trung bình) | **Chưa đạt, không chấp nhận lâu dài**: chưa có fuzz cho mã đọc dữ liệu không tin cậy (bản kê/chữ ký `integrity`, `latest.json`, `.tsubak`, phân tích registry/tệp). Có test đơn vị + test thuộc tính hạn chế. Việc gỡ ghi ở hàng đợi STATE (`FUZZ1`). | Thêm `cargo-fuzz` cho `cwico-core` + job CI ⇒ Scorecard tự đóng |
| Scorecard `CodeReviewID`, `BranchProtectionID` | Không dismiss (phiếu RQ1 mục 2.4). Ruleset `main` đã 1 người duyệt + 0 bypass; còn thiếu `required_status_checks` - ruleset do phiên điều phối áp (ADR-0011 mục 2.4). | Điều phối thêm luật `required_status_checks` |
