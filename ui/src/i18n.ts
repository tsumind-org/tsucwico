/**
 * Bilingual strings.
 *
 * Vietnamese is the default because that is the primary audience; English is
 * kept complete because this ships to the Microsoft Store. A flat key space
 * with a typed `TranslationKey` means a missing translation is a compile
 * error rather than a `[object Object]` in a dialog.
 */

import type { SafetyClass, SourceKind } from "./types";

const vi = {
  "app.title": "TsuCwico",
  "app.subtitle": "Dọn dẹp & gỡ phần mềm Windows chuyên sâu",

  "nav.overview": "Tổng quan",
  "nav.settings": "Cài đặt",
  "nav.software": "Phần mềm",
  "nav.tweaks": "Tinh chỉnh",
  "nav.activity": "Nhật ký",
  "nav.about": "Giới thiệu",

  "scan.run": "Quét hệ thống",
  "scan.rerun": "Quét lại",
  "scan.running": "Đang quét…",
  "scan.quick": "Quét nhanh",
  "scan.full": "Quét đầy đủ",
  "scan.deep": "Quét sâu",
  "scan.deepHint":
    "Bao gồm cả tàn dư, thành phần hệ thống và đo dung lượng đĩa. Chậm hơn đáng kể.",
  "scan.empty": "Chưa quét. Mở “Tổng quan” và nhấn “Quét hệ thống”.",
  "scan.noResults": "Không có mục nào khớp bộ lọc hiện tại.",
  "scan.itemsFound": "mục",
  "scan.reclaimable": "Có thể thu hồi",
  "scan.lastScan": "Lần quét gần nhất",

  "overview.never": "Máy này chưa được quét. Quét để xem phần mềm nào gỡ được.",
  "overview.scanning": "Đang quét hệ thống…",
  "overview.scanned":
    "Lần quét gần nhất lúc {when}: {n} phần mềm, {safe} mục gỡ được an toàn, có thể thu hồi {size}.",
  "overview.viewList": "Xem danh sách phần mềm",
  "settings.title": "Cài đặt",
  "settings.scanTitle": "Quét",

  "filter.search": "Tìm theo tên, nhà phát hành, mã gói…",
  "filter.kindLabel": "Lọc theo loại",
  "filter.safetyLabel": "Lọc theo mức an toàn",
  "filter.sortLabel": "Sắp xếp theo",
  "filter.allKinds": "Tất cả loại",
  "filter.allSafety": "Tất cả mức an toàn",
  "filter.sort": "Sắp xếp",
  "sort.name": "Tên",
  "sort.size": "Dung lượng",
  "sort.safety": "Mức an toàn",
  "sort.publisher": "Nhà phát hành",
  "sort.kind": "Loại",
  "sort.installDate": "Ngày cài",

  "safety.safe": "An toàn",
  "safety.caution": "Cẩn trọng",
  "safety.unknown": "Chưa rõ",
  "safety.critical": "Trọng yếu",
  "safety.safe.short": "Gỡ được, Windows không ảnh hưởng",
  "safety.caution.short": "Gỡ được nhưng mất một tính năng phụ",
  "safety.unknown.short": "Chưa phân loại - hãy tự kiểm tra",
  "safety.critical.short": "Không thể gỡ - hệ điều hành phụ thuộc",

  "kind.registry_uninstall": "Chương trình",
  "kind.appx_package": "Ứng dụng UWP",
  "kind.appx_provisioned": "Gói nạp sẵn",
  "kind.windows_service": "Dịch vụ",
  "kind.scheduled_task": "Tác vụ lập lịch",
  "kind.startup_entry": "Khởi động cùng máy",
  "kind.windows_capability": "Thành phần Windows",
  "kind.optional_feature": "Tính năng tùy chọn",
  "kind.leftover": "Tàn dư",

  "step.create_restore_point": "Tạo điểm khôi phục",
  "step.backup_registry": "Sao lưu registry",
  "step.kill_processes": "Tắt tiến trình",
  "step.stop_services": "Dừng dịch vụ",
  "step.disable_tasks": "Tắt tác vụ lập lịch",
  "step.run_official_uninstaller": "Chạy trình gỡ của nhà phát hành",
  "step.remove_appx_package": "Gỡ ứng dụng UWP",
  "step.remove_appx_provisioned": "Bỏ gói nạp sẵn",
  "step.deep_clean_files": "Dọn thư mục sót lại",
  "step.deep_clean_registry": "Dọn registry sót lại",
  "step.set_service_startup": "Đặt kiểu khởi động dịch vụ",
  "step.set_task_enabled": "Bật hoặc tắt tác vụ lập lịch",
  "step.remove_startup_entry": "Xoá mục khởi động cùng máy",

  "pass.registry": "Chương trình",
  "pass.appx": "Ứng dụng UWP",
  "pass.services": "Dịch vụ",
  "pass.scheduled_tasks": "Tác vụ lập lịch",
  "pass.startup": "Khởi động cùng máy",

  "log.debug": "Chi tiết",
  "log.info": "Thông tin",
  "log.warn": "Lưu ý",
  "log.error": "Lỗi",

  "select.all": "Chọn tất cả mục An toàn",
  "select.none": "Bỏ chọn tất cả",
  "select.count": "đã chọn",
  "select.blocked": "Mục Trọng yếu không thể chọn",

  "action.review": "Xem kế hoạch",
  "action.preview": "Chạy thử (không thay đổi gì)",
  "action.remove": "Gỡ bỏ",
  "action.cancel": "Hủy",
  "action.close": "Đóng",
  "action.back": "Quay lại",
  "action.confirm": "Tôi hiểu, tiếp tục",
  "action.details": "Chi tiết",
  "action.copy": "Sao chép",
  "action.openBackups": "Mở thư mục sao lưu",

  "plan.title": "Kế hoạch gỡ bỏ",
  "plan.steps": "bước",
  "plan.rejected": "Bị bỏ qua vì lý do an toàn",
  "plan.deepClean": "Xóa tận gốc tàn dư (thư mục + Registry)",
  "plan.deepCleanHint":
    "Đang tắt. Bật thì ngoài việc gỡ, TsuCwico xóa thêm các thư mục và khóa Registry còn sót lại của những mục đã chọn, liệt kê bên dưới. Khóa Registry được sao lưu .reg trước khi xóa.",
  "plan.deepCleanFiles": "Thư mục sẽ xóa",
  "plan.deepCleanRegistry": "Khóa và giá trị Registry sẽ xóa",
  "plan.deepCleanNone": "Không tìm thấy tàn dư nào cần xóa cho các mục đã chọn.",
  "plan.restorePoint": "Tạo điểm khôi phục hệ thống trước khi gỡ",
  "plan.registryBackup": "Xuất sao lưu .reg cho các khóa sẽ can thiệp",
  "plan.killProcesses": "Tắt tiến trình đang chạy của phần mềm",
  "plan.dryRun": "Chỉ chạy thử - không thay đổi hệ thống",
  "plan.empty": "Không còn mục nào sau khi kiểm tra an toàn.",
  "plan.confirmTitle": "Xác nhận thao tác không thể hoàn tác dễ dàng",
  "plan.confirmBody":
    "Bạn sắp gỡ bỏ phần mềm khỏi máy này. Điểm khôi phục hệ thống và bản sao lưu .reg sẽ được tạo trước, nhưng hãy chắc chắn bạn thực sự không cần những mục dưới đây.",

  "confirm.caution.title": "Mục này cần xác nhận riêng",
  "confirm.caution.body":
    "Mục này được phân loại Cẩn trọng hoặc Chưa rõ. Gỡ bỏ sẽ thành công, nhưng bạn có thể mất một tính năng.",

  "run.title": "Đang thực hiện",
  "run.done": "Hoàn tất",
  "run.succeeded": "thành công",
  "run.failed": "thất bại",
  "run.skipped": "bỏ qua",
  "run.freed": "đã giải phóng",
  "run.restorePointCreated": "Đã tạo điểm khôi phục",
  "run.rebootRequired": "Cần khởi động lại máy để hoàn tất.",
  "run.transactionLog": "Nhật ký giao dịch",

  "tweaks.title": "Tinh chỉnh hệ thống",
  "tweaks.subtitle":
    "Từng thay đổi đều có thể bật/tắt riêng và hầu hết đều hoàn tác được.",
  "tweaks.recommended": "Chọn bộ khuyến nghị",
  "tweaks.apply": "Áp dụng đã chọn",
  "tweaks.revert": "Hoàn tác đã chọn",
  "tweaks.oneWay": "Không thể hoàn tác",
  "tweaks.requiresRestart": "Cần khởi động lại",

  "activity.title": "Nhật ký hoạt động",
  "activity.empty": "Chưa có hoạt động nào trong phiên này.",

  "about.title": "Giới thiệu",
  "about.engine": "Bộ máy",
  "about.safetyDb": "Cơ sở dữ liệu an toàn",
  "about.rules": "quy tắc",
  "about.backupDir": "Thư mục sao lưu",
  "about.os": "Hệ điều hành",
  "about.release": "Bản phát hành",
  "about.arch": "Kiến trúc",
  "about.website": "Trang TsuCwico",
  "about.madeBy": "Một sản phẩm của",
  "about.localData": "Dữ liệu chỉ ở máy này",
  "about.localDataBody": "TsuCwico không có tài khoản, không thu thập và không gửi dữ liệu của bạn. Ứng dụng chỉ dùng mạng để kiểm tra phiên bản mới và tải bản cập nhật đã ký; các yêu cầu đó không mang thông tin gì về máy tính hay về bạn.",
  "pager.label": "Số bản ghi mỗi trang",
  "pager.perPage": "/ trang",
  "pager.items": "mục",
  "pager.filteredFrom": "(lọc từ {n})",
  "pager.selected": "Đã chọn {n} mục",
  "pager.announce": "Đang hiển thị {from} đến {to} trong {total} mục",
  "pager.nav": "Phân trang",
  "pager.prev": "Trang trước",
  "pager.next": "Trang sau",
  "pager.software": "Danh sách phần mềm",
  "pager.tweaks": "Danh mục tinh chỉnh",
  "pager.plan": "Các mục trong kế hoạch",

  "elevation.required": "Chưa có quyền Administrator",
  "elevation.body":
    "Quét vẫn chạy được nhưng danh sách sẽ thiếu, và không thể gỡ bất cứ thứ gì. Hãy khởi động lại với quyền quản trị.",
  "elevation.relaunch": "Khởi động lại với quyền Administrator",
  "elevation.ok": "Đang chạy với quyền Administrator",

  "restore.unavailable": "System Protection đang tắt",
  "restore.unavailableBody":
    "Không thể tạo điểm khôi phục. Hãy bật System Protection cho ổ hệ thống trong Settings › System › About › System protection trước khi gỡ bất cứ thứ gì.",

  "detail.publisher": "Nhà phát hành",
  "detail.version": "Phiên bản",
  "detail.size": "Dung lượng",
  "detail.installed": "Ngày cài",
  "detail.location": "Vị trí cài đặt",
  "detail.registryKey": "Khóa Registry",
  "detail.uninstallString": "Lệnh gỡ",
  "detail.quietUninstall": "Lệnh gỡ im lặng",
  "detail.package": "Tên gói",
  "detail.service": "Tên dịch vụ",
  "detail.processes": "Tiến trình",
  "detail.running": "Đang chạy",
  "detail.why": "Vì sao được phân loại như vậy",

  "error.title": "Đã xảy ra lỗi",
  "update.downloading": "Đang tải…",
  "update.installing": "Đang cài đặt…",
  "update.restarting": "Sắp khởi động lại…",
  "update.failed": "Cập nhật không thành công",
  "update.cancel": "Huỷ",
  "update.retry": "Thử lại",
  "update.manual": "Tải thủ công",
  "update.checking": "Đang kiểm tra cập nhật…",
  "update.checkFailed": "Chưa kiểm tra được cập nhật",
  "update.checkFailedBody":
    "Không kết nối được máy chủ cập nhật, phần mềm vẫn dùng bình thường. Sẽ kiểm tra lại ở lần khởi động sau.",
  "update.upToDate": "Đang dùng phiên bản mới nhất",
  "gate.opened": "Đã mở trang tải bản mới trong trình duyệt. Cài xong, hãy mở lại ứng dụng.",
  "gate.openFailed": "Chưa mở được trang tải bản mới",
  "gate.scoopCopied": "Đã sao chép lệnh cập nhật. Dán vào PowerShell rồi nhấn Enter:",
  "gate.scoopRun": "Chạy lệnh sau trong PowerShell:",
  "gate.downloadOpened": "Đã mở trang tải bản chính thức trong trình duyệt.",
  "export.done": "Đã xuất dữ liệu",
  "export.doneBody": "tệp",
  "export.failed": "Chưa xuất được dữ liệu",
  "export.title": "Xuất dữ liệu",
  "export.hint": "Lưu thư mục sao lưu (.reg, kịch bản khôi phục, nhật ký giao dịch) và cài đặt hiển thị thành một tệp .tsubak.",
  "theme.group": "Giao diện",
  "theme.light": "Sáng",
  "theme.dark": "Tối",
  "theme.system": "Hệ thống",
} as const;

