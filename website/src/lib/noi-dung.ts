// Nội dung trang lấy trực tiếp từ repo (một nguồn chân lý): data/*.json, docs/*.md, CHANGELOG.md.
// Không chép tay số liệu vào trang - số quy tắc, số tinh chỉnh, phiên bản đều đọc lúc build.
import { readFileSync } from 'node:fs';
import { dirname, join, normalize } from 'node:path';
import { Marked } from 'marked';
import cauHinhSite from '../../site.json';

// Chỉ để đọc bản phát hành lúc build. MUST NOT đưa ra trang (PRODUCT_POLICY 3.10, ADR-0046 bộ quy ước).
const REPO = 'tsumind-org/tsucwico'; // GHLINK-MAY: gọi API đọc bản phát hành lúc build
/** Địa chỉ gốc website: đọc từ website/site.json (MỘT chỗ cấu hình, cùng astro.config.mjs). */
export const SITE: string = cauHinhSite.site;
export const SAN_PHAM = 'TsuCwico';

// Gốc repo: build chạy trong website/ (npm run build), nên gốc là thư mục cha.
const GOC = normalize(join(process.cwd(), '..'));

export function docTep(duongDan: string): string {
  return readFileSync(join(GOC, duongDan), 'utf8').replace(/^﻿/, '');
}

// ---------------------------------------------------------------------------
// Cơ sở dữ liệu an toàn và danh mục tinh chỉnh
// ---------------------------------------------------------------------------

export type LopAnToan = 'safe' | 'caution' | 'critical';
type SongNgu = { en: string; vi: string };

export interface QuyTac {
  id: string;
  class: LopAnToan;
  label?: SongNgu;
  match: { exact?: string[]; contains?: string[]; regex?: string[]; kinds?: string[] };
  reason: SongNgu;
  description?: SongNgu;
  tags?: string[];
  processes?: string[];
  services?: string[];
  tasks?: string[];
  leftovers?: { paths?: string[]; registry?: string[] };
}

export interface TinhChinh {
  id: string;
  category: string;
  title: SongNgu;
  description: SongNgu;
  safety: 'safe' | 'caution';
  recommended?: boolean;
  requiresRestart?: boolean;
  tags?: string[];
  apply: { op: string; key?: string; name?: string; value?: string }[];
  revert: { op: string }[];
}

export const CSDL = JSON.parse(docTep('data/safety-db.json')) as {
  version: string;
  updated: string;
  rules: QuyTac[];
};
export const TINH_CHINH = JSON.parse(docTep('data/tweaks.json')) as { version: string; tweaks: TinhChinh[] };

export const TEN_LOP: Record<LopAnToan | 'unknown', { ten: string; y: string }> = {
  safe: { ten: 'An toàn', y: 'Không ảnh hưởng chức năng của Windows' },
  caution: { ten: 'Cẩn trọng', y: 'Gỡ được nhưng mất một tính năng phụ; phải xác nhận từng mục' },
  critical: { ten: 'Trọng yếu', y: 'Gỡ sẽ hỏng khởi động, đăng nhập, bảo mật hoặc shell; bị chặn cứng' },
  unknown: { ten: 'Chưa rõ', y: 'Không khớp quy tắc nào; không bao giờ được coi là An toàn' },
};

export const TEN_NHOM: Record<string, string> = {
  privacy: 'Quyền riêng tư',
  explorer: 'File Explorer',
  performance: 'Hiệu năng',
  developer: 'Nhà phát triển',
  gaming: 'Chơi game',
  interface: 'Giao diện',
  network: 'Mạng',
  cleanup: 'Dọn dẹp',
};

/**
 * Tên hiển thị của quy tắc. `label` là tùy chọn trong schema (cwico-core: Option<LocalizedText>);
 * không có thì lấy mẫu khớp đúng tên đầu tiên dạng chữ thường (không phải tên gói có dấu chấm), viết hoa chữ đầu.
 */
export function tenQuyTac(r: QuyTac): { vi: string; en: string } {
  if (r.label) return r.label;
  const mau = r.match.exact?.find((x) => !x.includes('.')) ?? r.match.exact?.[0] ?? r.id;
  const ten = mau.replace(/\b\p{L}/gu, (c) => c.toUpperCase());
  return { vi: ten, en: ten };
}

