# PLAN.md - Kế hoạch theo Phase

> Nguồn sự thật cho việc đang làm (AGENT_PROTOCOL 4.2). Một ngữ cảnh làm một Phase; xong Phase thì đánh `[x]`, cập nhật
> `logs/STATE.md`, commit, rồi dừng.

## INT1 - Toàn vẹn ứng dụng: cổng phiên bản (ADR-0003)

Phiếu `logs/handover/20261125-INT1_*.md`, chuẩn `.standards/docs/APP_INTEGRITY.md` v1.0.0. Thiết kế: `docs/adr/0003-*.md`.

## Phase INT1-0 - ADR + kế hoạch

- [x] ADR-0003 (quyết định chủ dự án 27/11/2026: mọi người dùng, cả `latest.json` lẫn bản kê)
- [x] `docs/PLAN.md` chia Phase

Nghiệm thu: ADR + PLAN gộp vào `main`, `check-standards.sh` đạt.

## Phase INT1-1 - Lõi `cwico_core::integrity` (thuần Rust, test được trên Linux)

- [x] Phụ thuộc `ring` (đã có trong `Cargo.lock`) cho `cwico-core`; bảng khoá ghim `tsu-versions-2026` + test đối chiếu
  JWKS mẫu `data/versions/jwks.json`
- [x] Kiểm `.sig` + bản kê theo ADR-0003 mục 4 (thứ tự, trần kích thước), parse sau khi chữ ký đạt
- [x] Quyết định khoá: kênh của mình, so `Release::parse_name`, sản phẩm/kênh vắng, phiên bản tự dựng
- [x] Chọn kênh từ đường dẫn tệp chạy (`scoop`/`github`), header `X-Tsu-App`
- [x] Dấu `426` (`server-lock.json`: phiên bản, hết hạn 24 giờ) - đọc/ghi thuần, không mạng
- [x] Test mục 6 APP_INTEGRITY: chữ ký sai, `kid` lạ, `alg` khác, hết hạn, cửa sổ > 7 ngày, `issued_at` cũ hơn đệm,
  có bản mới ⇒ khoá, kênh khác mới hơn ⇒ không, sản phẩm vắng ⇒ không, bản thử < bản chính, quá kích thước; khoá thử
  sinh từ seed cố định CHỈ trong test; vector vàng = bản kê production thật tải ngày 27/11/2026
- [x] Gia cố `[profile.release]` (ADR-0003 mục 12)

Kết quả 01/12/2026: `crates/cwico-core/src/integrity/` (`keys`, `manifest`, `store`, `mod`), 43 test; vector vàng
`data/versions/versions-20261127.json` (bản tsudisk ghim) + `versions-20261201.json` (có mục `tsudisk`). Thêm so với kế hoạch:
đệm bản kê `store::Store` (một tệp `versions.cache`, đổi tên nguyên tử - app và CLI cùng dùng) và `allowed_update_url`
(danh sách host cho nút Cập nhật ngay, gồm `tsumind-org` + `tsudev-org` TMNC-EXCEPTION) - INT1-2/INT1-4 chỉ còn gọi.

