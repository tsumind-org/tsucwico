# ADR-0006: Đổi khoá updater bằng hai kênh cập nhật

- **Trạng thái**: chấp nhận, 23/12/2026 (chủ dự án yêu cầu)
- **Thay**: phần "giữ khoá công khai updater" của ADR-0001 mục 2

## Bối cảnh

App chỉ nhận gói cập nhật ký bằng đúng một khoá minisign, ghim trong `plugins.updater.pubkey`. Đổi khoá thẳng thì mọi bản
đã cài từ chối gói mới. ADR-0001 vì vậy cấm đổi khoá, và sản phẩm không có cách nào thay khoá khi cần.

## Quyết định

1. Khoá mới có hậu tố `2026B`, sinh bằng `scripts/sinh-khoa-updater-2026b.py`. Chủ dự án giao agent làm trọn việc này ngày 01/01/2027, qua kho khoá
   mã hoá `tsu-kho` (ADR-0060 của bộ quy ước); chủ dự án vẫn có thể tự chạy ở terminal. Ở terminal, script cất hai bản mã hoá
   trước khi đặt secret: một ở máy, một ở ổ rời **hoặc** ở kho lưu trữ ngoài máy của chủ dự án, đã tải về kiểm lại. Điều phải bảo đảm là
   bản thứ hai còn khi máy hỏng và đã được chứng minh là mở được. Không ghi đè secret đang dùng. (Sửa 27/12/2026: thêm kho ngoài máy.)
   Qua `tsu-kho`, bằng chứng đó là chữ ký tạo bằng bản cất, kèm tên và mã máy đã mở; của chính máy này thì script từ chối.
   Nó chống nhầm, không chống người cố ý làm giả: người chạy vẫn đối chiếu tên máy với máy đã `them-may`.
2. Mọi bản phát hành ký bằng khoá mà `tauri.conf.json` ghim. Có hai kênh, trạng thái ở `docs/key-continuity/updater-feeds.json`:

   | App đang ghim | Kênh đọc | Nội dung |
   | --- | --- | --- |
   | khoá mới | `latest-2026b.json` | bản mới nhất, chữ ký khoá mới |
   | khoá cũ | `latest.json` | cùng gói đó, ký thêm một lần bằng khoá cũ |

3. Khi thôi dùng khoá cũ: ghi thẻ bản cuối cùng nó ký vào `frozen_at`. Từ đó `latest.json` chép nguyên từ bản ấy; app cũ lên bản
   ấy trước, rồi mới lên bản mới nhất.
4. `tools/updater_feed.py` kiểm từng kênh bằng khoá mà người đọc kênh đó ghim. Khoá công khai không khớp secret, thiếu chữ ký cũ
   hay thiếu bản đóng băng đều dừng khi Release còn là nháp. Hai tệp đính vào mọi Release vì app hỏi `releases/latest/download/`.

## Các bước

1. Qua kho (cách đang dùng), mục `tsumind-org/tsucwico/ky-cap-nhat/tauri-updater-2026b`, viết tắt M:
   1. Máy này và ít nhất một máy khác đã tin nhau trong `tsu-kho` (`them-may` ở cả hai phía).
   2. `tsu-kho tao M -- python3 scripts/sinh-khoa-updater-2026b.py --kho-tao`, chờ OneDrive đồng bộ.
   3. Ở máy khác: `tsu-kho chay M -- python3 scripts/sinh-khoa-updater-2026b.py --kho-kiem`, gửi dòng bằng chứng về. Dòng này là chữ ký, không bí mật.
   4. `tsu-kho chay M -- python3 scripts/sinh-khoa-updater-2026b.py --kho-dat-secret <dòng bằng chứng>`. Mới đặt được một secret thì xoá secret
      `_2026B` đó rồi chạy lại bước này.

   Hoặc chủ dự án tự làm ở terminal: `python3 scripts/sinh-khoa-updater-2026b.py --ban-cat-2 <thư mục trên ổ rời>`, hoặc
   `--ban-cat-2-tai-len <thư mục tải về>` khi cất ở kho ngoài máy. Hỏng giữa chừng, khi khoá mới chưa vào bản phát hành nào:
   - chế độ ổ rời: đổi tên hai gói `age` (không xoá), xoá secret `_2026B` vừa tạo rồi chạy lại;
   - chế độ kho ngoài máy, secret chưa đặt: chạy lại đúng lệnh, script làm tiếp từ bản cất trên máy. Gói lạ trong thư mục tải về hoặc bản cất
     không mở được thì script dừng và nói cách xử lý;
   - chế độ kho ngoài máy, mới đặt được một secret: xoá secret `_2026B` đó rồi chạy lại đúng lệnh.
2. PR: điền khoá công khai mới vào `tauri.conf.json`, đổi endpoint sang `latest-2026b.json`, sửa tên kênh ở `SECURITY.md` và
   `docs/CODE-SIGNING-POLICY.md`, nâng phiên bản.
3. Công bố bản đầu ghim khoá mới, theo đúng thứ tự:
   - Tuyên bố `docs/key-continuity/tsucwico.json` khuôn `v: 2`: khoá cũ `retiring`, lý do `compromised_suspected`, giữ id
     `tsucwico-updater` vì `updater-feeds.json` tra theo id này. Chạy tay `ky-tuyen-bo-lien-tuc-khoa.yml` (khoá 2026B và
     Sigstore, không ký bằng khoá cũ), đưa chữ ký vào repo, gửi phiếu `WEB`.
   - Gắn thẻ, thử nâng cấp trên Windows từ 26.11.1002 và 26.8.1901 (`docs/RELEASING.md` mục 5).
   - Chủ dự án Publish, `MUST` sau khi `tsumind.com` đã phục vụ tuyên bố mới: tuyên bố cũ nói bản ký khoá khác là không chính thức.
4. Đóng băng kênh cũ chỉ khi đã nâng cấp thật đạt từ bản đầu tiên ghim khoá mới lên bản kế tiếp: app cũ sẽ dừng ở bản ghi trong
   `frozen_at`, nên bản đó phải tự cập nhật được. Trước lúc ấy cứ phát hành bình thường, mỗi bản ký hai khoá. Các việc:
   - Hạn chót 31/03/2027 (`retire_date` trong tuyên bố đã công bố). Chưa đóng băng được trước hạn thì `MUST` ký lại tuyên bố với ngày mới trước hạn đó.
   - Sửa tuyên bố thì xoá `tsucwico.json.tsucwico-updater-2026b.sig` và `tsucwico.json.sigstore.json` trong cùng PR rồi mới ký lại; còn chữ ký cũ thì workflow ký dừng.
   - PR: `frozen_at` bằng thẻ đã thử; tuyên bố chuyển khoá cũ sang `retired`, `retire_date` là ngày thật, rồi ký lại. Sau đó gỡ secret khoá cũ khỏi Environment `ky-updater`, gửi phiếu `WEB`.
5. Cần mở lại kênh cũ (bản đóng băng có lỗi): đặt lại secret khoá cũ bằng `scripts/ky-updater.sh --day-ci`, đưa `frozen_at` về
   `null`, phát hành bản mới. Việc này `MUST` kèm tuyên bố ký lại. Vì vậy `MUST` giữ gói `age` của khoá cũ sau khi gỡ secret.

## Hệ quả

- `MUST NOT` xoá hay thay tệp của Release ghi ở `frozen_at`: kênh cũ chỉ vào đó.
- Từ khi gộp PR này tới hết bước 1, `release.yml` dừng ở cổng khoá. Đúng chủ đích: không phát hành thêm bản ghim khoá cũ.
