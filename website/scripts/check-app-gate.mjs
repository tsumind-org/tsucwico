// Kiểm cổng phiên bản của app (APP_INTEGRITY 2.2/2.3 + mục 6, ADR-0003 mục 9) trên bản dựng ui/dist, chế độ xem trước
// trình duyệt `?preview=lock` và `?preview=unofficial`, Sáng/Tối × vi/en:
// - nguyên văn tiêu đề + thân + hai nút; ĐÚNG hai nút, không nút đóng/đổi ngôn ngữ;
// - role="dialog" + aria-modal, nhãn/mô tả trỏ đúng; Esc và bấm nền không đóng; Tab không thoát khỏi hộp thoại;
// - axe-core WCAG 2.0/2.1/2.2 A + AA: 0 lỗi.
// Chạy: `npm --prefix ui run build` rồi `npm --prefix website run check:app-gate` (cần Chromium của Playwright).
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
import { dirname, extname, join, normalize, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { AxeBuilder } from '@axe-core/playwright';

const dist = join(dirname(fileURLToPath(import.meta.url)), '../../ui/dist');
const MIME = {
  '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.js': 'text/javascript', '.svg': 'image/svg+xml',
  '.png': 'image/png', '.ico': 'image/x-icon', '.woff2': 'font/woff2', '.json': 'application/json', '.md': 'text/plain',
};

const server = createServer((req, res) => {
  let path = decodeURIComponent(new URL(req.url, 'http://127.0.0.1').pathname);
  if (path.endsWith('/')) path += 'index.html';
  const file = normalize(join(dist, path));
  let body = null;
  if (file.startsWith(dist + sep)) {
    try { body = readFileSync(file); } catch { body = null; }
  }
  if (body === null) { res.writeHead(404); res.end(); return; }
  res.writeHead(200, { 'content-type': MIME[extname(file)] ?? 'application/octet-stream' });
  res.end(body);
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const base = `http://127.0.0.1:${server.address().port}`;

const VERSION = '26.8.1901'; // phiên bản giả của bản xem trước (ui/src/fixtures.ts)
const MONG_DOI = {
  lock: {
    vi: ['Cần cập nhật ứng dụng',
      `Đã có phiên bản 26.12.0101. Để bảo vệ an toàn cho bạn và hệ thống, phiên bản ${VERSION} không còn được sử dụng. Vui lòng cập nhật lên phiên bản mới nhất.`,
      ['Cập nhật ngay', 'Xuất dữ liệu']],
    en: ['Update required',
      `Version 26.12.0101 is available. To keep you and the system safe, version ${VERSION} can no longer be used. Please update to the latest version.`,
      ['Update now', 'Export data']],
  },
  unofficial: {
    vi: ['Phiên bản không chính thức',
      'Ứng dụng này đã bị sửa đổi hoặc không được tải từ nguồn chính thức nên không thể kết nối với hệ thống TsuMIND. Hãy tải bản chính thức tại tsumind.com.',
      ['Tải bản chính thức', 'Xuất dữ liệu']],
    en: ['Unofficial version',
      'This app has been modified or was not downloaded from an official source, so it cannot connect to TsuMIND. Please download the official version from tsumind.com.',
      ['Download official version', 'Export data']],
  },
};

const browser = await chromium.launch();
const tags = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'];
const loi = [];
let soLuot = 0;

for (const che of ['lock', 'unofficial']) {
  for (const theme of ['light', 'dark']) {
    for (const locale of ['vi', 'en']) {
      const ten = `${che}/${theme}/${locale}`;
      const ctx = await browser.newContext({ colorScheme: theme, locale: locale === 'vi' ? 'vi-VN' : 'en-US' });
      await ctx.addInitScript(([t, l]) => {
        localStorage.setItem('cwico.theme', t);
        localStorage.setItem('cwico.locale', l);
      }, [theme, locale]);
      const page = await ctx.newPage();
      const consoleErr = [];
      page.on('pageerror', (e) => consoleErr.push(String(e)));
      await page.goto(`${base}/?preview=${che}`);
      const dialog = page.locator('[role="dialog"][aria-modal="true"]');
      await dialog.waitFor({ timeout: 10_000 });
      const [tieuDe, than, nut] = MONG_DOI[che][locale];

      const ket = await dialog.evaluate((d) => ({
        title: document.getElementById(d.getAttribute('aria-labelledby'))?.textContent?.trim(),
        body: document.getElementById(d.getAttribute('aria-describedby'))?.textContent?.trim(),
        buttons: [...d.querySelectorAll('button')].map((b) => b.textContent.trim()),
        others: document.querySelectorAll('button, a[href], input, select, textarea').length,
        theme: document.documentElement.dataset.theme,
        lang: document.documentElement.lang,
      }));
      const sai = (m) => loi.push(`${ten}: ${m}`);
      if (ket.title !== tieuDe) sai(`tiêu đề "${ket.title}"`);
      if (ket.body !== than) sai(`thân "${ket.body}"`);
      // Nút chính đứng trước trong DOM thứ tự hiển thị đảo (flex-row-reverse) - so tập hợp, không so thứ tự.
      if (JSON.stringify([...ket.buttons].sort()) !== JSON.stringify([...nut].sort())) sai(`nút ${JSON.stringify(ket.buttons)}`);
      if (ket.others !== 2) sai(`toàn trang có ${ket.others} điều khiển (phải đúng 2)`);
      if (ket.theme !== theme) sai(`data-theme ${ket.theme}`);
      if (ket.lang !== locale) sai(`lang ${ket.lang}`);

      // Esc, bấm nền: cổng vẫn còn; Tab vòng quanh không thoát ra ngoài hộp thoại.
      await page.keyboard.press('Escape');
      await page.mouse.click(5, 5);
      for (let i = 0; i < 5; i += 1) {
        await page.keyboard.press('Tab');
        const trong = await dialog.evaluate((d) => d.contains(document.activeElement));
        if (!trong) { sai(`Tab lần ${i + 1} thoát khỏi hộp thoại`); break; }
      }
      await page.keyboard.press('Shift+Tab');
      if (!(await dialog.evaluate((d) => d.contains(document.activeElement)))) sai('Shift+Tab thoát khỏi hộp thoại');
      if ((await dialog.count()) !== 1) sai('cổng biến mất sau Esc/bấm nền');

      const axe = await new AxeBuilder({ page }).withTags(tags).analyze();
      for (const v of axe.violations) sai(`axe ${v.id} (${v.nodes.length}): ${v.help}`);
      // Bấm hai nút (một lượt mỗi màn): thông báo trạng thái hiện trong hộp thoại, cổng vẫn còn, axe vẫn 0 lỗi.
      if (theme === 'light' && locale === 'vi') {
        await dialog.getByRole('button', { name: nut[1] }).click();
        await dialog.getByText('Đã xuất dữ liệu').waitFor({ timeout: 5_000 }).catch(() => sai('Xuất dữ liệu không báo kết quả'));
        // Lối ra trình duyệt: modal xác nhận trước (PRODUCT_POLICY 3.9). Huỷ/Esc ⇒ không mở, không báo "đã mở".
        const mongBao = che === 'lock' ? 'Đã mở trang tải bản mới' : 'Đã mở trang tải bản chính thức';
        await page.evaluate(() => {
          window.__daMo = [];
          window.open = (url) => { window.__daMo.push(String(url)); return null; };
        });
        const xacNhan = page.locator('dialog[data-external-dialog][open]');
        for (const cach of ['Huỷ', 'Escape']) {
          await dialog.getByRole('button', { name: nut[0] }).click();
          await xacNhan.waitFor({ timeout: 5_000 });
          const focus = await page.evaluate(() => document.activeElement?.textContent?.trim());
          if (focus !== 'Huỷ') sai(`modal xác nhận: focus mặc định ở "${focus}"`);
          if (cach === 'Escape') await page.keyboard.press('Escape');
          else await xacNhan.getByRole('button', { name: 'Huỷ' }).click();
          await xacNhan.waitFor({ state: 'detached', timeout: 5_000 }).catch(() => sai(`${cach} không đóng modal xác nhận`));
          if ((await page.evaluate(() => window.__daMo.length)) !== 0) sai(`${cach} mà vẫn mở trình duyệt`);
          if (await dialog.getByText(mongBao).count()) sai(`${cach} mà vẫn báo đã mở`);
        }
        await dialog.getByRole('button', { name: nut[0] }).click();
        await xacNhan.getByRole('button', { name: /^Mở / }).click();
        await dialog.getByText(mongBao).waitFor({ timeout: 5_000 }).catch(() => sai(`${nut[0]} không báo kết quả`));
        if ((await dialog.count()) !== 1) sai('cổng biến mất sau khi bấm nút');
        const axe2 = await new AxeBuilder({ page }).withTags(tags).analyze();
        for (const v of axe2.violations) sai(`axe sau khi bấm ${v.id} (${v.nodes.length}): ${v.help}`);
      }
      for (const e of consoleErr) sai(`lỗi trang: ${e}`);
      soLuot += 1;
      await ctx.close();
    }
  }
}

await browser.close();
server.close();
if (loi.length) {
  console.error(`check-app-gate: ${loi.length} lỗi\n` + loi.map((l) => `  - ${l}`).join('\n'));
  process.exit(1);
}
console.log(`check-app-gate: ${soLuot} lượt (lock/unofficial × Sáng/Tối × vi/en) đạt - nguyên văn, đúng 2 nút, bẫy focus, axe 0 lỗi`);