Nghiệm thu: `cargo test -p cwico-core`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` đạt; PR gộp.

## Phase INT1-2 - App (Rust): tải, đệm, `X-Tsu-App`, `426`/`403`, Xuất dữ liệu

- [x] `app/src-tauri/src/integrity.rs`: client riêng (HTTPS, không chuyển hướng, 5 giây, trần kích thước), đệm ghi
  nguyên tử, chạy song song với `update::check`; `UpdateStatus` thêm nguồn khoá (`github`/`manifest`/`server`), `latest`,
  `url`, kênh
- [x] `account.rs`: `X-Tsu-App` mặc định; `426` ⇒ dấu khoá; `403 untrusted_client` ⇒ trạng thái không chính thức
- [x] Lệnh `open_update` (không nhận URL; chỉ `url` đã kiểm, host trong danh sách cho phép) + lệnh Scoop
- [x] Lệnh `export_data`: hộp thoại lưu phía Rust, `.tsubak` (zip) + `manifest.json` SHA-256; test nội dung gói (không
  có token/`account.json`)

Nghiệm thu: build `cwico-app` (mock trên Linux), test lõi + test gói xuất đạt; PR gộp.

Kết quả 01/12/2026: `app/src-tauri/src/integrity.rs` (client riêng 5 giây, `https_only`, không chuyển hướng, trần
256 KiB/1 KiB đọc theo khúc; `.json` + `.sig` song song với nhau và với `update::check`; dấu `426` thắng mọi nguồn khác;
`Signals` dùng chung với `account.rs`), `UpdateStatus` thêm `lockSource`/`latest`/`url`/`channel`/`unofficial`. `account.rs`:
`X-Tsu-App` mặc định, mọi phản hồi qua `screen` (`426` ⇒ dấu 24 giờ + `update_required`; `403 untrusted_client` ⇒
`unofficial`; `403` khác như cũ). Lệnh `open_update` (Scoop ⇒ trả lệnh; GitHub ⇒ `url` đã kiểm hoặc `RELEASES_URL`),
`export_data` (`tauri-plugin-dialog` chỉ gọi từ Rust, không cấp capability cho web view) + lõi `cwico_core::export`
(zip lưu thẳng, loại `account.json`/token/khoá/`.tmp`/`.env`, cài đặt từ web view lọc theo danh sách trắng, ghi qua
`.partial` rồi đổi tên). Test: 5 lõi xuất + 8 app. **UI chưa đổi** (INT1-3): `UpdateGate` hiện vẫn chỉ có nút cài gói, nên
KHÔNG phát hành bản nào giữa INT1-2 và INT1-3 (khoá do bản kê/`426` sẽ không có gói để cài).

## Phase INT1-3 - Giao diện: modal khoá, modal không chính thức, kiểm định kỳ

- [x] `UpdateGate` nguyên văn 2.2 vi/en, đúng hai nút, `role="dialog"` + `aria-modal` + bẫy focus + chặn Esc; bỏ nút
  ngôn ngữ trong cổng
- [x] `UnofficialNotice` nguyên văn 2.3 (Tải bản chính thức + Xuất dữ liệu)
- [x] Kiểm lại mỗi 6 giờ + khi cửa sổ kích hoạt lại sau ≥ 30 phút; chờ RunPanel xong mới hiện
- [x] Nút Xuất dữ liệu ở Giới thiệu/Cài đặt; `?preview=lock|unofficial` cho ảnh chụp
- [x] Test UI (nguyên văn, hai nút) + axe-core Sáng/Tối vi/en 0 lỗi

Nghiệm thu: `npm run build`, `npm test`, axe 0 lỗi; PR gộp.

Kết quả 01/12/2026: `ui/src/gate.ts` (nguyên văn + lịch kiểm, 10 test `ui/test/gate.test.mjs`), `GateScreen` dùng chung
(toàn màn, `role="dialog"` + `aria-modal`, bẫy focus, nuốt Esc, logo không là liên kết ⇒ toàn trang đúng 2 điều khiển),
lệnh Rust `open_download_page` (URL cố định `DOWNLOAD_URL`), lỗi `update_required`/`untrusted_client` của lệnh tài khoản
⇒ kiểm lại ngay. `website/scripts/check-app-gate.mjs` (CI job Front end): 8 lượt lock/unofficial × Sáng/Tối × vi/en đạt,
axe 0 lỗi. Bỏ `releaseNotes.ts` + ghi chú phát hành trong cổng (nội dung cổng chỉ nguyên văn 2.2).

## Phase INT1-4 - CLI + tài liệu

- [x] CLI đọc bản đệm + dấu `426` (ADR-0003 mục 11): chặn lệnh ghi, mã thoát riêng, test - ✅ 14/12: lõi
  `offline_gate`/`lock_body_vi`/`update_hint_vi`, `CLI_EXIT_UPDATE_REQUIRED = 3`; `remove --apply` bị từ chối, lệnh đọc
  chỉ cảnh báo, `info --json` có `versionGate`; 6 test lõi + 4 test tích hợp `crates/cwico-cli/tests/version_gate.rs`
- [x] SECURITY.md cam kết 1, `docs/THREAT_MODEL.md` (mục 3 + mối đe doạ mới: giả bản kê, phát lại, khoá oan), ADR-0002
  mục 1, trang riêng tư website, README/CHANGELOG - ✅ 14/12: T11-T14; trang `/bao-mat/` lấy nguyên văn SECURITY.md,
  `/dong-lenh/` ghi mã thoát 3; chính sách riêng tư chung ở `tsumind.com/privacy` (không thuộc repo này)

Nghiệm thu: test CLI đạt, `check-standards.sh` + `check-central-login.sh --strict` đạt; PR gộp.

## Phase INT1-5 - Phát hành: nâng `latest` theo kênh + gia cố dựng

- [x] `release.yml`: `--remap-path-prefix` - ✅ 14/12/2026: workspace + CARGO_HOME, bước `tools/check_build_paths.py` chặn app/CLI còn đường dẫn máy dựng (test `tools/test_check_build_paths.py` trong CI); dựng thử run 49249211712 đạt 2/2
- [x] `.github/workflows/kenh-phat-hanh.yml` (ADR-0003 mục 13), ghim SHA action, quyền tối thiểu - ✅ 14/12/2026: Publish / 6 giờ / tay, `app-integrity.json` (github + scoop), bản sao `scripts/nang-ban-ke.py` (bộ quy ước v13.89.0 - xoá khi đồng bộ bộ quy ước), lỗi ⇒ Issue; zizmor 0, chạy thử `--dry-run` đúng (nháp ⇒ không nâng)
- [x] 👤 tạo Environment `versions` + secret `TSU_VERSIONS_TOKEN` - ✅ 27/11/2026 (cách A; secret tạo 09:26 UTC, chính sách `branch main` + `tag v*`, không reviewer, không có ở mức repo)

### Cách tạo Environment `versions` + secret `TSU_VERSIONS_TOKEN`

Nguồn giá trị: biến `VERSIONS_RAISE_TOKEN` trong `~/.config/tsudev/keys/tsu-versions-2026.env` (KEY=VALUE, 600). Bẫy:
tên biến nguồn KHÁC tên secret. Không in giá trị ra màn hình, không dán vào chat/tệp git.

**Cách A - dòng lệnh (gõ trong Claude Code với tiền tố `!`, hoặc terminal WSL):**

```bash
R=tsumind-org/tsucwico
# 1. Environment chỉ cho nhánh/thẻ khai báo
gh api -X PUT repos/$R/environments/versions \
  -F 'deployment_branch_policy[protected_branches]=false' \
  -F 'deployment_branch_policy[custom_branch_policies]=true'