export type TranslationKey = keyof typeof vi;

export function translator() {
  return (key: TranslationKey): string => vi[key];
}

export function safetyLabel(safety: SafetyClass): string {
  return translator()(`safety.${safety}` as TranslationKey);
}

export function safetyBlurb(safety: SafetyClass): string {
  return translator()(`safety.${safety}.short` as TranslationKey);
}

export function kindLabel(kind: SourceKind): string {
  return translator()(`kind.${kind}` as TranslationKey);
}

const known = (key: string, fallback: string): string => (vi as Record<string, string>)[key] ?? fallback;

/** Name of a plan step: `kill_processes` (events) or `killProcesses` (plan). */
export function stepLabel(step: string): string {
  return known(`step.${step.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`)}`, step);
}

/** Name of a scan pass; the preview build reports the item kind instead. */
export function passLabel(pass: string): string {
  return known(`pass.${pass}`, known(`kind.${pass}`, pass));
}

export function levelLabel(level: string): string {
  return known(`log.${level.toLowerCase()}`, level);
}

/** Byte counts, in Vietnamese conventions. */
export function formatBytes(bytes: number | undefined): string {
  if (bytes === undefined || bytes === 0) return "-";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit + 1 < units.length) {
    value /= 1024;
    unit += 1;
  }
  const formatted = new Intl.NumberFormat("vi-VN", {
    maximumFractionDigits: unit === 0 ? 0 : 1,
  }).format(value);
  return `${formatted} ${units[unit]}`;
}

const pad2 = (n: number) => String(n).padStart(2, "0");

/**
 * `HH:mm DD/MM/YYYY` in local time - the date format is
 * mandatory across the tsumind ecosystem (DESIGN_SYSTEM.md section 4), so it
 * does not follow the locale the way `Intl` would ("9 thg 11, 2026").
 */
export function formatDateTime(iso: string | undefined): string {
  if (!iso) return "-";
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return `${pad2(date.getHours())}:${pad2(date.getMinutes())} ${formatDate(date)}`;
}

/** `DD/MM/YYYY`. A bare `YYYY-MM-DD` is read as that calendar day, not as UTC midnight. */
export function formatDate(value: string | Date | undefined): string {
  if (!value) return "-";
  if (typeof value === "string") {
    const m = value.match(/^(\d{4})-(\d{2})-(\d{2})$/);
    if (m) return `${m[3]}/${m[2]}/${m[1]}`;
  }
  const date = typeof value === "string" ? new Date(value) : value;
  if (Number.isNaN(date.getTime())) return String(value);
  return `${pad2(date.getDate())}/${pad2(date.getMonth() + 1)}/${date.getFullYear()}`;
}
