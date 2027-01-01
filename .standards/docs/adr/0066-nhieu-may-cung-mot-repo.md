# ADR-0066: Nhiều máy cùng làm một repo bằng bảng điều phối

- **Trạng thái**: CHẤP NHẬN - chủ dự án yêu cầu trực tiếp ngày 01/01/2027, bộ quy ước `v13.195.0`
- **Ngày**: 01/01/2027
- **Thay**: [ADR-0055](0055-mot-repo-mot-may-co-phien-ghi.md) mục 2.1 điểm 1, 2, 5, 6 và [ADR-0065](0065-ten-va-vai-cua-phien.md) mục 2 điểm 3, **chỉ ở repo đã bật bảng**. Repo chưa bật vẫn theo hai ADR đó
- **Bị thay một phần**: mục 2 điểm 4 (phần số phiên bản) và hai hệ quả về thẻ gộp, `STATE.md` bởi [ADR-0067](0067-mau-thay-doi-va-nhat-ky-tung-may.md)
- **Liên quan**: [ADR-0059](0059-kenh-phieu-chung-cho-moi-may.md), `AGENT_PROTOCOL.md` mục 7.6, 7.8

## 1. Bối cảnh

Chủ dự án mở phiên điều phối `tsumind-standards` cùng lúc trên bốn máy DELL, DEV, LM, ASUS. ADR-0055 chỉ cho một máy ghi vì các máy đụng nhau ở số phiên bản, số ADR và `STATE.md`.
ADR-0065 mục 4 nêu điều kiện để mở: bảng nhận vùng tệp mà mọi máy cùng đọc, cổng chặn lúc đẩy, dấu giữ có hạn và cách thu hồi khi phiên chết.

## 2. Quyết định

1. **Bảng**: tệp `bang.json` ở ref `refs/tsumind/dieu-phoi` trên origin của từng repo. Đây không phải nhánh nên không chạy CI, không triển khai, không cần PR.
   Mỗi lượt ghi là một commit nối tiếp bản vừa đọc và đẩy không ép. Hai máy ghi cùng lúc thì GitHub chỉ nhận một, máy kia đọc lại rồi xét lại.
2. **Chủ** là cặp (nhãn máy, nhánh). Nhánh bắt buộc có tiền tố máy: `asus/feat/...`. Tên phiên không phải khoá.
3. **Vùng tệp**: nhận trước khi sửa, mặc định giữ 12 giờ. Vùng giao với vùng của nhánh khác thì bị từ chối, kể cả hai nhánh cùng máy.
4. **Thẻ gộp**: mỗi repo một thẻ, mặc định 90 phút. Chỉ nhánh cầm thẻ được sửa `VERSION`, `CHANGELOG.md`, `MANIFEST.sha256`, `logs/STATE.md`, rồi gộp, gắn thẻ, phát hành.
   Vì vậy số phiên bản luôn tăng theo thứ tự gộp.
5. **Số ADR** cấp qua bảng, chỉ tính `docs/adr/` của chính repo.
6. **Nhiều phiên `Điều phối` cùng lúc**: được, mỗi máy một phiên trong một repo. Không có khoá vai: thứ cần độc quyền là vùng tệp và thẻ gộp, không phải vai.
7. **Phiên chết**: vùng và thẻ tự hết hạn. Máy khác chỉ coi là hết hạn sau thêm 5 phút; đồng hồ lệch GitHub từ 5 phút trở lên thì không ghi được bảng (không hỏi được giờ GitHub thì chỉ nhắc). Thu hồi sớm chỉ khi chủ dự án bảo trong phiên đó, phải có lý do, bảng ghi lại.
   Cùng máy thì trả thay được bằng `tsu-phoi tra --nhanh`.