# 2. Cho phép nhánh main (workflow_dispatch/schedule) + thẻ v* (phát hành)
gh api -X POST repos/$R/environments/versions/deployment-branch-policies -f name=main -f type=branch
gh api -X POST repos/$R/environments/versions/deployment-branch-policies -f name='v*' -f type=tag
# 3. Secret: nạp biến trong subshell, truyền qua biến, không in
( set -a; . ~/.config/tsudev/keys/tsu-versions-2026.env; set +a
  gh secret set TSU_VERSIONS_TOKEN --env versions --repo $R --body "$VERSIONS_RAISE_TOKEN" )
# 4. Kiểm (chỉ tên + chính sách, không giá trị)
gh api repos/$R/environments/versions/secrets --jq '.secrets[].name'
gh api repos/$R/environments/versions/deployment-branch-policies --jq '.branch_policies[] | "\(.type) \(.name)"'
```

Kỳ vọng bước 4: `TSU_VERSIONS_TOKEN`; `branch main`, `tag v*`.

**Cách B - giao diện web:** github.com/tsumind-org/tsucwico ⇒ **Settings** ⇒ **Environments** ⇒ **New environment**,
tên `versions` ⇒ **Configure environment** ⇒ mục **Deployment branches and tags** chọn **Selected branches and tags** ⇒
**Add deployment branch or tag rule**: Ref type **Branch**, pattern `main`; thêm lần nữa: Ref type **Tag**, pattern `v*`
⇒ mục **Environment secrets** ⇒ **Add environment secret**: Name `TSU_VERSIONS_TOKEN`, Value = giá trị
`VERSIONS_RAISE_TOKEN` (mở tệp bằng trình soạn thảo trên máy, chép phần sau dấu `=`, không kèm dấu nháy/xuống dòng) ⇒
**Add secret**. Không bật "Required reviewers" (workflow chạy theo lịch sẽ treo chờ duyệt). Không đặt secret này ở mức
repo hay Environment khác (tiền lệ tsudisk #90: chỉ ở `versions`).
- [x] Cập nhật bảng mục 3 phiếu INT1 (hàng tsucwico), DoD APP_INTEGRITY mục 8 - ✅ 14/12/2026

Nghiệm thu: workflow chạy `workflow_dispatch` khô (không token ⇒ dừng sạch); thử thật trên Windows (👤): nâng `latest` ⇒
bản cũ hiện modal khoá; Xuất dữ liệu mở được trên máy khác.

## TM7 - Đổi tên TsuDEV → TsuMIND (phiếu `logs/handover/20261130-TM7_*.md`, TMD1, DL1)

Đã xong ngoài Phase: B11 URL GitHub `tsumind-org` (#132), ACC1R, TMD1 gắn `cwico.tsumind.com` song song.

## Phase TM7-A - Chữ hiển thị + định danh code (B0-B7, B9)

- [x] B0 sync quy ước bản mới nhất; B1 kiểm kê (`NAMING_LEGACY=full .standards/scripts/check-naming.sh`); B2 `allowlist-legacy.txt`
- [x] B3 chữ hiển thị (UI vi/en, README, website, tài liệu) `TsuDEV` → `TsuMIND`, `Tsu Cwico` → `TsuCwico` (TMNC-EXCEPTION: trích tên cũ)
- [x] B4 định danh code; khoá localStorage `tsudev.pagesize.*` đọc cũ/ghi mới + test
- [x] B5 logo/favicon TsuMIND (`BRAND_ASSETS.md` mục 16), giữ màu nhấn cwico; B6 đường dẫn máy cũ
- [x] B7 cổng `check-naming.sh` strict trong CI
- [x] B9 website: canonical/`og:url`/sitemap về `cwico.tsumind.com` qua MỘT chỗ cấu hình (host đã trả 200 - TMD1)

Tiến độ 14/12/2026 (nhánh `chore/tm7a-doi-ten`): bộ quy ước v13.92.0 (bỏ bản sao `scripts/nang-ban-ke.py`); cổng
`NAMING_STRICT=1` thoát 0 (allowlist 116 mẫu theo nội dung + 37 `TMNC-EXCEPTION`); dòng `tsu ?dev` ngoài logs/CHANGELOG
627 → 364 (còn lại: tên thẻ/tệp phát hành cũ, ID winget, thư mục dữ liệu DL1, host bản kê `tsudev.com` - B8/B10). (TMNC-EXCEPTION: trích tên cũ)
`DOWNLOAD_URL` → `cwico.tsumind.com/tai-ve/`; chuỗi cổng phiên bản theo APP_INTEGRITY mới (TsuMIND/tsumind.com);
xuất dữ liệu gộp cỡ trang khoá mới + cũ (`storedPageSizes`, test). Giữ tới B8: `productName` "Tsu Cwico", `com.tsudev.cwico`.
Rà độc lập #157: `publisher` giữ `TsuDEV` (khoá registry thư mục cài cũ) - đổi cùng `productName` ở B8; MSIX `DisplayName` (TMNC-EXCEPTION: trích tên cũ)
"TsuCwico" phải khớp tên đặt chỗ Partner Center khi làm P2-MSIX. ✅ Gộp #158 + #157 (14/12/2026). Ảnh chụp UI trên Windows: 👤 khi tiện.

Nghiệm thu: mục 6 phiếu TM7 (trừ B8/B10); PR riêng `chore(brand)`.

## Phase TM7-B8 - Định danh app + chuyển dữ liệu (DL1) - CHỜ

Điều kiện mở: chủ dự án chấp nhận đổi `identifier` (DL1 khuyến nghị giữ) VÀ Windows Sandbox chạy được bộ `tools/sandbox/`.

- [ ] `com.tsudev.cwico` → `com.tsumind.cwico`: chép lần chạy đầu hồ sơ WebView2 + `account.json`, đọc token Credential Manager cũ ghi mới
- [ ] Hook NSIS: một mục Add/Remove Programs sau nâng cấp; test nâng cấp từ 26.11.1901 (MSI + NSIS)

## Phase TM7-B10 - Updater + gói qua `*.tsumind.com` - CHỜ

Điều kiện mở: `cwico.tsumind.com` phục vụ được + TM9 của hệ. Winget `tsudev.cwico` → `tsumind.TsuCwico`; bản cầu nối cuối
phát qua URL cũ `tsudev-org/tsudev-cwico/.../latest.json` (tên bất khả xâm phạm).
- [ ] DP-0006: bộ sinh manifest `tsumind.TsuCwico` đã soạn (17/12/2026, `winget validate` đạt; không làm cầu nối theo HD-0217). Còn:
  nộp `microsoft/winget-pkgs` ở bản phát hành kế sau khi chủ dự án duyệt (G8); `Publisher` = `TsuMIND` trong bộ cài làm cùng B8.

## Tiếp nhận phiếu MỞ (lập 14/12/2026)

Thứ tự theo hạn chặn + bảo mật > đúng đắn > tốc độ. Phase id = mã phiếu chính (DP-0001). Phiếu gộp vào Phase khác ghi ở dòng
"Phiếu". Mỗi Phase xong: điền mục Kết quả các phiếu liên quan, đổi trạng thái, nhắn phiên điều phối.
Phiếu nằm ở Phase/việc đã có: HD-0029 ⇒ REL-TSU-1; DL1 ⇒ TM7-B8; DP-0006 ⇒ TM7-B10; RQ1 ĐÓNG; INT1 ⇒ đóng sau Publish đầu.

## Phase HD-0073 - Cài theo người dùng + cập nhật một chạm (HẠN 23/12/2026, sau đó chặn merge)

Phiếu: HD-0073, DP-0003, phần còn lại HD-0085. Cần Opus (đổi nơi cài + đường nâng cấp bản đã cài).
**Chủ dự án chốt 14/12/2026: GIỮ cài theo máy** (app tự mở lại bằng `runas` ⇒ cài theo người dùng = leo thang quyền, như XD-0059);
phiếu **XD-0066** ở bộ quy ước đề nghị mở mục 1A cho Tauri + nâng quyền theo yêu cầu. ADR-0004.

- [x] ADR-0004 (14/12): giữ `perMachine`, bỏ đích MSI; hook NSIS gỡ MSI cũ theo UpgradeCode (`MsiEnumRelatedProductsW` + `msiexec /x /qn`)
  + NSIS tên cũ, chuyển lối tắt vào `Start Menu\Programs\TsuMIND` ⇒ một mục Add/Remove Programs; dữ liệu giữ nguyên (DL1: không đổi
  `identifier` ở Phase này). Updater 2.10.1/2.14.1 lùi về khoá `windows-x86_64` khi thiếu `-msi` (đã đọc mã nguồn)
- [x] `tauri.conf.json`: `targets: ["nsis"]`, `startMenuFolder: "TsuMIND"`, updater `quiet`, bỏ khối `wix`; `release.yml`,
  `tools/winget-manifest.ps1` (`nullsoft`), `tools/apply_winget_manifest.py`, `packaging/package.json`, `RELEASING.md`, SECURITY/SIGNING/README,
  `tools/sandbox/` bỏ `.msi` (trang `/tai-ve/` không có MSI)
- [x] Biên dịch thử hook NSIS: `release.yml` chạy tay run 49306740592 + 49308992268 xanh, artifact chỉ `*-setup.exe` + `.sig`, winget `nullsoft` (#164 gộp 14/12, rà độc lập opus ĐẠT CÓ GHI CHÚ - đã sửa)
- [x] Bảng `INSTALL_LOCATIONS.md` mục 2-3 (chương trình, dữ liệu, bộ đệm/nhật ký, lối tắt) đối chiếu bản đang phát hành ⇒ `docs/ARCHITECTURE.md`
  mục 2 (14/12; lệch ⇒ TM7-B8, TM7-B10, XD-0066) + mục Kết quả DP-0003
- [x] Luồng "Cập nhật ngay" theo `APP_INTEGRITY.md` 2.7 + test 6 ca (a)-(f); `app-integrity.json`: `silent_update`, `update_gate.test`,
  `update_gate.silent_test` (`install_scope: "per-machine"` + `admin_required` đã khai 14/12). Kèm trả lời XD-0066 mục 2.3 (TOCTOU tệp tạm)
  **Thiết kế chốt 14/12 (bảo mật > tốc độ: CHẶN HẲN TOCTOU, không xin chấp nhận rủi ro như XD-0066 mục 2.3 đề nghị).** Đã đọc mã
  `tauri-plugin-updater` 2.14.1: `download()` kiểm chữ ký trên bộ nhớ ⇒ `install()` ghi `%TEMP%\<app>-<v>-updater-*\<app>-<v>-installer.exe`,
  đóng tệp rồi `ShellExecuteW("open")` ⇒ bộ cài theo máy bật UAC ⇒ mã độc quyền thường thay tệp trong khe đó = leo thang quyền.
  `requireSignedVersion` đang tắt ⇒ `latest.json` bị sửa ghép được số phiên bản mới với gói ký CŨ.
  - [x] `plugins.updater.requireSignedVersion: true` (chữ ký CI đã ghi `version:` - đã kiểm `.sig` của run 49308992268)
  - [x] Bỏ `download_and_install`. App chưa nâng quyền: "Cập nhật ngay" ⇒ mở lại chính nó bằng `runas` kèm cờ cập nhật (một UAC, tệp chạy
    ở Program Files). Tiến trình nâng quyền: `check` ⇒ `download` (tiến trình + Huỷ) ⇒ tự kiểm lại `version > hiện tại` ⇒ ghi gói vào
    `<thư mục cài>\updates\` (con của Program Files, ACL kế thừa chỉ quản trị ghi; xoá gói cũ trước; từ chối nếu là reparse point) ⇒ mở lại
    tệp chặn ghi/xoá (không `FILE_SHARE_WRITE|DELETE`), băm SHA-256 so với byte đã kiểm ⇒ `ShellExecuteW` bộ cài `/P /R /UPDATE` khi còn giữ
    handle (không UAC thứ hai) ⇒ thoát. Hook `NSIS_HOOK_POSTUNINSTALL` xoá `updates\`
  - [x] Lưu màn hình đang mở trước khi thoát, mở lại đúng màn (2.7 bước 4); lỗi ⇒ một câu + Thử lại + Tải thủ công (bước 5)
  - [x] Phần kiểm tách hàm thuần (test trên Linux): (a) hợp lệ ⇒ cài + lưu màn hình; (b) byte bị sửa ⇒ dừng, không tệp; (c) chữ ký sai ⇒
    dừng; (d) phiên bản <= hiện tại ⇒ dừng; (e) huỷ ⇒ về modal, không tệp tạm; (f) phiên bản ký ≠ phiên bản công bố ⇒ dừng
  - [x] `$PLUGINSDIR` của NSIS: nằm trong `$TEMP` ⇒ tiến trình nâng quyền đặt `TEMP`/`TMP` = `updates\tmp` cho bộ cài (thư mục chỉ quản trị ghi)
  - [x] Gửi phiếu bổ sung cho XD-0066 (bộ quy ước): `20261214_XD-0066-BS1_tsucwico-chan-toctou-updater-tauri.md`
  - Kết quả 14/12 (nhánh `feat/hd-0073-cap-nhat-mot-cham`): `cwico_core::selfupdate` + `tests/selfupdate.rs` 7/7, `cwico_win::selfupdate`
    (known folder Program Files, `ShellExecuteExW runas`), `update.rs` (`Flow` Huỷ, `--cap-nhat`), hook gỡ `updates\`, UI Huỷ/Thử lại/Tải
    thủ công + `resume.ts` (test UI 23/23, `check:app-gate` 8/8, axe 0 ở trạng thái tải/lỗi), THREAT_MODEL T15-T16. Phần Windows (UAC một
    lần, handle chặn ghi, bộ cài mở lại app) kiểm bằng CI Windows build + Sandbox (mục dưới)
- [x] `release.yml` chạy `.standards/scripts/check-install-update.sh` TRƯỚC bước tạo Release (8.1) - bước "Install and update gate"
- [x] `nang-ban-ke.py --channel tu-dong --version tu-release --dry-run` (HD-0085) chạy 14/12: cấu hình hợp lệ (`version_raise.repo` ghim),
  chốt chặn đúng - dừng mã 1 vì Release mới nhất còn khuôn thẻ cũ (26.11.10.2) / `v26.11.1901` còn nháp / Scoop còn 26.11.1002; dry-run
  "đạt" (mã 0) chỉ sau Publish đầu khuôn v3 (REL-TSU-1). Ruleset thẻ `v*` CHƯA có ⇒ phiếu `XD-0065-BS1` ở bộ quy ước
  (repo bộ quy ước, `logs/handover/20261214_XD-0065-BS1_tsucwico-ruleset-the-v.md`)
- [ ] ⏰ Sau Publish `v26.11.1901` (REL-TSU-1): chạy lại `nang-ban-ke.py --channel tu-dong --version tu-release --dry-run` ⇒ mã 0
- [ ] Thử nâng cấp trong Windows Sandbox (`tools/sandbox/`, đường `msi` + `nsis`) - 👤 nếu Sandbox chưa chạy được (phiếu SB1). Kèm kiểm
  luồng 2.7 (#167): một UAC, không cửa sổ bộ cài, `updates\` có DACL chỉ admin, app mở lại đúng tab; hộp UAC có hiện trước cửa sổ không
  (`hwnd` null) và WebView2 có mở được khi chuyển quyền thường ↔ nâng quyền
- [ ] Bộ quy ước xử lý XD-0066 ⇒ đối chiếu lại `admin_required`/cổng

Nghiệm thu: `check-install-update.sh` thoát 0 (phụ thuộc XD-0066); `check-standards.sh` hết 2 lưu ý cổng cài đặt; CI xanh; ADR-0004 gộp.

## Phase HD-0100 - Dữ liệu ở thiết bị: gỡ Pro/đăng nhập, khai đường mạng, modal ra ngoài app

Phiếu: HD-0100, NB1R (mức CAO), HD-0027 (đường OIDC hết áp dụng khi gỡ đăng nhập), PRO3. Cần Opus (gỡ xác thực, token Credential Manager).

- [x] Kiểm kê mọi đường mạng (`cwico-core` `integrity`/`pro`, `app/src-tauri` `integrity.rs`/`account.rs`, CLI, updater, website) ⇒ bảng
  vào mục Kết quả NB1R ✅ 17/12 #179
- [x] Gỡ Pro + đăng nhập: `cwico_core::pro` (loopback PKCE, JWS, entitlements), `account.rs`, `AccountPanel`, huy hiệu Pro, ✅ 17/12 #177
  `ProNotice`; lần chạy đầu bản mới XOÁ refresh token cũ trong Credential Manager + `account.json` (không để rác bí mật)
- [x] ADR-0002 sửa đổi (Pro bỏ hẳn), THREAT_MODEL bỏ T liên quan đăng nhập, SECURITY.md, `/privacy`/`bao-mat`: "không thu thập, không - ✅ phần mã/ADR/SECURITY.md 17/12 #177; CÒN trang quyền riêng tư website
  gửi dữ liệu; mạng chỉ để kiểm phiên bản/tải cập nhật"
- [x] Nút Ủng hộ chỉ ở Cài đặt + Giới thiệu, modal nguyên văn mục 3.7, liên kết `tsumind.com/ung-ho?app=tsucwico` ✅ 17/12 #177 (đổi thành "Đồng hành", HD-0227)
- [x] Modal xác nhận trước mọi lối ra ngoài app (mục 3.9: focus "Huỷ", Esc = Huỷ, không "Đừng hỏi lại") + test ✅ 17/12 #177 (logo là nút - rà độc lập)
- [x] `network-egress.json` từ mẫu, khai E1 (`versions.json`, `latest.json`) + E2 (tải gói đã ký); `check-network-egress.sh` đạt, thêm vào CI ✅ 17/12 #177
- [x] Test chế độ máy bay (đủ tính năng trừ kiểm cập nhật) ✅ 17/12 #177 (mức lõi + CLI trong `unshare -n`; UI chưa đo)
- [x] Website: bỏ khối Pro; HD-0027 ghi "không áp dụng - đã gỡ đăng nhập" + nhắn phiên `tsumind` ✅ 17/12 (WEB-0044, #179)

Nghiệm thu: `git grep` không còn `oidc`/`entitlements`/`signin` trong mã; test + CI xanh; cổng egress đạt; rà độc lập opus ĐẠT.

## Phase HD-0018 - Chỉ tiếng Việt (ADR-0021)

- [x] `ui/src/i18n.ts` chỉ còn chuỗi `vi`; bỏ dò ngôn ngữ hệ thống + mục chọn "Ngôn ngữ"; giá trị đã lưu `en` ⇒ coi như `vi`
- [x] CLI, chuỗi Rust hiển thị (nếu có bản EN), ghi chú phát hành, manifest winget/Scoop, README: chỉ tiếng Việt
- [x] Website: `lang="vi"`, không `hreflang`, không `/en` (đo: hiện không có - ghi kết quả)
- [x] PR riêng `refactor(i18n): chỉ giữ tiếng Việt (ADR-0021)`; ảnh vàng/axe chạy lại

Nghiệm thu: `git grep` không còn khối chuỗi `en`; test UI + `check:app-gate` xanh.

Kết quả 17/12: xong. Phát hiện ngoài phạm vi: CLI (`cwico-cli`) và một số thông báo engine còn viết cứng tiếng Anh ⇒ Phase VI1.

## Phase VI1 - Dịch chữ cứng tiếng Anh còn lại (CLI, thông báo engine)

- [x] `cwico-cli`: trợ giúp, tiêu đề bảng, thông báo sang tiếng Việt; mã máy đọc (`--json`, mã thoát) giữ nguyên
- [x] Cảnh báo/nhật ký của `cwico-core`/`cwico-win` hiện lên giao diện: tiếng Việt

## Phase UT1 - Nền tảng: Website → Windows x64; ẩn nền tảng đã dừng

Phiếu: UT1, HD-0179, KN5R, NN1.

- [x] Đo: không job macOS/iOS/Linux đóng gói, không ARM64 (14/12: không thấy) ⇒ ghi Kết quả; `bundle.targets` chỉ Windows x64
- [x] Danh sách nền tảng là MỘT mảng trong mã website/app; README, `/tai-ve/`, trang chủ bỏ nhắc Linux/macOS (đo 14/12: README,
  `noi-dung.ts`, `index.astro`, `tai-ve.astro`)
- [x] CI: `check-nen-tang-dung.py website/src ui/src/i18n.ts README.md`; `ci.yml` thêm `workflow_dispatch:`
- [ ] `docs/ARCHITECTURE.md` mục "Nền tảng" (ADR-0009 2.3); `docs/vi/PHAT-TRIEN.md` theo mẫu (vòng Debug x64)
- [x] Đổi danh sách nền tảng ⇒ phiếu `WEB`: không cần, sản phẩm vốn chỉ có Windows trên website

Nghiệm thu: `check-standards.sh` mục 5g/5j đạt, cổng nền tảng dừng đạt.

## Phase HH1 - Kế hoạch huy hiệu + huy hiệu "bản cũ"

Phiếu: HH1, HD4R, HD9R.

- [x] `## Kế hoạch huy hiệu` trong PLAN theo `CERTIFICATION.md` mục 3 (C1-C11; BP 16838; C4 "chưa - chỉ đường miễn phí"; C10/C11)
- [ ] Hồ sơ BP 16838: `homepage_url`/`repo_url` sang tên mới (`bp-url.cjs`), câu trả lời còn đúng
- [x] Website đạt `CERTIFICATION.md` 2.2 điểm 2 (`sitemap.xml`, `robots.txt` có `Sitemap:` tuyệt đối, title/description)
- [x] Huy hiệu bản cũ (`APP_INTEGRITY.md` 2.6), 25/12/2026: overlay thanh tác vụ, nhãn ở tiêu đề cửa sổ (ngoại lệ Tauri 2.6), logo trong app; app không có khay. Xem bằng mắt trên Windows cùng lượt phát hành kế;
  đếm `k` từ `recent` bản kê đã kiểm chữ ký; test k=0/1/≥2/thiếu `recent`; `app-integrity.json` `update_gate.badge`

