import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createExternalGate, confirmText, withoutUrls } from "../src/external.ts";

const req = { url: "https://cwico.tsumind.com/download/", destination: "download" };
const make = () => {
  const opened = [];
  return { opened, gate: createExternalGate(async (url) => void opened.push(url)) };
};

test("bấm lối ra ⇒ chờ xác nhận, chưa mở gì", () => {
  const { opened, gate } = make();
  gate.request(req);
  assert.deepEqual(gate.current(), req);
  assert.deepEqual(opened, []);
});

test("Huỷ ⇒ không mở, kể cả khi xác nhận muộn", async () => {
  const { opened, gate } = make();
  gate.request(req);
  gate.cancel();
  await gate.confirm();
  assert.deepEqual(opened, []);
});

test("Mở ⇒ đúng một lần, kể cả bấm hai lần liền", async () => {
  const { opened, gate } = make();
  gate.request(req);
  await Promise.all([gate.confirm(), gate.confirm()]);
  assert.deepEqual(opened, [req.url]);
});

test("kết quả trả về: true khi đã mở, false khi Huỷ, lỗi mở thì reject", async () => {
  const { gate } = make();
  const yes = gate.request(req);
  await gate.confirm();
  assert.equal(await yes, true);
  const no = gate.request(req);
  gate.cancel();
  assert.equal(await no, false);
  const bad = createExternalGate(() => Promise.reject(new Error("no browser")));
  const failing = bad.request(req);
  await bad.confirm();
  await assert.rejects(failing, /no browser/);
});

test("lối ra thứ hai không thay đích đang hỏi", async () => {
  const { opened, gate } = make();
  gate.request(req);
  gate.request({ url: "https://tsumind.com/", destination: "home" });
  await gate.confirm();
  assert.deepEqual(opened, [req.url]);
});

test("modal xác nhận đúng mẫu", () => {
  assert.equal(confirmText(req).title, "Mở trang tải về trên cwico.tsumind.com?");
  assert.equal(confirmText(req).primary, "Mở trang tải về");
  assert.equal(confirmText(req).cancel, "Huỷ");
});

test("giao diện không kêu gọi ủng hộ, đồng hành (ADR-0047 bộ quy ước)", () => {
  for (const file of ["i18n.ts", "api.ts", "external.ts", "components/AboutView.tsx"]) {
    const src = readFileSync(new URL(`../src/${file}`, import.meta.url), "utf8");
    assert.doesNotMatch(src, /[Ủủ]ng hộ|[Đđ]ồng hành|ung-ho|donat/i, file);
  }
});

test("lỗi kiểm cập nhật không lộ địa chỉ", () => {
  const url = "https://github.com/x/latest.json";
  assert.equal(withoutUrls(`error sending request for url (${url})`), "error sending request");
  assert.equal(withoutUrls(`error sending request for url (${url}): timed out`), "error sending request: timed out");
  assert.equal(withoutUrls("the update check did not answer within 5s"), "the update check did not answer within 5s");
});
