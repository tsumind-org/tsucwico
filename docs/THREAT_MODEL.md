# Mô hình mối đe doạ - TsuCwico

> Phạm vi: đăng nhập TsuMIND tùy chọn + quyền lợi TsuMIND Pro (ADR-0002 phase P2, PRODUCT_POLICY 7.4-7.6) và cổng phiên bản
> (bản kê ký, dấu `426`, CLI - ADR-0003, APP_INTEGRITY 2).
> Phần gỡ phần mềm / dọn dẹp có lớp bảo vệ riêng ở `docs/SAFETY.md`. Cập nhật lần cuối: 14/12/2026 (INT1-4: T11-T14, mục 3 đo cả bản kê).

## 1. Tài sản và ranh giới tin cậy

| Tài sản | Ở đâu | Ai đọc được |
| --- | --- | --- |
| Refresh token tsudev.com (xoay vòng, 30 ngày) | Windows Credential Manager, mục `com.tsudev.cwico` / `tsudev-refresh-token` (DPAPI, theo người dùng Windows) | tiến trình chạy dưới cùng người dùng Windows |
| Access token (15 phút) | bộ nhớ tiến trình Rust | không ra đĩa, không vào web view |
| JWS quyền lợi + JWKS đã dùng để kiểm + mã cài đặt + mốc thông báo | `%LOCALAPPDATA%\com.tsudev.cwico\account.json` | không bí mật; JWS được kiểm lại chữ ký mỗi lần đọc |
| Dữ liệu máy (danh sách phần mềm, kết quả quét, nhật ký) | chỉ trên máy | không bao giờ gửi đi (ADR-0002 mục 1) |
| Khoá công khai bản kê (`kid` → 32 byte Ed25519) | hằng trong mã `cwico_core::integrity::keys` | công khai; không tệp/biến môi trường/tham số nào đổi được |
| Bản kê đệm + `.sig`, dấu `426` | `%LOCALAPPDATA%\tsudev-cwico\versions\` (`versions.cache`, `server-lock.json`) | không bí mật; người dùng sửa được ⇒ kiểm lại chữ ký mỗi lần đọc | <!-- TMNC-EXCEPTION: thư mục dữ liệu giữ nguyên (DL1) -->

Ranh giới: web view (UI) ⇄ lõi Rust qua IPC Tauri. Web view KHÔNG nhận token nào; lệnh `account_*` chỉ trả
`AccountView` (đăng nhập?, Pro?, `pro_until`, huy hiệu, số thiết bị). CSP của web view vẫn `connect-src 'self' ipc:` -
mọi lưu lượng tới tsudev.com đi từ Rust.

## 2. Mối đe doạ và biện pháp

| # | Mối đe doạ | Biện pháp | Kiểm chứng |
| --- | --- | --- | --- |
| T1 | **Giả mạo quyền lợi** - sửa `account.json` để tự bật Pro, hoặc JWS `alg: none` / HS256 ký bằng khoá công khai | JWS kiểm ES256 bằng JWKS tsudev.com, chọn khoá theo `kid`, chỉ nhận `alg` = ES256, `typ` = `tsu-ent+jwt`, khoá EC P-256; kiểm `iss`, `aud` = `tsucwico`, `exp`, `exp - iat` ≤ 7 ngày. Kiểm lại MỖI lần đọc cache. Sửa JWKS trong cache cũng vô ích với máy chủ đồng bộ (P3): máy chủ tự kiểm bằng JWKS của nó | `pro::jws::tests` (thân bị sửa, khoá khác, `kid` lạ, `alg` none/HS256, `typ` sai, P-384) |
| T2 | **Token bị đánh cắp** - mã độc cùng người dùng đọc Credential Manager | Ngoài phạm vi bảo vệ của app (cùng quyền người dùng = thua sẵn); hạn chế thiệt hại: refresh token xoay vòng (dùng lại token cũ ⇒ tsudev.com thu hồi cả grant), access token 15 phút chỉ trong bộ nhớ, scope tối thiểu `openid tsudev.entitlements` - chỉ đọc được trạng thái Pro, không đọc dữ liệu máy. Đăng xuất gọi `revocation` rồi xoá cục bộ. DPoP (gắn khoá thiết bị) bật khi tsusync hỗ trợ (tsusync ADR-0002 mục 3.2) | đọc mã `account.rs` |
| T3 | **Cổng loopback bị chiếm** - tiến trình khác nghe trước / bắt `code` | Bind `127.0.0.1:0` (cổng ngẫu nhiên do hệ điều hành cấp, không ra mạng); `state` 128 bit chống CSRF; PKCE S256 - `code` bắt được vô dụng nếu không có `code_verifier` (chỉ trong bộ nhớ); `nonce` kiểm trong `id_token`; `iss` ở callback phải bằng issuer (RFC 9207 - discovery báo hỗ trợ nên thiếu cũng từ chối), chặn mã từ máy chủ ủy quyền khác; nhận đúng MỘT request `/callback` rồi đóng cổng; đường khác ⇒ 404; hết 5 phút ⇒ huỷ | `pro::signin::tests` (RFC 7636 phụ lục B, `state` sai/thiếu, `iss` sai/thiếu, đường lạ, POST) |
| T4 | **Chuyển hướng giả mạo / client khác** | `redirect_uri` loopback đăng ký trên máy chủ (tsumind#339: `localhost` / đường khác ⇒ 400); `id_token` kiểm `iss`, `aud` = `tsucwico` (mảng chỉ một phần tử), `nonce`, `exp` | `pro::jws::tests::id_token_*` |
| T5 | **Máy chủ / mạng giả** (MITM) | HTTPS bắt buộc (`https_only`), rustls + kho chứng chỉ hệ thống, không theo chuyển hướng (307 không mang `code`/token đi nơi khác). Điểm cuối OIDC đọc từ discovery `https://tsudev.com/oidc/.well-known/openid-configuration` (AUTH_AND_ACCOUNT 2.1), chỉ sau cú bấm Đăng nhập hoặc khi đã đăng nhập; tài liệu bị từ chối cả khối nếu `issuer` khác hoặc bất kỳ điểm cuối nào không phải `https://tsudev.com/...` (không cổng lạ, không userinfo) hoặc thiếu PKCE S256. Trang tài khoản/xoá/khiếu nại là enum cố định trong lõi - web view không truyền URL nào | `pro::discovery::tests`, đọc mã |
| T6 | **Lộ dữ liệu khi chưa đăng nhập** | Không có refresh token ⇒ `account_refresh` trả ngay, 0 request; mã cài đặt chỉ sinh khi gọi quyền lợi lần đầu sau đăng nhập | đo proxy (mục 3) |
| T7 | **Liệt kê thiết bị** | `X-Tsu-Installation` là 128 bit ngẫu nhiên (AUTH_AND_ACCOUNT 14.3), không suy từ phần cứng; app chỉ nhận về `devices_30d` (một con số) | `pro::tests::installation_id_*` |
| T8 | **Đồng hồ máy bị chỉnh** | `iat` ở tương lai > 60 giây ⇒ từ chối; mốc thông báo ở tương lai ⇒ coi như chưa hiện; hết kỳ báo theo `pro_until` của JWS mới nhất | `pro::tests`, `pro::renewal::tests` |
| T10 | **Hiển thị sai trạng thái tài khoản** | `status`/`status_reason` chỉ đọc từ JWS quyền lợi đã kiểm chữ ký; app không tự suy luận vi phạm, không tự chặn tính năng (chỉ hiện huy hiệu + lý do + Khiếu nại); giá trị lạ ⇒ không hiện | `pro::tests::claims_carry_*`, `only_states_*` |
| T9 | **Dùng lại biên nhận / vượt hạn mức** | Không áp dụng ở app: biên nhận chỉ xác minh ở tsudev.com (PRODUCT_POLICY 7.4); hạn mức do TsuMIND Sync (P3) | - |
| T11 | **Giả bản kê** - MITM, DNS giả hoặc sửa `versions.cache` để khoá hay mở app theo ý kẻ tấn công | Ed25519 (`ring`) trên `b64url(header).b64url(byte tải về)` TRƯỚC khi parse JSON; chỉ `alg = EdDSA`, `kid` có trong bảng ghim lúc dựng (không tải JWKS lúc chạy); trần 256 KiB/1 KiB; HTTPS tới host cố định, không theo chuyển hướng; bản đệm kiểm lại đầy đủ mỗi lần đọc. Khoá nghi lộ gỡ khỏi bảng ngay bản phát hành sau khi máy chủ chuyển ký (HD-0198). `url` của bản kê chỉ mở được khi nằm trong `ALLOWED_UPDATE_URLS` | `integrity::manifest::tests`, `integrity::keys::tests`, `integrity::tests::update_urls` |
| T12 | **Phát lại bản kê cũ** - đưa lại bản kê hợp lệ nhưng cũ (chưa có bản mới) để tránh bị khoá | `issued_at` phải ≥ bản đệm; `expires_at - issued_at` ≤ 7 ngày và `now < expires_at` ⇒ bản cũ hết hạn trong tối đa 7 ngày; cổng thật là `426` ở máy chủ (Kerckhoffs - app OPEN không giấu được logic) | `integrity::manifest::tests` (phát lại, cửa sổ > 7 ngày, hết hạn) |
| T13 | **Khoá oan** - mạng lỗi, bản kê hỏng, đồng hồ lệch, kênh khác hay bản tự dựng làm người dùng mất quyền dùng app | Mọi lỗi ⇒ mở (chỉ khoá khi bản kê đã qua chữ ký hoặc `426` thật); chỉ so `latest` của ĐÚNG sản phẩm + kênh mình; phiên bản ngoài khuôn ⇒ không kiểm; dấu `426` gắn phiên bản đang chạy, hết hạn 24 giờ, dấu tự nhận > 24 giờ bị bỏ; không cắt ngang lần gỡ đang chạy; modal luôn còn **Xuất dữ liệu** | `integrity::tests`, `integrity::store::tests`, `ui/test/gate.test.mjs` |
| T14 | **CLI lách cổng** - dùng `cwico` để gỡ khi app đã bị khoá | CLI không gọi mạng; đọc chung thư mục `versions` của app, kiểm lại chữ ký; biết có bản mới ⇒ từ chối `remove --apply` với mã thoát 3, lệnh chỉ đọc vẫn chạy. Xoá bản đệm thì mở lại được - chấp nhận (cổng chống dùng bản cũ vô tình, không phải ranh giới bảo mật; bảo vệ thật là `426` ở máy chủ) | `crates/cwico-cli/tests/version_gate.rs`, `integrity::tests::offline_gate_*` |
| T15 | **Thay bộ cài giữa lúc kiểm và lúc chạy (TOCTOU, leo thang quyền)** - bộ cài cập nhật chạy với quyền quản trị (cài theo máy, ADR-0004); `tauri-plugin-updater` `install()` ghi gói vào `%TEMP%` của người dùng rồi mới chạy ⇒ mã độc quyền thường thay tệp trong khe đó là có quyền quản trị | App KHÔNG gọi `install()`/`download_and_install`. "Cập nhật ngay" mở lại chính app (ở Program Files) bằng `runas` kèm `--cap-nhat` - một UAC; tiến trình nâng quyền tự tải, kiểm lại chữ ký bằng khoá ghim (`cwico_core::selfupdate`), ghi gói vào `<thư mục cài>\updates\` (chỉ khi thư mục cài nằm trong Program Files theo known folder HKLM; thư mục `updates` tạo lại với DACL bảo vệ chỉ SYSTEM + Administrators, không kế thừa ACL thư mục cài; từ chối reparse point), mở lại tệp chặn ghi/xoá, băm SHA-256 qua chính handle đó, chạy bộ cài khi còn giữ handle với `TEMP`/`TMP` = `updates\tmp` (DLL plug-in NSIS cũng ở thư mục chỉ quản trị ghi). Thư mục cài ngoài Program Files ⇒ không tự cập nhật, chỉ **Tải thủ công**; bản `--cap-nhat` mà không được nâng quyền (UAC tắt) ⇒ dừng, không mở lại lần nữa. Rủi ro còn lại: cài vào thư mục con ACL yếu của Program Files thì chính `cwico.exe` đã thay được (có từ trước, không do luồng này) | `tests/selfupdate.rs` ca (a), (b), (e), `a_linked_staging_folder_is_refused`; phần Windows (known folder, `runas`, handle) kiểm tay trên Windows Sandbox (PLAN HD-0073) |
| T16 | **Hạ cấp / phát lại gói cũ** - `latest.json` (không ký) bị sửa ghép số phiên bản mới với gói + chữ ký thật của bản CŨ | `plugins.updater.requireSignedVersion: true` (plugin) + `verify_package` (app): `version:` trong trusted comment của chữ ký (đã kiểm chữ ký toàn cục) phải BẰNG phiên bản công bố và LỚN HƠN bản đang chạy; thiếu `version:` ⇒ từ chối | `tests/selfupdate.rs` ca (c), (d), (f); `the_pinned_key_in_tauri_conf_decodes` giữ cờ bật |

## 3. Đo "chưa đăng nhập ⇒ không dữ liệu người dùng nào tới tsudev.com"

Trên Windows: chạy app qua proxy ghi lại (Fiddler / mitmproxy, `HTTPS_PROXY`), không bấm Đăng nhập, mở đủ 4 tab, quét
một lần. Kỳ vọng (từ INT1, ADR-0003): đúng ba request - kiểm tra cập nhật tới
`github.com/tsumind-org/tsucwico/releases/latest/...`, và `GET tsudev.com/.well-known/tsudev/versions.json` + `.sig`
ngoài header chung của HTTP (`accept`...) chỉ thêm `User-Agent` + `X-Tsu-App: tsucwico/<phiên bản>/<kênh>` (không cookie, không `Authorization`, không
`X-Tsu-Installation`, không thân). KHÔNG request nào khác tới `tsudev.com`. CLI `cwico`: 0 request. Kết quả ghi vào phiếu `logs/handover/20261119-PRO1_*` mục 7.

## 4. Rà soát bảo mật P2 (21/11/2026)

- [x] Không token nào đi qua IPC hay vào `localStorage`.
- [x] Refresh token chỉ trong Credential Manager; xoay vòng được lưu NGAY khi nhận, trước mọi bước có thể lỗi;
  làm mới được tuần tự hoá (khoá `tokens`) để hai lần làm mới song song không dùng lại cùng một token.
- [x] `invalid_grant` khi làm mới ⇒ xoá token cục bộ, app chạy như bản miễn phí, không báo lỗi chặn.
- [x] Lệnh mở trình duyệt không nhận URL từ web view (`open_pro_page`, đăng nhập dựng URL trong Rust).
- [ ] Đo proxy mục 3 trên Windows thật (👤 hoặc phiên có máy Windows).
- [ ] Đăng nhập đầu cuối với tài khoản thật: token ⇒ `/api/me/entitlements` ⇒ JWS `aud` = `tsucwico`.

## 5. Rủi ro chấp nhận (rà quét RQ1, 14/12/2026)

| Cảnh báo | Lý do chấp nhận | Gỡ khi |
| --- | --- | --- |
| Dependabot #19-#21 `css-what` < 8.1.0 (trung bình), `website/package-lock.json` | Chỉ ở công cụ dựng website (`astro` → `svgo` 4.1.0 → `css-select` 6 → `css-what` 7). `svgo` chỉ xử lý SVG trong chính repo lúc build - không đầu vào không tin cậy, không chạy ở app hay trang đã triển khai. Bản vá là major `css-what` 8; ép `overrides` major vượt `css-select` ^7 có thể làm hỏng tối ưu SVG im lặng. | `svgo` nâng `css-select` 7 (dùng `css-what` ^8) ⇒ Dependabot tự đề xuất |
| `cargo audit` unmaintained: `chrono` (RUSTSEC-2026-0543), `proc-macro-error` (2024-0370), `zbus_names`/`zvariant`/`zvariant_derive` (2026-0370..0372) | Không lỗ hổng, không có bản thay thế được bảo trì ở phiên bản phụ thuộc hiện tại; đến từ Tauri/wry và cây dựng. 0 lỗ hổng (`cargo audit` 14/12). Bản yanked (`serde*` 1.0.229, `ecdsa` 0.17.0, `pin-project-lite` 0.2.17) đã nâng lên bản vá ở PR #162. | Tauri/upstream nâng phụ thuộc |
| `cargo audit` unsound: `glib` 0.18.5 (RUSTSEC-2024-0429) | Chỉ ở cây GTK Linux của Tauri (`gtk`, `gio`, `webkit2gtk`...); bản phát hành chỉ Windows (ADR-0009 dừng Linux) nên không vào gói người dùng; mã repo không gọi API `glib`. | Tauri chuyển `gtk-rs` 0.20+ |
| Scorecard `FuzzingID` (#25, trung bình) | **Chưa đạt, không chấp nhận lâu dài**: chưa có fuzz cho mã đọc dữ liệu không tin cậy (bản kê/chữ ký `integrity`, `latest.json`, `.tsubak`, phân tích registry/tệp). Có test đơn vị + test thuộc tính hạn chế. Việc gỡ ghi ở hàng đợi STATE (`FUZZ1`). | Thêm `cargo-fuzz` cho `cwico-core` + job CI ⇒ Scorecard tự đóng |
| Scorecard `CodeReviewID`, `BranchProtectionID` | Không dismiss (phiếu RQ1 mục 2.4). Ruleset `main` đã 1 người duyệt + 0 bypass; còn thiếu `required_status_checks` - ruleset do phiên điều phối áp (ADR-0011 mục 2.4). | Điều phối thêm luật `required_status_checks` |