Nghiệm thu: cổng 5e đạt, hết lưu ý "thiếu Kế hoạch huy hiệu".

## Phase HD-0157 - Logo/icon trọn vẹn + giao diện app chung

Phiếu: HD-0157, HD-0121, HD-0144.

- [x] Logo nguồn SVG/PNG nền trong suốt, không chữ thừa; rà `brand-assets.mjs` không cắt hình ở mọi cỡ; đủ lớp `.ico` 16-256, favicon,
  apple-touch, khay 16-64
- [x] CSS bỏ `border-radius`/`clip-path`/`mask` trên logo; CI `check-logo-nen.py ... --css`
- [ ] App theo `DESIGN_SYSTEM.md` 5.1 (`data-platform="desktop"`, nút gradient, kính mờ chỉ thanh đầu/menu/hộp thoại); làm cùng lần phát hành
  có sửa giao diện
- [ ] Ảnh chụp thật 390/1280 px Sáng/Tối + icon trên Windows (👤 phần Windows) ⇒ phiếu `WEB` cho `tsumind-org/tsumind`

Nghiệm thu: `check-logo-nen.py` đạt; ảnh vàng cập nhật; axe 0.

## Phase HD-0007 - Cổng tên TsuMIND chặt

Đo 14/12: cổng `NAMING_LEGACY=full NAMING_STRICT=1` ĐÃ chạy trong CI (TM7-A), `allowlist-legacy.txt` có; còn rà miền cũ ở website.

