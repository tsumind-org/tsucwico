// PRODUCT_POLICY mục 1.4 (tsumind-standards v3.8.0): khởi động với ngôn ngữ hệ thống vi, en và một ngôn ngữ chưa hỗ
// trợ (ja) ⇒ đúng thứ tự vi/en → en; chưa chọn giao diện ⇒ Hệ thống. Chạy: npm --prefix ui test (Node 22, tự bỏ kiểu TS).
import { test } from "node:test";
import assert from "node:assert/strict";
import { initialTheme } from "../src/defaults.ts";

test("giao diện lần đầu là Hệ thống; lựa chọn đã lưu giữ nguyên", () => {
  assert.equal(initialTheme(null), "system");
  assert.equal(initialTheme("dark"), "dark");
  assert.equal(initialTheme("light"), "light");
  assert.equal(initialTheme("system"), "system");
});

test("giao diện Ấm đã lưu (bỏ ở v5.0.0) đọc thành Sáng", () => {
  assert.equal(initialTheme("warm"), "light");
  assert.equal(initialTheme("dark"), "dark");
  assert.equal(initialTheme("tim"), "system");
});
