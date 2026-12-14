import { readFileSync } from 'node:fs';
import { defineConfig } from 'astro/config';

// Địa chỉ gốc: MỘT chỗ cấu hình (website/site.json), cũng được src/lib/noi-dung.ts dùng.
const { site } = JSON.parse(readFileSync(new URL('./site.json', import.meta.url), 'utf8'));

// Trang tĩnh. CSS tách tệp, script duy nhất là public/js/loc.js (tệp tĩnh) để CSP
// `style-src 'self'; script-src 'self'` cho qua mà không cần 'unsafe-inline'.
export default defineConfig({
  site,
  trailingSlash: 'always',
  compressHTML: true,
  build: { format: 'directory', inlineStylesheets: 'never' },
  vite: {
    server: { fs: { allow: ['..'] } },
    build: { assetsInlineLimit: 0 },
  },
});