- [x] Website: các URL miền cũ còn lại (`security.txt`, `wrangler.jsonc`, `noi-dung.ts`, `tin-cay.ts`, `security.astro`) - đổi sang
  `tsumind.com` khi địa chỉ mới trả 200; chỗ phải giữ (route 301, URL lịch sử) khai trong `allowlist-legacy.txt`
- [x] Điền Kết quả HD-0007, đóng phiếu

## Phase DP-0005 - Tuyên bố liên tục khoá ký

- [x] Kiểm kê khoá ký tự quản (updater Tauri/minisign, khoá bản kê ghim chỉ là khoá công khai của hệ)
- [x] (tệp và chữ ký trả 200 ở `tsumind.com` 25/12/2026) `docs/key-continuity/tsucwico.json` (khoá CÔNG KHAI từ bản đã phát hành, `--van-tay`), ký trong CI theo
  `templates/lien-tuc-khoa/ky-tuyen-bo-tauri.yml`; `kiem-lien-tuc-khoa.py` thoát 0 ⇒ phiếu `WEB`
- [x] KHÔNG xoay/đổi khoá ký

## Phase KU1 - Đổi khoá ký cập nhật sang 2026B (ADR-0006, HẠN 31/03/2027)

- [x] Sinh khoá, ghim vào app, ký hai kênh trong CI
- [ ] Ký tuyên bố `v: 2`, đưa chữ ký vào repo, `tsumind.com` phục vụ tuyên bố mới
- [ ] Thử nâng cấp trên Windows từ 26.11.1002 và 26.8.1901, 👤 Publish bản đầu ghim khoá mới
- [ ] Nâng cấp thật đạt lên bản kế, rồi đóng băng kênh cũ (ADR-0006 bước 4). Trước 31/03/2027 chưa xong thì ký lại tuyên bố với ngày mới

