// Cập nhật một chạm - mở lại đúng màn hình (APP_INTEGRITY 2.7 bước 4, ca (a) phần giao diện)
// + câu lỗi một dòng (bước 5). Chạy: npm --prefix ui test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { RESUME_TTL_MS, TABS, decodeResume, encodeResume } from "../src/resume.ts";
import { updateFailureText } from "../src/gate.ts";

const NOW = 1_765_700_000_000;

test("(a) màn hình lưu trước khi cập nhật được mở lại", () => {
  for (const tab of TABS) {
    assert.equal(decodeResume(encodeResume(tab, NOW), NOW + 90_000), tab);
  }
});

test("quá hạn, từ tương lai hay hỏng ⇒ không mở lại", () => {
  assert.equal(decodeResume(encodeResume("tweaks", NOW), NOW + RESUME_TTL_MS + 1), null);
  assert.equal(decodeResume(encodeResume("tweaks", NOW), NOW - 1), null);
  assert.equal(decodeResume(null, NOW), null);
  assert.equal(decodeResume("{", NOW), null);
  assert.equal(decodeResume(JSON.stringify({ v: 2, tab: "about", at: NOW }), NOW), null);
  assert.equal(decodeResume(JSON.stringify({ v: 1, tab: "settings", at: NOW }), NOW), null);
  assert.equal(decodeResume(JSON.stringify({ v: 1, tab: "about", at: "x" }), NOW), null);
});

test("lỗi cập nhật ⇒ đúng một câu, mã lạ dùng câu chung", () => {
  const codes = [
    "update_network",
    "update_signature",
    "update_not_newer",
    "update_disk",
    "update_location",
    "update_uac_declined",
    "update_elevation",
    "update_busy",
    "update_failed",
  ];
  for (const locale of ["vi", "en"]) {
    for (const code of codes) {
      const text = updateFailureText(locale, code);
      assert.ok(text.length > 0, `${locale}/${code}`);
      assert.match(text, /^[^.!?]+\.$/, `${locale}/${code}: một câu - ${text}`);
    }
    assert.equal(updateFailureText(locale, "something_else"), updateFailureText(locale, "update_failed"));
  }
});
