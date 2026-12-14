# PHIẾU CON WR1-CWICO - An toàn ổ đĩa/VHDX/WSL (bài học sự cố 27-28/11/2026)

- **Mã phiếu**: 20261128-WR1-CWICO - **Phiếu gốc**: tsumind-standards `logs/handover/20261128-WR1_khac-phuc-hong-vhdx-wsl-va-bai-hoc-cho-san-pham.md`
- **Từ**: phiên điều phối `tsumind-standards` (tsudev-standards-26), 02/12/2026 - **Đến**: phiên repo `tsucwico` - **Trạng thái**: MỞ
- **Chuẩn**: `.standards/docs/DISK_AND_WSL_SAFETY.md` v1.0.0 (bộ quy ước `v11.5.0` - sync trước khi làm)
- **Mức**: trung bình - áp cho bản phát hành kế tiếp; xếp Phase theo PLAN của repo, không chen ngang Phase đang chạy.

## 1. Bối cảnh

`ext4.vhdx` của WSL hỏng sau một script thu nhỏ VHDX chạy dở (`fstrim → wsl --shutdown → sleep 8 → diskpart compact`) trên ổ `C:` còn 7%
trống; 346 tệp toàn byte 0. Chi tiết + danh mục kỹ thuật: phiếu gốc mục 1 và chuẩn mục 3.

## 2. Việc của repo này

(a) Danh sách KHÔNG BAO GIỜ gỡ/tắt: WSL, VirtualMachinePlatform, Hyper-V, Windows Sandbox, Defender, module lõi PowerShell
   (`Microsoft.PowerShell.Utility`/`Management`), công cụ thay `wmic` (CIM).
(b) Tự kiểm sau khi chạy: `Import-Module Microsoft.PowerShell.Utility` phải thành công, không thì hoàn tác (D3, D4).
(c) Tính năng phát hiện dấu vết sâu USB - CHỈ BÁO CÁO, không tự xoá: `RECYCLER.BIN` chứa `explorer.exe`/`*.dat`, `autorun.inf`,
   `Skypee\AutoIt3.exe`, `.lnk` trùng tên tài liệu, `.exe` mang tên văn bản ("Công văn...exe").
(d) Giữ `.wsb` trong `tsucwico-sandbox` làm môi trường test chuẩn.

## 3. Tiêu chí hoàn thành

Test trên Sandbox: chạy debloat xong module Utility vẫn nạp được; bộ mẫu sâu USB giả (tệp rỗng đúng tên) đều được báo.

## 4. Lưu ý

- Nguyên nhân sự cố là suy luận chưa tái hiện: viết test tái hiện trong VM trước khi kết luận cứng (chuẩn D6).
- Agent KHÔNG chạy `wsl --shutdown`/`--terminate` distro của chính mình khi thử (chuẩn mục 2.1) - thử trong Sandbox/VM.
- Mã mới đọc dữ liệu không tin cậy: ngôn ngữ an toàn bộ nhớ (`LANGUAGE_SELECTION.md` 5.2).

## 5. Kết quả (phiên repo điền)

- 02/12/2026 - phiên điều phối: đặt phiếu (chưa commit ở repo này - phiên repo tự commit cùng Phase xử lý).