Nghiệm thu: bản cũ nhất đã phát hành nâng cấp được tới bản mới nhất; secret khoá cũ đã gỡ khỏi Environment.

## Phase TK1 - Token nền tảng theo ADR-0003/ADR-0031

- [x] (chỉ còn hai secret ở Environment `production`) Liệt kê chỗ đọc token (grep TÊN tệp/biến); xếp tầng, ghi `AGENTS.md` B.1 "Token nền tảng"
- [x] Gỡ `scripts/deploy-website.sh` (25/12/2026): website chỉ triển khai qua CI, không còn nơi nào đọc token trên máy
- [x] (chạy mỗi lần gộp) Đích tầng 0: workflow deploy website khi merge `main` (`environment: production`, secret Environment, action ghim SHA)
- [ ] Sổ hạn: mỗi token dùng có dòng trong `so-han.tsv`; thiếu token ⇒ việc 👤 trong STATE kèm tầng + nhóm quyền

## Phase FUZZ1 - Fuzz cho mã đọc dữ liệu không tin cậy

Xem hàng đợi STATE. Cần Opus.

- [x] `cargo-fuzz`, 5 đích (25/12/2026): bản kê + chữ ký, gói cập nhật, đích xoá, lệnh gỡ, tên đọc từ registry. `.tsubak` chỉ được ghi ra, app không đọc nên không có đích
- [x] Job CI fuzz ngắn mỗi PR + dài theo lịch; corpus nhỏ trong repo
- [x] THREAT_MODEL mục 5 bỏ dòng `FuzzingID`