export function demLop(): Record<LopAnToan, number> {
  const dem: Record<LopAnToan, number> = { safe: 0, caution: 0, critical: 0 };
  for (const r of CSDL.rules) dem[r.class] += 1;
  return dem;
}

/** Chuỗi tìm kiếm đã chuẩn hóa (NFC, chữ thường, bỏ dấu, đ -> d) - SEARCH_AND_FILTER.md mục 3. */
export function chuanHoa(s: string): string {
  return s
    .normalize('NFC')
    .toLowerCase()
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .replace(/đ/g, 'd')
    .replace(/\s+/g, ' ')
    .trim();
}

// ---------------------------------------------------------------------------
// Markdown của repo -> HTML
// ---------------------------------------------------------------------------

/** Tệp của repo có trang riêng trên website. Tệp khác không có trang: chỉ hiện chữ, không liên kết. */
const TRANG_MD: Record<string, string> = {
  'CHANGELOG.md': '/nhat-ky/',
  'SECURITY.md': '/bao-mat/',
  'README.md': '/',
  'data/safety-db.json': '/co-so-du-lieu/',
  'data/tweaks.json': '/tinh-chinh/',
};

/** Slug kiểu GitHub: chữ thường, bỏ dấu câu, khoảng trắng -> "-" (giữ chữ có dấu tiếng Việt). */
export function slug(text: string): string {
  // Bỏ thẻ HTML lặp tới khi hết (một lượt có thể để lại thẻ ghép lồng như "<scr<b>ipt>")
  let s = text.toLowerCase().trim();
  for (let truoc = ''; truoc !== s; ) {
    truoc = s;
    s = s.replace(/<[^<>]*>/g, '');
  }
  return s.replace(/[^\p{L}\p{N}\s_-]/gu, '').replace(/\s/g, '-');
}

// Địa chỉ mã nguồn của hệ trên GitHub, kể cả nhúng trong tham số (vd. scorecard.dev): website không dẫn tới (PRODUCT_POLICY 3.10).
const LA_GITHUB_HE = /(github\.com|githubusercontent\.com)(\/|%2F)(tsumind-org|tsudev-org|tsudev-tsudev|tsumind-dev|tsumind-tsudev)\b/i;   // TMNC-EXCEPTION: regex chặn tên tổ chức cũ

