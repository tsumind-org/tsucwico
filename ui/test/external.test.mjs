import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createExternalGate, confirmText, supportText } from "../src/external.ts";

const req = { url: "https://tsumind.com/ung-ho?app=tsucwico", destination: "support" };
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
  assert.equal(confirmText("vi", req).title, "Mở trang đồng hành trên tsumind.com?");
  assert.equal(confirmText("vi", req).primary, "Mở trang đồng hành");
  assert.equal(confirmText("vi", req).cancel, "Huỷ");
});

test("modal Đồng hành đúng nguyên văn mẫu của bộ quy ước", () => {
  const mau = readFileSync(
    new URL("../../.standards/docs/templates/UNG_HO_VA_MO_NGOAI_APP.md", import.meta.url),
    "utf8",
  );
  const t = supportText("vi");
  for (const chuoi of [t.title, t.primary, t.close, ...t.paragraphs]) {
    assert.ok(mau.includes(`| ${chuoi.replaceAll("TsuCwico", "{ten}")} |`), chuoi);
  }
  assert.equal(t.button, "Đồng hành");
});

test("giao diện không còn chữ Ủng hộ", () => {
  for (const file of ["i18n.ts", "external.ts", "components/AboutView.tsx"]) {
    const src = readFileSync(new URL(`../src/${file}`, import.meta.url), "utf8");
    assert.doesNotMatch(src, /[Ủủ]ng hộ/, file);
  }
});