Nghiệm thu: Scorecard `FuzzingID` đóng.

## Phase HD-0057 - Đóng phiếu quy trình

Phiếu không cần mã sản phẩm, chỉ đo + điền Kết quả: AM1, HD3, KN9R, HD-0057, DP-0001, DP-0002, CT0, V1, WR1-CWICO, SEC3, GH1, NN1
(phần quy trình), `20261114-01`, `20261116-01`.

- [x] Gỡ ghi chú "chờ chủ dự án duyệt" có gốc ADR-0014/0015/0020/0023 ở `AGENTS.md`/STATE/PLAN (giữ 4 rào chắn); dòng bản quyền
  tên cũ ⇒ `TsuMIND` ở `LICENSE`/`NOTICE`/siêu dữ liệu (đo 14/12: `LICENSE` không còn tên cũ)
- [ ] Bước 👤 trong STATE phân nhóm A/B/C (ADR-0014 2.5): nhóm A tự làm
- [ ] Ruleset đổi tên `main-protection`/`release-tags` (chỉ trường `name`, phiên điều phối nếu thiếu quyền ⇒ phiếu `XD`)
- [ ] `tsu-phieu kiem` đạt; `tsu-phieu don --kiem` rồi dọn phiếu đóng; dọn nhánh remote đã gộp (đo 14/12: nhiều nhánh `chore/*` cũ)
- [ ] Điền Kết quả + đổi trạng thái từng phiếu, nhắn phiên điều phối