// Đích của liên kết trong tệp .md; null = không có trang tương ứng, bỏ liên kết.
function viTriLienKet(href: string, tepMd: string): string | null {
  if (/^(https?:|mailto:|#)/.test(href)) return LA_GITHUB_HE.test(href) ? null : href;
  const [duong, neo] = href.split('#', 2);
  const tuyetDoi = normalize(join(dirname(tepMd), decodeURI(duong))).replace(/\\/g, '/').replace(/\/$/, '');
  if (tuyetDoi.startsWith('docs/screenshots/')) return '/anh/' + tuyetDoi.slice('docs/screenshots/'.length);
  const trang = TRANG_MD[tuyetDoi];
  if (trang) return neo ? `${trang}#${neo}` : trang;
  return null;
}

/** Liên kết ngoài = http(s) tới host khác trang này (so hostname, không so chuỗi đầu). */
export function laNgoai(href: string): boolean {
  if (!/^https?:/i.test(href)) return false;
  try {
    return new URL(href).hostname.toLowerCase() !== new URL(SITE).hostname;
  } catch {
    return true;
  }
}

/**
 * Markdown của repo -> HTML: sửa liên kết tương đối, id cho tiêu đề, rel cho liên kết ngoài.
 * Bỏ khối căn giữa đầu tệp (logo + wordmark của README trên GitHub) - website đã có đầu trang riêng.
 */
export function renderMd(md: string, tepMd: string): string {
  const sach = md.replace(/^<div align="center">[\s\S]*?<\/div>\s*/m, '').replace(/^#\s+.+\n/m, '');
  const marked = new Marked({ gfm: true });
  // CHANGELOG lặp "Added/Changed/Fixed" ở mỗi bản: id trùng phá liên kết neo và bị cổng quét giao diện bắt.
  // Id lặp lại thì thêm hậu tố -2, -3... (cùng cách GitHub đánh neo).
  const daDung = new Map<string, number>();
  marked.use({
    renderer: {
      heading({ tokens, depth }) {
        const text = this.parser.parseInline(tokens);
        const goc = slug(text);
        const lan = (daDung.get(goc) ?? 0) + 1;
        daDung.set(goc, lan);
        const id = lan === 1 ? goc : `${goc}-${lan}`;
        return `<h${depth} id="${id}">${text}</h${depth}>\n`;
      },
      link({ href, title, tokens }) {
        const text = this.parser.parseInline(tokens);
        const dich = viTriLienKet(href, tepMd);
        if (dich === null) return text;
        const ngoai = laNgoai(dich) ? ' target="_blank" rel="noopener noreferrer"' : '';
        return `<a href="${dich}"${title ? ` title="${title}"` : ''}${ngoai}>${text}</a>`;
      },
      image({ href, title, text }) {
        const nguon = viTriLienKet(href, tepMd);
        return nguon === null ? text : `<img src="${nguon}" alt="${text}"${title ? ` title="${title}"` : ''} loading="lazy">`;
      },
      // HTML thô trong Markdown (thẻ <div>, <picture> của README GitHub) không đưa lên website.
      html() {
        return '';
      },
    },
  });
  return (marked.parse(sach, { async: false }) as string)
    .replace(/<table>/g, '<div class="bang" tabindex="0"><table>')
    .replace(/<\/table>/g, '</table></div>')
    .replace(/<pre>/g, '<pre tabindex="0">');
}

/** Một mục `## ...` của tệp Markdown (tới mục `##` kế tiếp), dùng để ghép nội dung README. */
export function mucMd(tepMd: string, tieuDe: string): string {
  const md = docTep(tepMd);
  const dau = md.indexOf(`\n## ${tieuDe}\n`);
  if (dau < 0) throw new Error(`Không thấy mục "## ${tieuDe}" trong ${tepMd}`);
  const sau = md.indexOf('\n## ', dau + 4);
  return md.slice(dau + 1, sau < 0 ? undefined : sau).replace(/^## .+\n/, '').replace(/\n---\s*$/, '');
}

// ---------------------------------------------------------------------------
// Bản phát hành (GitHub Releases, đọc lúc build)
// ---------------------------------------------------------------------------

export interface GoiTai { loai: 'exe' | 'msi' | 'cli'; ten: string; url: string; sha256: string; kichThuoc: number }
export interface BanPhatHanh { tag: string; phienBan: string; ngay: string; goi: GoiTai[]; coSigstore: boolean; coSbom: boolean }

let boNho: Promise<BanPhatHanh> | undefined;

/** Bản phát hành mới nhất. SHA-256 lấy từ trường `digest` mà GitHub tự tính cho mỗi tệp. */
export function banMoiNhat(): Promise<BanPhatHanh> {
  boNho ??= (async () => {
    const headers: Record<string, string> = {
      Accept: 'application/vnd.github+json',
      'User-Agent': 'tsucwico-website',
    };
    if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
    const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, { headers });
    if (!res.ok) throw new Error(`GitHub API ${res.status}`);
    const r = (await res.json()) as {
      tag_name: string;
      published_at: string;
      assets: { name: string; size: number; digest?: string | null }[];
    };
    const goi = r.assets
      .filter((a) => /\.(exe|msi)$/.test(a.name))
      .map((a) => ({
        // Tệp CLI (`..._windows-x64-cli.exe`; `..._x64-cli.exe` tới 26.11.1002) không phải bộ cài.
        loai: (a.name.endsWith('-cli.exe') ? 'cli' : a.name.endsWith('.exe') ? 'exe' : 'msi') as GoiTai['loai'],
        ten: a.name,
        // Nút tải đi qua chính website: public/_redirects chuyển tiếp /tai/<thẻ>/<tệp> (ADR-0046 mục 2.1).
        url: `/tai/${encodeURIComponent(r.tag_name)}/${encodeURIComponent(a.name)}`,
        sha256: a.digest?.startsWith('sha256:') ? a.digest.slice(7) : '',
        kichThuoc: a.size,
      }))
      .sort((a, b) => ['exe', 'msi', 'cli'].indexOf(a.loai) - ['exe', 'msi', 'cli'].indexOf(b.loai));
    const [, y, m, d] = r.published_at.match(/^(\d{4})-(\d{2})-(\d{2})/) ?? [];
    return {
      tag: r.tag_name,
      // Thẻ `v26.11.1901` (VERSIONING.md 2.2); tới 26.11.1002 là `tsudev-cwico-v26.11.10.2`.
      phienBan: r.tag_name.replace(/^(?:(?:tsucwico|tsudev-cwico)-)?v/, ''),
      ngay: `${d}/${m}/${y}`,
      goi,
      // Trang chỉ khai những gì bản này có thật.
      coSigstore: r.assets.some((a) => a.name.endsWith('.sigstore.json')),
      coSbom: r.assets.some((a) => /\.(spdx|cdx)\.json$/.test(a.name)),
    };
  })();
  return boNho;
}

export const mb = (b: number) => `${(b / 1024 / 1024).toFixed(1).replace('.', ',')} MB`;

// ---------------------------------------------------------------------------
// Cài bằng lệnh (phiếu 20261114-02): sinh lúc build từ catalog chính thức của các kho gói
// ---------------------------------------------------------------------------

export interface LenhCai { kenh: string; heDieuHanh: 'Windows' | 'macOS' | 'Linux'; lenh: string[] }

/** Một nguồn: `packaging/package.json`. Mã winget giữ ở đó (manifest nằm ở microsoft/winget-pkgs). */
export const GOI = JSON.parse(docTep('packaging/package.json')) as { name: string; winget?: string; homepage: string; channels: string[] };

const KHO_GOI = {
  pkg: 'https://pkg.tsudev.com/catalog.json',
  scoop: 'https://raw.githubusercontent.com/tsumind-org/scoop-bucket/main/catalog.json',
  brew: 'https://raw.githubusercontent.com/tsumind-org/homebrew-tap/main/catalog.json',
} as const;

interface GoiKho { name: string; homepage: string; replacedBy?: string; install?: string }

async function taiKho(ten: keyof typeof KHO_GOI): Promise<GoiKho[]> {
  const url = KHO_GOI[ten];
  // Tải lỗi thì build THẤT BẠI - không lặng lẽ ra khối rỗng (phiếu 20261114-02 mục 2).
  const res = await fetch(url, { signal: AbortSignal.timeout(20000) }).catch((e) => {
    throw new Error(`Cài bằng lệnh: không tải được ${url}: ${e}`);
  });
  if (!res.ok) throw new Error(`Cài bằng lệnh: ${url} trả ${res.status}`);
  const cat = (await res.json()) as { schema: number; packages: GoiKho[] };
  if (cat.schema !== 1 || !Array.isArray(cat.packages)) throw new Error(`Cài bằng lệnh: ${url} sai hợp đồng schema 1`);
  const nha = GOI.homepage.replace(/\/$/, '');
  return cat.packages.filter((p) => !p.replacedBy && p.homepage?.replace(/\/$/, '') === nha);
}

let boNhoLenh: Promise<LenhCai[]> | undefined;

/** Mọi kênh đang có của app, đúng thứ tự Windows -> macOS -> Linux. Tên gói lấy từ kho, không gõ tay. */
export function lenhCai(): Promise<LenhCai[]> {
  boNhoLenh ??= (async () => {
    const [pkg, scoop, brew] = await Promise.all([taiKho('pkg'), taiKho('scoop'), taiKho('brew')]);
    const ds: LenhCai[] = [];
    if (GOI.winget) ds.push({ kenh: 'winget', heDieuHanh: 'Windows', lenh: [`winget install --id ${GOI.winget} -e`] });
    for (const p of scoop)
      ds.push({ kenh: 'Scoop', heDieuHanh: 'Windows', lenh: ['scoop bucket add tsumind https://tsumind.com/git/scoop-bucket', `scoop install tsumind/${p.name}`] });
    for (const p of brew) ds.push({ kenh: 'Homebrew', heDieuHanh: 'macOS', lenh: [`brew install tsumind-org/tap/${p.name}`] });
    for (const p of pkg) {
      ds.push({ kenh: 'APT', heDieuHanh: 'Linux', lenh: [`sudo apt install ${p.name}`] });
      ds.push({ kenh: 'DNF', heDieuHanh: 'Linux', lenh: [`sudo dnf install ${p.name}`] });
    }
    return ds;
  })();
  return boNhoLenh;
}
