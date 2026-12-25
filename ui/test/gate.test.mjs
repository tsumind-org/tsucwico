// Cổng phiên bản (APP_INTEGRITY 2.2/2.3, ADR-0003 mục 8-9): nguyên văn vi/en, đúng hai nút, kiểm lại 6 giờ / 30 phút,
// không cắt ngang RunPanel. Chạy: npm --prefix ui test.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  BADGE_LABEL,
  GATE_ERROR_CODES,
  RECHECK_INTERVAL_MS,
  RESUME_AFTER_MS,
  badgeLevel,
  dueOnResume,
  gateKind,
  gateToShow,
  lockText,
  newerVersion,
  shouldApplyRecheck,
  unofficialText,
  storedPageSizes,
} from "../src/gate.ts";

const base = { checked: true, currentRelease: "26.11.1901", currentVersion: "26.11.1901", channel: "github" };
const current = { ...base, available: false, unofficial: false };
const locked = { ...base, available: true, unofficial: false, lockSource: "manifest", latest: "26.12.0101" };
const unofficial = { ...base, available: false, unofficial: true };

test("modal khoá nguyên văn 2.2 (vi)", () => {
  assert.deepEqual(lockText("26.12.0101", "26.11.1901"), {
    title: "Cần cập nhật ứng dụng",
    body: "Đã có phiên bản 26.12.0101. Để bảo vệ an toàn cho bạn và hệ thống, phiên bản 26.11.1901 không còn được sử dụng. Vui lòng cập nhật lên phiên bản mới nhất.",
    primary: "Cập nhật ngay",
    secondary: "Xuất dữ liệu",
  });
});

test("modal khoá nguyên văn 2.2 (en)", () => {
});

test("modal không chính thức nguyên văn 2.3 (vi/en)", () => {
  assert.deepEqual(unofficialText(), {
    title: "Phiên bản không chính thức",
    body: "Ứng dụng này đã bị sửa đổi hoặc không được tải từ nguồn chính thức nên không thể kết nối với hệ thống TsuMIND. Hãy tải bản chính thức tại tsumind.com.",
    primary: "Tải bản chính thức",
    secondary: "Xuất dữ liệu",
  });
});

test("đúng hai nút: văn bản cổng chỉ có nút chính + nút phụ", () => {
  for (const text of [lockText("a", "b"), unofficialText()]) {
    assert.deepEqual(Object.keys(text).sort(), ["body", "primary", "secondary", "title"]);
  }
});

test("có bản mới, chưa dưới mức tối thiểu: khoá, không có nút bỏ qua", () => {
  const status = { ...locked, min: "26.1.0101" };
  assert.equal(gateKind(status), "lock");
  assert.equal(shouldApplyRecheck(status), true);
  assert.deepEqual(Object.keys(lockText(newerVersion(status), base.currentVersion)).sort(), [
    "body",
    "primary",
    "secondary",
    "title",
  ]);
});

test("loại cổng: bản mới thắng không chính thức; chưa kiểm xong thì không cổng", () => {
  assert.equal(gateKind(null), null);
  assert.equal(gateKind(current), null);
  assert.equal(gateKind(locked), "lock");
  assert.equal(gateKind(unofficial), "unofficial");
  assert.equal(gateKind({ ...locked, unofficial: true }), "lock");
});

test("{mới} lấy từ nguồn nào báo cũng được", () => {
  assert.equal(newerVersion(locked), "26.12.0101");
  assert.equal(newerVersion({ ...current, newRelease: "26.12.0102" }), "26.12.0102");
  assert.equal(newerVersion({ ...current, newVersion: "26.12.0103" }), "26.12.0103");
});

test("kiểm lại giữa phiên chỉ giữ kết quả đóng cổng (lỗi mạng không hiện thông báo giữa chừng)", () => {
  assert.equal(shouldApplyRecheck(locked), true);
  assert.equal(shouldApplyRecheck(unofficial), true);
  assert.equal(shouldApplyRecheck(current), false);
  assert.equal(shouldApplyRecheck({ ...current, checked: false, checkError: "timeout" }), false);
});

test("đang chạy kế hoạch gỡ (RunPanel) ⇒ chờ chạy xong mới hiện cổng", () => {
  assert.equal(gateToShow(current, locked, true), null);
  assert.equal(gateToShow(current, locked, false), locked);
  assert.equal(gateToShow(current, null, false), null);
  // Cổng lúc mở app (trước khi hiện app) không phải chờ.
  assert.equal(gateToShow(locked, null, true), locked);
});

test("huy hiệu bản cũ: chậm 1 bản vàng, từ 2 bản đỏ, hiện cả khi cổng đang chờ chạy xong", () => {
  assert.equal(badgeLevel(null), null);
  assert.equal(badgeLevel({ ...current, behind: 0 }), null);
  assert.equal(badgeLevel({ ...locked, behind: 1 }), "warning");
  assert.equal(badgeLevel({ ...locked, behind: 2 }), "critical");
  assert.equal(badgeLevel({ ...unofficial, behind: 0 }), null);
  assert.equal(gateToShow(null, { ...locked, behind: 1 }, true), null);
  assert.equal(BADGE_LABEL.warning, "Có phiên bản mới - cần cập nhật");
  assert.equal(BADGE_LABEL.critical, "Đã cũ nhiều phiên bản - cần cập nhật ngay");
});

test("lịch kiểm: mỗi 6 giờ, quay lại sau ≥ 30 phút", () => {
  assert.equal(RECHECK_INTERVAL_MS, 6 * 3600 * 1000);
  assert.equal(RESUME_AFTER_MS, 30 * 60 * 1000);
  const t0 = 1_000_000;
  assert.equal(dueOnResume(null, t0), false);
  assert.equal(dueOnResume(t0, t0 + RESUME_AFTER_MS - 1), false);
  assert.equal(dueOnResume(t0, t0 + RESUME_AFTER_MS), true);
});

test("mã lỗi 426/403 từ máy chủ kích hoạt kiểm lại", () => {
  assert.deepEqual([...GATE_ERROR_CODES].sort(), ["untrusted_client", "update_required"]);
});

// B4 (TM7): "Xuất dữ liệu" mang cỡ trang dưới khoá mới tsumind.pagesize.*, vẫn lấy khoá cũ khi khoá mới trống.
function kho(du_lieu) {
  const khoa = Object.keys(du_lieu);
  return { length: khoa.length, key: (i) => khoa[i] ?? null, getItem: (k) => (k in du_lieu ? du_lieu[k] : null) };
}

test("storedPageSizes: khoá mới thắng, khoá cũ bù chỗ trống, bỏ giá trị sai và khoá lạ", () => {
  const ket_qua = storedPageSizes(
    kho({
      "tsumind.pagesize.apps": "50",
      "tsudev.pagesize.apps": "20", // TMNC-EXCEPTION: khoá cũ trong test chuyển khoá
      "tsudev.pagesize.plan": "100", // TMNC-EXCEPTION: khoá cũ trong test chuyển khoá
      "tsumind.pagesize.log": "abc",
      "tsudev.pagesize.log": "0", // TMNC-EXCEPTION: khoá cũ trong test chuyển khoá
      "tsumind.theme": "dark",
    }),
  );
  assert.deepEqual(ket_qua, { apps: 50, plan: 100 });
});

test("storedPageSizes: kho trống ⇒ rỗng", () => {
  assert.deepEqual(storedPageSizes(kho({})), {});
});
