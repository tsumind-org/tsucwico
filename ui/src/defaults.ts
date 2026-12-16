// PRODUCT_POLICY mục 1 (tsumind-standards v3.8.0): lần chạy đầu - chưa có lựa chọn đã lưu - đi theo hệ thống.
// Máy đã cài vẫn giữ lựa chọn cũ vì App.tsx luôn lưu `cwico.theme` ngay lần chạy trước.
export type ThemeChoice = "light" | "dark" | "system";
export const THEME_CHOICES: ThemeChoice[] = ["light", "dark", "system"];

/**
 * Giá trị đã lưu hợp lệ thì dùng; `warm` (chế độ Ấm đã bỏ, khối token gỡ ở v5.0.0) ⇒ "light";
 * không có hoặc lạ ⇒ "system" (theo Windows, đổi ngay khi Windows đổi).
 */
export function initialTheme(saved: string | null): ThemeChoice {
  if (saved === "warm") return "light";
  return THEME_CHOICES.includes(saved as ThemeChoice) ? (saved as ThemeChoice) : "system";
}
