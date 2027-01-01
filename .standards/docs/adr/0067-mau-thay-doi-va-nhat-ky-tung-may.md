# ADR-0067: Mỗi PR một mẩu thay đổi, nhật ký trạng thái theo từng máy

- **Trạng thái**: CHẤP NHẬN - chủ dự án đồng ý phương án ở phiên `dell` ngày 01/01/2027, bộ quy ước `v13.196.0`
- **Ngày**: 01/01/2027
- **Thay**: [ADR-0066](0066-nhieu-may-cung-mot-repo.md) mục 2 điểm 4 (phần số phiên bản nằm trong từng PR) và hệ quả "tiến độ ghi ở `PLAN.md` hoặc phiếu"
- **Liên quan**: [ADR-0011](0011-quan-tri-nhanh-va-duyet-theo-rui-ro.md), `VERSIONING.md` mục 1.1 và 2.8, `GIT_WORKFLOW.md` mục 4.5, `AGENT_PROTOCOL.md` mục 7.6

## 1. Bối cảnh

Đo sáu repo, tối đa 100 PR mỗi repo: 269 cặp PR từng mở cùng lúc, 37 cặp trùng tệp, 13 cặp trong đó chỉ trùng ở tệp sổ sách (`VERSION`, `CHANGELOG.md`, `MANIFEST.sha256`, `STATE.md`, `PLAN.md`).
Các tệp này mọi PR đều phải sửa, nên hai máy làm hai việc không liên quan vẫn xung đột. ADR-0066 xử lý bằng cách xếp hàng: ai cầm thẻ gộp mới được sửa, và phải cầm suốt lúc nâng số rồi chờ CI.

Mặt khác, không repo trò chơi nào có luật trên `main`, và năm repo của `tsumind-org` đòi PR nhưng không đòi check nào xanh. Nhiều máy cùng gộp vào nhánh như vậy thì lỗi lọt dễ hơn một máy.

## 2. Quyết định

1. **Mẩu thay đổi**: PR thường thêm một tệp `changes/<nhánh>.md` gồm mức `patch`, `minor` hoặc `major` và các dòng mô tả. PR thường `MUST NOT` sửa `VERSION`, `CHANGELOG.md`, `MANIFEST.sha256` ở bộ quy ước, trừ sửa lỗi chữ ở mục cũ của `CHANGELOG.md`.
2. **Số phiên bản chỉ sinh ở PR phát hành**: `thay-doi.py gom --ghi` lấy mức cao nhất trong các mẩu, ghi CHANGELOG, xoá mẩu. Nhiều PR gộp vào một bản được. CI tính lại số và dựng lại `CHANGELOG.md` từ các mẩu ở nhánh gốc để so, nên PR phát hành không mang kèm thay đổi khác ngoài `logs/`. Sản phẩm đánh số theo ngày thì `nang-phien-ban.py` tự gom.
3. **MANIFEST giữa hai bản** không được đối chiếu, nên không ai đồng bộ từ `main`: `sync-standards.sh` không kèm `--ref` lấy thẻ phát hành cao nhất, và thẻ chỉ gắn khi `changes/` đã hết mẩu. Script cũ ở repo con dừng với lỗi không khớp MANIFEST, không ghi gì; truyền `--ref v<bản>` một lần.
4. **Nhật ký theo máy**: mỗi máy chỉ ghi `logs/state/<nhãn máy>.md`. `logs/STATE.md` giữ bảng lưu ý và hàng đợi, chỉ nhánh cầm thẻ sửa. Nhận việc bằng `Giao-may:` thì nhật ký máy cũ đi theo nhánh, giữ y nguyên bản lúc giao, kể cả khi giao qua nhiều máy. Dòng `Machine:`, `Giao-may:` không được xác thực: hàng rào này chống nhầm, không chống cố ý. Hook đầu phiên trỏ tới cả hai.
5. **Check bắt buộc trước khi mở nhiều máy**: ruleset của `main` có ít nhất một check và đòi nhánh cập nhật với `main`. `ruleset-mau.py --them-check` chỉ thêm, không nới luật đang có; chủ dự án chạy `--ghi`.
6. **Thẻ gộp giữ nguyên** để gộp lần lượt. PR thường chỉ cầm từ lúc cập nhật với `main` tới khi gộp, không phải nâng số.
7. **Merge queue** để sau: chỉ có ở repo Public, và mọi workflow cho ra check bắt buộc phải có trigger `merge_group` trước.

## 3. Hệ quả

- (+) PR không còn xung đột vì sổ sách, và không phải sửa lại số khi PR khác gộp trước.
- (+) Gom được nhiều thay đổi vào một bản, repo con đỡ phải đồng bộ nhiều lần.
- (-) `main` giữa hai bản có nội dung chưa phát hành. Tài liệu nhắc số của bản sắp ra phải dùng chỗ giữ số, lúc gom mới điền.
- (-) Thêm một bước phát hành. Quên phát hành thì mẩu dồn lại: `thay-doi.py kiem` in số mẩu đang chờ mỗi lần chạy cổng.
- (-) Mẩu và vùng tệp không bắt được hai thay đổi hỏng nhau về nghĩa. Việc đó dựa vào check bắt buộc chạy trên bản đã ghép `main`.

## 4. Phương án đã loại

- **Mỗi repo một máy** như ADR-0055: an toàn nhưng phần việc tách rời vẫn phải xếp hàng. Vẫn là mặc định của repo chưa đủ điều kiện.
- **`CHANGELOG.md` với `merge=union`**: GitHub không dùng trình ghép này khi gộp trên web, và hai bản vẫn tranh nhau số.
- **Công cụ changesets hay release-please**: cần Node hoặc action ngoài, không biết khuôn CHANGELOG tiếng Việt, MANIFEST và chỗ giữ số của bộ quy ước.

## 5. Kiểm chứng

`scripts/test-thay-doi.py` (có ca hai nhánh cùng thêm mẩu rồi gộp không xung đột), `scripts/test-nang-phien-ban.py`, `scripts/test-tsu-phoi.py`, `scripts/test-luu-y.py`, `scripts/test-sync-ma-thoat.sh`, `ruleset-mau.py --tu-kiem`.
