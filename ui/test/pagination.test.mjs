// B4 (TM7): khóa lưu cỡ trang đổi tsudev.pagesize.* → tsumind.pagesize.*: đọc khóa mới, nếu trống thì đọc khóa cũ,
// không làm mất cài đặt của người dùng. Chạy: npm --prefix ui test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readPageSize } from "../src/pagination.ts";

function dungKho(du_lieu) {
  globalThis.window = {
    localStorage: { getItem: (k) => (k in du_lieu ? du_lieu[k] : null), setItem: () => {} },
  };
}

test("khóa mới thắng khóa cũ", () => {
  dungKho({ "tsumind.pagesize.apps": "50", "tsudev.pagesize.apps": "20" });
  assert.equal(readPageSize("apps"), 50);
});

test("khóa mới trống thì đọc khóa cũ", () => {
  dungKho({ "tsudev.pagesize.apps": "100" });
  assert.equal(readPageSize("apps"), 100);
});

test("không có khóa nào, hoặc giá trị sai ⇒ mặc định 10", () => {
  dungKho({});
  assert.equal(readPageSize("apps"), 10);
  dungKho({ "tsumind.pagesize.apps": "7", "tsudev.pagesize.apps": "abc" });
  assert.equal(readPageSize("apps"), 10);
});
