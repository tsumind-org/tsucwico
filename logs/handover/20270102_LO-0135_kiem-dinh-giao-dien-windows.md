# PHIẾU LỖI KIỂM ĐỊNH - tsucwico 26.11.1002: bản người dùng đang tải vẫn mang tên cũ và bộ cài tiếng Anh

- **Mã phiếu**: LO-0135
- **Từ**: tsumind-org/tsumind-kiem-dinh - **Đến**: tsumind-org/tsucwico
- **Thời điểm**: 13:12 02/01/2027
- **Trạng thái**: MỞ
- **Mức**: vừa
- **Tiêu chí**: I1, I2, I3, U2, U3
- **AKB**: không

## 1. Người dùng gặp gì

1. Bản phát hành mới nhất mà người dùng tải được là 26.11.1002: cửa sổ, lối tắt, thư mục và mục gỡ cài đặt đều tên `tsudev-cwico`; bộ cài
   tiếng Anh, mở đầu bằng hộp "Installer Language". Mã trên `main` đã sửa tên và ngôn ngữ, nhưng v27.1.0102 còn là bản nháp.
2. Màn đầu có hai nút "Quét hệ thống" giống nhau, logo lặp ba lần, phần lớn màn là khoảng trắng mà không có câu nào nói máy đang ra sao.
3. Ô "Xóa tận gốc tàn dư (thư mục + Registry)" được đánh dấu sẵn (`ui/src/App.tsx`: `deepClean` mặc định `true`) trước khi người dùng
   quét hay chọn gì.

`publisher` `TsuDEV` đã có kế hoạch đổi ở TM7-B10 nên không báo lại.

## 2. Tái hiện

- Tệp thử: `tsudev-cwico_26.11.1002_x64-setup.exe` - SHA-256 `EBD71B9415C7AA97BD851DA76BC8E1081372ED7671A7F6B0CB2E284FCB93DF28` (khớp `SHA256SUMS.txt`)
- Máy: Windows Server 2025 sạch trên GitHub Actions, 1920x1080, tỉ lệ 100%, tiếng Anh
- Các bước: mở tệp, bấm nút mặc định ở từng màn, chụp màn đầu sau khi phần mềm mở 20 giây

## 3. Bằng chứng

- Ảnh từng bước và `bao-cao.json`: repo `tsumind-org/tsumind-kiem-dinh`, workflow "Giao diện Windows", lượt 53257983746 và 53257980007, artifact `giao-dien-tsucwico`.

## 4. Gợi ý hướng sửa

Chủ dự án yêu cầu ngày 02/01/2027: bộ cài và phần mềm sau khi cài phải gọn, sạch, tối giản, ưu tiên bố cục kiểu phần mềm diệt virus
Kaspersky, không mang dáng mẫu do AI sinh. Chỉ học nguyên tắc bố cục, không chép logo, màu nhận diện, hình hay câu chữ của hãng khác.

- Phát hành bản đang nháp khi các cổng đạt; đây là cách nhanh nhất để hết mục 1.
- Bộ cài: bỏ màn "Installation Complete", tự sang màn cuối; chọn thư mục nằm trong "Tuỳ chọn".
- Màn đầu: chuyển thanh trên thành cột trái ("Tổng quan", "Phần mềm", "Tinh chỉnh", "Nhật ký", cuối cột "Cài đặt", "Giới thiệu"). "Tổng quan"
  có một câu trạng thái, lần quét gần nhất và đúng một nút "Quét hệ thống". Logo chỉ xuất hiện một lần.
- Lựa chọn xoá tàn dư chuyển tới bước xác nhận gỡ, kèm danh sách sẽ xoá; cân nhắc không đánh dấu sẵn.

Gợi ý, không bắt buộc. Chuẩn nút và nền hiện hành (`DESIGN_SYSTEM.md` 5.1) chưa đổi; kiểm định đã gửi đề xuất cho `tsumind-standards`,
nên phần đổi kiểu dáng chờ chuẩn mới, phần lỗi chức năng và câu chữ làm được ngay.

## 5. Tiêu chí xong

- [ ] Bản công khai mới nhất mang tên mới, bộ cài toàn tiếng Việt.
- [ ] Màn đầu có câu trạng thái và đúng một nút chính.
- [ ] Người dùng thấy danh sách tàn dư trước khi xoá.
- [ ] Kiểm định chụp lại trên bản đã phát hành và xác nhận.

## 6. Bài học rút ra

- Thử bộ cài từ tệp người dùng tải về, tới khi thấy cửa sổ phần mềm, không dừng ở "cài xong".

## 7. Kết quả (phiên nhận điền)

- **Đã làm**: #262 cột trái, một câu trạng thái và một nút, xem danh sách tàn dư trước khi xoá; #263 bỏ màn thư mục, còn 3 lần bấm.
- **Còn lại**: chưa nhìn trên Windows thật; `v27.1.0102` còn ở dạng nháp và chưa có các thay đổi này.
- **Ngày**: 02/01/2027
- **Kiểm định đo lại**: chờ bản phát hành kế.
