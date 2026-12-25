# Quyền riêng tư của TsuCwico

Cập nhật: 25/12/2026. Áp dụng cho các bản phát hành sau ngày này. Một số bản cũ có đăng nhập TsuMIND tùy chọn; bản mới đã gỡ hẳn và tự xóa thông
tin đăng nhập cũ còn trên máy.

## Tóm tắt

- Kết quả quét ở lại trên máy của bạn.
- Không có tài khoản, không đo lường, không quảng cáo.
- Ứng dụng chỉ dùng mạng để kiểm và tải bản cập nhật có chữ ký.

## Ứng dụng đọc gì

TsuCwico đọc danh sách phần mềm đã cài, gói ứng dụng, dịch vụ, tác vụ lập lịch và mục khởi động cùng Windows. Dữ liệu này chỉ dùng để
hiện danh sách và lập kế hoạch gỡ.

## Ứng dụng ghi gì xuống máy

| Dữ liệu | Dùng để làm gì |
| --- | --- |
| Bản sao lưu Registry (`.reg`) và nhật ký từng lần gỡ | Khôi phục khi cần |
| Điểm khôi phục hệ thống | Do Windows tạo và quản lý |
| Cài đặt giao diện | Nhớ lựa chọn của bạn |
| Danh sách phiên bản đã tải | Kiểm bản mới khi mất mạng |

Các tệp này nằm trong `%LOCALAPPDATA%`; bảng Giới thiệu trong ứng dụng cho biết thư mục sao lưu. Gỡ cài đặt không xóa bản sao lưu, bạn tự
xóa khi không cần nữa. Tệp bạn tự xuất nằm ở nơi bạn chọn.

## Kết nối mạng

| Khi nào | Tới đâu | Gửi gì |
| --- | --- | --- |
| Lúc mở, mỗi 6 giờ, và khi quay lại cửa sổ sau 30 phút | `tsumind.com` | Tên ứng dụng, phiên bản, kênh cài |
| Cùng lúc đó, và khi bạn bấm cập nhật | Máy chủ tệp phát hành (GitHub) | Yêu cầu tải thông thường |

Cả hai nơi đều thấy địa chỉ IP của bạn, như mọi yêu cầu web. Ứng dụng không gửi danh sách phần mềm, tên máy hay mã định danh nào. Công cụ
dòng lệnh `cwico` không kết nối mạng.

Cửa sổ ứng dụng dùng WebView2, một thành phần của Windows. Thành phần này có thể tự kết nối tới Microsoft; TsuCwico không gửi dữ liệu nào
qua đường đó.

## Website cwico.tsumind.com

Website này không có tài khoản, không đặt cookie theo dõi và không dùng công cụ đo lường. Máy chủ nhận những gì mọi trình duyệt đều gửi
khi mở một trang, gồm địa chỉ IP và loại trình duyệt. Cách xử lý dữ liệu đó, bên kiểm soát dữ liệu và các quyền của bạn nằm ở
[chính sách chung của TsuMIND](https://tsumind.com/privacy).

## Liên hệ

Câu hỏi hoặc yêu cầu về dữ liệu cá nhân: privacy@tsumind.com.