## Kế hoạch huy hiệu

| Mã | Huy hiệu | Trạng thái | Hồ sơ | Hạn | Người làm |
| --- | --- | --- | --- | --- | --- |
| C1 | OpenSSF Best Practices | đạt passing (id 16838) | https://www.bestpractices.dev/projects/16838 | sửa `homepage_url` còn miền cũ | agent, 👤 đăng nhập |
| C2 | OpenSSF Scorecard | đang chạy, fuzz thêm 25/12/2026 | `.github/workflows/scorecard.yml` | theo lịch | agent |
| C3 | Chữ ký, chứng thực, SBOM của bản phát hành | theo `release.yml` | `.github/workflows/release.yml` | mỗi bản | agent |
| C4 | Microsoft Store | chưa (chỉ đường miễn phí) | - | sau bản có khoá cập nhật mới | 👤 + agent |
| C5 | winget / Scoop | chưa (DP-0006) | `packaging/` | cùng bản phát hành kế | agent |
| C6 | Ký mã SignPath | chưa | - | khi đủ điều kiện | 👤 |
| C7 | WDSI báo nhầm | chưa có báo nhầm | - | khi bị gắn cờ | agent, 👤 đăng nhập |
| C9 | Search Console + Bing (Domain `tsumind.com`) | website đạt mục 2.2 | `website/public/robots.txt` | - | phiên điều phối |
| C10 | Nhãn hiệu | không áp dụng: có phí (nguyên tắc chi phí 0) | - | - | - |
| C11 | Quyền tác giả | không áp dụng: có phí (nguyên tắc chi phí 0) | - | - | - |

## Phase NN1 - Phần website và tài liệu còn thiếu (phiếu NN1)

**Nghiệm thu**: các trang trả 200 trên bản thật; `check-standards.sh` đạt.

- [x] Trang chủ có khối câu hỏi thường gặp.
- [x] Trang `/privacy/` và `/terms/` riêng của sản phẩm; chân trang trỏ về trang riêng (chủ dự án duyệt nội dung 25/12/2026).
