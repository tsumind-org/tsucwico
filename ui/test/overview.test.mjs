// Màn đầu phẳng (DESIGN_SYSTEM 5.1, ADR-0074): câu trạng thái nói thật, xoá tàn dư không đánh dấu sẵn,
// giao diện app không bóng/kính mờ/chuyển màu/xê dịch khi rê chuột. Chạy: npm --prefix ui test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { overviewState, deepCleanTargets } from "../src/overview.ts";
import { TABS } from "../src/resume.ts";

test("trạng thái: chưa quét, đang quét, đã quét", () => {
  assert.deepEqual(overviewState(false, null), { kind: "never" });
  assert.deepEqual(overviewState(true, null), { kind: "scanning" });
  assert.deepEqual(overviewState(true, { items: [], stats: { reclaimableBytes: 0 } }), { kind: "scanning" });
  const report = {
    items: [{ safety: "safe" }, { safety: "caution" }, { safety: "safe" }],
    stats: { reclaimableBytes: 2048 },
  };
  assert.deepEqual(overviewState(false, report), { kind: "scanned", total: 3, safe: 2, reclaimableBytes: 2048 });
});

test("cột trái có Tổng quan đầu tiên, Cài đặt và Giới thiệu", () => {
  assert.equal(TABS[0], "overview");
  assert.ok(TABS.includes("settings"));
  assert.ok(TABS.includes("about"));
});

test("danh sách tàn dư lấy từ kế hoạch: thư mục, khoá và giá trị registry", () => {
  const out = deepCleanTargets([
    { kind: "killProcesses", executables: ["a.exe"] },
    { kind: "deepCleanFiles", paths: ["C:\\Users\\x\\AppData\\Local\\Foo"] },
    { kind: "deepCleanRegistry", keys: ["HKCU\\Software\\Foo"], values: ["HKCU\\Software\\Run\\Foo"] },
    { kind: "deepCleanFiles", paths: "không phải mảng" },
  ]);
  assert.deepEqual(out.files, ["C:\\Users\\x\\AppData\\Local\\Foo"]);
  assert.deepEqual(out.registry, ["HKCU\\Software\\Foo", "HKCU\\Software\\Run\\Foo"]);
  assert.deepEqual(deepCleanTargets([]), { files: [], registry: [] });
});

test("xoá tận gốc tàn dư không được đánh dấu sẵn", () => {
  const app = readFileSync(new URL("../src/App.tsx", import.meta.url), "utf8");
  assert.match(app, /\[deepClean, setDeepClean\] = useState\(false\)/);
  assert.doesNotMatch(app, /\[deepClean, setDeepClean\] = useState\(true\)/);
});

test("giao diện app phẳng: không bóng, kính mờ, chuyển màu, xê dịch, màu viết cứng", () => {
  const dir = new URL("../src/", import.meta.url);
  const files = ["index.css", "App.tsx", ...readdirSync(new URL("components/", dir)).map((f) => `components/${f}`)];
  const banned = [
    [/box-?shadow/i, "bóng"],
    [/drop-shadow|\bshadow-/i, "bóng"],
    [/backdrop-filter|backdrop-blur|blur\(/i, "kính mờ"],
    [/linear-gradient|radial-gradient|conic-gradient|bg-gradient/i, "chuyển màu"],
    [/hover:scale|scale-\d|translate[XY]?\(|hover:-translate|hover:opacity|group-hover:scale/i, "xê dịch khi rê chuột"],
    [/#[0-9a-fA-F]{3,8}\b(?![^\n]*\/\/)/, "màu hex viết cứng"],
  ];
  for (const file of files) {
    const text = readFileSync(new URL(file, dir), "utf8");
    for (const [re, why] of banned) {
      // keyframe cwico-sweep là thanh tiến trình, không phải rê chuột
      const scan = file === "index.css" ? text.replace(/@keyframes cwico-sweep[\s\S]*?\n}\n/, "") : text;
      assert.doesNotMatch(scan.replace(/\/\*[\s\S]*?\*\//g, ""), re, `${file}: ${why}`);
    }
  }
});

test("đổi ô xoá tận gốc thì không chạy được kế hoạch cũ", () => {
  const app = readFileSync(new URL("../src/App.tsx", import.meta.url), "utf8");
  assert.match(app, /busy=\{running \|\| planBuilding\}/);
  assert.match(app, /setPlanOpen\(false\);\s*setPlan\(null\);\s*handleError\(cause\)/);
});