8. **Cổng**: hook `pre-push` do `tsu-phoi cai` cài (nhắc sớm), bước `tsu-phoi kiem --nhanh` ở CI của PR, và `duyet-pr.py --gop` đòi nhánh PR đang cầm thẻ còn hạn ngay trước khi gộp. Nhánh không có tiền tố máy bị xét như chưa nhận vùng khi bảng đang có người dùng, và không cầm thẻ được nên không gộp được: mở lại bằng nhánh có tiền tố (kể cả `claude/...`, nhánh tên cũ).
   Nhánh Dependabot không nhận vùng được nên bỏ qua CI và chỉ cần thẻ đang trống. `giu` xét lại vùng của nhánh trước khi cấp thẻ. Không đọc được bảng thì không đẩy, không gộp.
9. **Bảng mất hay bị ép ghi**: ruleset của GitHub không phủ `refs/tsumind/*`. Mỗi máy nhớ bản mới nhất từng thấy; bảng trên GitHub mất hoặc không nối tiếp bản đó thì mọi lệnh dừng, in cách khôi phục.
10. **Chuyển việc sang máy khác** (thay ADR-0055 mục 2.1 điểm 5): máy cũ đẩy nhánh, commit cuối có dòng `Giao-may: <máy mới>`, rồi `tsu-phoi tra`;
    máy mới mở nhánh tiền tố của mình từ nhánh đó, nhận vùng, làm tiếp. Nhật ký `logs/state/<máy cũ>.md` đi theo nhánh thì giữ y nguyên bản lúc giao. ADR chưa gộp thì xin số mới, vì số cũ đã cấp cho nhánh cũ.

## 3. Hệ quả

- (+) Bốn máy làm song song các phần khác nhau của cùng repo; đụng nhau thì biết lúc nhận vùng, không phải lúc gộp.
- (+) Không cần dịch vụ riêng: chỉ dùng git và quyền ghi sẵn có.
- (-) Hook `pre-push` nằm ở từng bản clone và bỏ qua được bằng `--no-verify`. Đây là hàng rào chống nhầm giữa các máy tin nhau, không phải hàng rào an ninh.
- (-) Gộp bằng nút trên web, hay từ máy chưa cài lại `duyet-pr.py`, không hỏi thẻ. Khi đó chỉ còn bước CI.
- (-) Thẻ phải giữ cả lúc chờ CI, vì số phiên bản nằm trong PR. Chỉ cầm khi PR đã rà xong.
- (-) Hai vùng không giao nhau vẫn có thể hỏng nhau về nghĩa (đổi hàm ở tệp này, gọi ở tệp kia). Cầm thẻ xong phải merge nhánh chính và chạy lại test trước khi gộp.
- (-) PR xếp chồng bị tính cả tệp của nhánh dưới: gộp nhánh dưới trước, rồi merge nhánh chính vào nhánh trên.
- (-) Giữa hai mốc đã chốt, tiến độ ghi ở `docs/PLAN.md` hoặc phiếu; `logs/STATE.md` chỉ ghi khi cầm thẻ.
- (-) Nội dung bảng ai đọc được repo cũng thấy: không ghi bí mật, dữ liệu cá nhân, lỗi bảo mật chưa vá.

## 4. Phương án đã loại

- **Khoá trong `logs/LOCKS.md`**: nằm trên từng nhánh, máy khác không thấy cho tới khi gộp, và chính tệp đó hay xung đột.
- **Khoá vai điều phối**: chặn cả việc không đụng nhau, và phiên chết thì cả repo phải chờ.
- **Issue hoặc nhãn GitHub**: không có phép so-sánh-rồi-ghi, hai máy cùng nhận vẫn thành công.
- **Merge queue của GitHub**: không cấp số phiên bản, không báo trùng vùng trước khi sửa.

## 5. Kiểm chứng

`scripts/test-tsu-phoi.py` dựng bốn bản clone trên một kho tạm: tám lượt ghi cùng lúc không mất lượt nào, số ADR không trùng, chỉ một máy cầm được thẻ. Đổi phép đẩy thành ép thì test đỏ.
