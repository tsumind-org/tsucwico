# Hướng dẫn phát triển - Tsu Cwico

> Theo mẫu bộ quy ước `.standards/docs/templates/PHAT-TRIEN.md` (`TESTING_QUALITY.md` mục 9, ADR-0009 mục 2.2.1, phiếu KN5R).

## 1. Target phát hành

- Windows **`x64`** (một target). Máy Windows 11 ARM chạy bản x64 qua lớp giả lập Prism.
- Ngoại lệ ARM64: **không có**.

## 2. Vòng lặp nhanh

| Phần | Lệnh |
| --- | --- |
| Lõi Rust | `cargo test` (Linux hoặc Windows); kiểm phần Windows từ Linux: `cargo check -p cwico-win --target x86_64-pc-windows-gnu` |
| App Tauri | `cargo tauri dev --target x86_64-pc-windows-msvc` trên Windows (máy x64: bỏ `--target`) |
| Giao diện | `npm --prefix ui ci && npm --prefix ui test` |

Test: `cargo test` và `cargo test -p cwico-core --features mock safety::` (cơ sở dữ liệu an toàn). Cổng quy ước: `./scripts/check-standards.sh`.

## 3. Chạy tay kiến trúc phụ

Không có job ARM64. Không có workflow của nền tảng đã dừng.

## 4. Độ chính xác

Không áp dụng: sản phẩm không chuyển đổi định dạng tài liệu của người dùng.
