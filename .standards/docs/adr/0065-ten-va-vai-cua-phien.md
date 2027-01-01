# ADR-0065: Tên và vai của phiên khi nhiều máy cùng hoạt động

- **Trạng thái**: CHẤP NHẬN - yêu cầu chuyển qua phiếu kênh #51 ngày 01/01/2027; bộ quy ước chọn khuôn theo quyền tự quyết (ADR-0018), `v13.194.0`
- **Ngày**: 01/01/2027
- **Bổ sung**: repo đã bật bảng điều phối được mở mỗi máy một phiên `Điều phối` ([ADR-0066](0066-nhieu-may-cung-mot-repo.md)), thay cho mục 2 điểm 3
- **Liên quan**: [ADR-0055](0055-mot-repo-mot-may-co-phien-ghi.md) (giữ nguyên), [ADR-0059](0059-kenh-phieu-chung-cho-moi-may.md), `AGENT_PROTOCOL.md` mục 7.8

## 1. Bối cảnh

Hệ có bốn máy lập trình. Tên phiên do Claude Code tự đặt không cho biết máy và vai. Đã có phiên trên máy `asus` mang tên "Điều phối ..." trong khi chỉ thi công, nên phiên khác nhắn nhầm người.

## 2. Quyết định

1. Tên phiên theo khuôn `<Vai> <Dự án> <MÁY>`, thêm mã việc ở cuối khi một máy mở nhiều phiên cùng vai trong một repo. Ví dụ `Điều phối TsuMIND DELL`, `Thi công game-kit LM`.
2. Ba vai trong một repo: `Điều phối` (nhận việc, gộp, phát hành, cấp số, ghi STATE), `Thi công` (làm một việc trên nhánh riêng, mở PR), `Rà soát` (chỉ đọc, gửi phiếu).
3. Mỗi repo một lúc chỉ **một** phiên `Điều phối` trên mọi máy, và phiên đó ở máy đang giữ quyền ghi theo ADR-0055. `Thi công` cũng vậy; máy khác chỉ `Rà soát`. Vai này không kèm quyền hạ tầng của phiên điều phối `tsumind-standards`.
4. Tên máy hiển thị: `dell` là DELL, `lm` là LM, `vp` là DEV, `asus` là ASUS. Nhãn máy trong công cụ, nhánh, phiếu không đổi.
5. Lệnh `ten-phien` sinh tên từ nhãn máy và repo, không gõ tay.
6. Tên chỉ để người đọc và để nhắn tin. `MUST NOT` dùng tên làm khoá độc quyền hay bằng chứng về quyền, vì người dùng đặt tên nào cho phiên cũng được.

## 3. Hệ quả

- (+) Nhìn tên biết ngay phiên ở máy nào, làm gì.
- (-) Chủ dự án phải đặt tên lúc mở phiên hoặc gõ `/rename`; agent không tự đổi được.
- (-) Tên không ngăn được hai phiên cùng nhận vai điều phối. Việc ngăn vẫn do ADR-0055 và `kiem-mot-may.py`.

## 4. Chưa quyết (đã quyết ở ADR-0066 ngày 01/01/2027)

Cho nhiều máy cùng ghi một repo là thay đổi ADR-0055 do chủ dự án chốt, nên ADR này không mở. Khi chủ dự án đồng ý thì cần thêm: bảng nhận vùng tệp mà mọi máy cùng đọc,
cổng chặn lúc đẩy, dấu giữ vai điều phối có hạn và cách thu hồi khi phiên chết. Chưa thử ca hai máy cùng đòi vai điều phối và ca phiên giữ vai bị chết.
