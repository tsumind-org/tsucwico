# ADR-0006: Xoay khoá updater qua một bản chuyển tiếp

- **Trạng thái**: chấp nhận, 23/12/2026
- **Căn cứ**: yêu cầu của chủ dự án 23/12/2026 (phiếu nội bộ BG-0027); bộ quy ước `SECURITY_BASELINE.md` mục 12.4
- **Thay**: phần "giữ khoá công khai updater" của ADR-0001 mục 2

## Bối cảnh

App chỉ nhận gói cập nhật ký bằng đúng một khoá minisign, ghim trong `plugins.updater.pubkey`. Đổi khoá thẳng thì mọi bản
đã cài từ chối gói mới. ADR-0001 vì vậy cấm đổi khoá, và sản phẩm không có cách nào thay khoá khi cần.

## Quyết định

1. Khoá mới có hậu tố `2026B`, chỉ chủ dự án sinh bằng `scripts/sinh-khoa-updater-2026b.py`. Script cất hai bản mã hoá ở hai
   ổ khác nhau trước khi đặt secret; không ghi đè secret đang dùng.
2. **Bản chuyển tiếp** ghim khoá mới, ký bằng khoá cũ. Bản đã cài nhận được nó.
3. Từ bản sau đó ký bằng khoá mới. Hai kênh, trạng thái ở `docs/key-continuity/updater-feeds.json`:

   | App | Kênh đọc | Được chỉ tới |
   | --- | --- | --- |
   | cũ hơn bản chuyển tiếp | `latest.json` | luôn là bản chuyển tiếp |
   | bản chuyển tiếp trở đi | `latest-2026b.json` | bản mới nhất |

   Cả hai tệp đính vào mọi Release, vì app hỏi địa chỉ `releases/latest/download/`. `tools/updater_feed.py` tạo hai tệp và
   kiểm chữ ký theo khoá mà người đọc kênh đó đang ghim; sai thì dừng khi Release còn là nháp.
4. `release.yml` không phát hành nếu app còn ghim khoá cũ hoặc còn đọc `latest.json`.

## Các bước

1. Chủ dự án: `python3 scripts/sinh-khoa-updater-2026b.py --ban-cat-2 <thư mục trên ổ khác>`. Hỏng giữa chừng, khi khoá mới
   chưa vào bản phát hành nào: xoá hai gói `age` và secret `_2026B` vừa tạo rồi chạy lại.
2. PR chuyển tiếp: điền khoá công khai mới vào `tauri.conf.json`, đổi endpoint sang `latest-2026b.json`, nâng phiên bản.
3. Gắn thẻ, thử nâng cấp trên Windows từ 26.11.1002 và 26.8.1901 (`docs/RELEASING.md` mục 5), chủ dự án Publish.
4. PR ngay sau: đặt `bridge_tag` bằng thẻ vừa phát hành. Từ đây CI ký bằng khoá mới.
5. Gỡ secret khoá cũ khỏi Environment `ky-updater`. Giữ một bản `age` ngoại tuyến, chỉ để ra lại bản chuyển tiếp.
6. Tuyên bố liên tục khoá theo khuôn `v: 2`, gửi phiếu `WEB` cho website chính.

## Hệ quả

- `MUST NOT` xoá hay thay tệp của Release chuyển tiếp: kênh cũ chỉ vào đó vĩnh viễn.
- App cũ qua hai lần cập nhật: lên bản chuyển tiếp, rồi lên bản mới nhất.
- App chưa lên bản chuyển tiếp vẫn tin khoá cũ. Quyền ghi Release và tên miền phải giữ chặt cho tới khi không còn bản đó.
- Nháp `v26.11.1901` không được công bố: nó ghim khoá cũ.
