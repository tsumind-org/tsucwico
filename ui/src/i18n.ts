/**
 * Bilingual strings.
 *
 * Vietnamese is the default because that is the primary audience; English is
 * kept complete because this ships to the Microsoft Store. A flat key space
 * with a typed `TranslationKey` means a missing translation is a compile
 * error rather than a `[object Object]` in a dialog.
 */

import type { Locale, SafetyClass, SourceKind } from "./types";

const vi = {
  "app.title": "TsuCwico",
  "app.subtitle": "Dọn dẹp & gỡ phần mềm Windows chuyên sâu",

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
  "scan.empty": "Chưa quét. Nhấn “Quét hệ thống” để bắt đầu.",
  "scan.noResults": "Không có mục nào khớp bộ lọc hiện tại.",
  "scan.itemsFound": "mục",
  "scan.reclaimable": "Có thể thu hồi",
  "scan.lastScan": "Lần quét gần nhất",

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
  "about.donate": "Ủng hộ TsuMIND",
  "about.donateNote": "Ủng hộ tự nguyện, 100% tới nhà phát triển, không mở khóa tính năng nào.",
  "about.localData": "Dữ liệu chỉ ở máy này",
  "about.localDataBody": "TsuCwico không cần tài khoản và không gửi dữ liệu nào lên internet hay đám mây. Kết nối duy nhất là kiểm tra bản cập nhật, không kèm thông tin gì về máy hay về bạn. Chỉ khi bạn tự đăng nhập TsuMIND (không bắt buộc), ứng dụng mới hỏi tsumind.com trạng thái Pro của tài khoản, kèm một mã cài đặt ngẫu nhiên - không gửi dữ liệu của máy.",
  "account.title": "Tài khoản TsuMIND",
  "account.optional": "Chưa đăng nhập. Không bắt buộc: mọi tính năng của TsuCwico dùng được khi chưa đăng nhập. Đăng nhập tài khoản TsuMIND để nhận huy hiệu và quyền lợi Pro.",
  "account.signIn": "Đăng nhập trên trình duyệt",
  "account.why": "Vì sao nên đăng nhập?",
  "account.openPage": "Mở trang tài khoản",
  "account.delete": "Xoá tài khoản",
  "account.deleteTitle": "Xoá tài khoản TsuMIND?",
  "account.deleteBody": "Tài khoản dùng chung cho mọi sản phẩm TsuMIND. Bước tiếp theo mở trang bảo mật trên tsumind.com để bạn xác thực lại và gửi yêu cầu xoá. Dữ liệu trên máy này không bị đụng tới.",
  "account.deleteConfirm": "Mở trang xoá tài khoản",
  "account.sessionExpired": "Phiên đã hết hạn - Đăng nhập lại.",
  "account.state.restricted": "Tài khoản bị hạn chế",
  "account.state.suspended": "Tài khoản tạm khoá",
  "account.state.locked": "Tài khoản đang khoá",
  "account.state.pending_deletion": "Tài khoản chờ xoá",
  "account.reason.account_restricted": "Quá hạn xác minh email. Xác minh trên trang tài khoản để gỡ hạn chế.",
  "account.reason.account_suspended": "Tài khoản bị tạm khoá do vi phạm hoặc dấu hiệu bất thường.",
  "account.reason.account_locked": "Đăng nhập sai quá nhiều lần. Khoá tự mở sau một thời gian.",
  "account.reason.account_deactivated": "Tài khoản đang bị vô hiệu hoá.",
  "account.reason.account_pending_deletion": "Bạn đã yêu cầu xoá tài khoản.",
  "account.reason.other": "Xem chi tiết trên trang tài khoản.",
  "account.stateHint": "Mọi tính năng chạy trên máy này vẫn dùng được.",
  "account.appeal": "Khiếu nại",
  "account.signingIn": "Đang chờ trình duyệt…",
  "account.signingInHint": "Hoàn tất đăng nhập trong trình duyệt vừa mở rồi quay lại đây.",
  "account.cancel": "Huỷ",
  "account.signOut": "Đăng xuất",
  "account.signedIn": "Đã đăng nhập",
  "account.free": "Bản miễn phí",
  "account.proUntil": "TsuMIND Pro tới ngày {date}",
  "account.proExpired": "TsuMIND Pro đã hết hạn ngày {date}",
  "account.devices": "Đang dùng trên {n} thiết bị trong 30 ngày qua",
  "account.err.signin_cancelled": "Đã huỷ đăng nhập.",
  "account.err.signin_denied": "TsuMIND không cho phép đăng nhập. Hãy thử lại.",
  "account.err.signin_network": "Không kết nối được tsumind.com. Ứng dụng vẫn chạy bình thường.",
  "account.err.signin_rejected": "Phản hồi đăng nhập không hợp lệ nên đã bị từ chối để bảo vệ bạn.",
  "account.err.signin_storage": "Không lưu được thông tin đăng nhập trên máy này.",
  "pro.title": "TsuMIND Pro",
  "pro.positioning": "Ứng dụng TsuMIND miễn phí; dự án gắn nhãn OPEN công khai mã nguồn trên GitHub. TsuMIND Pro không bắt buộc: bạn chọn Pro để ủng hộ tác giả duy trì và phát triển dự án, đổi lại tài khoản nhận thêm các quyền lợi dưới đây.",
  "pro.benefits": "Quyền lợi đang có: huy hiệu Pro cạnh tên tài khoản ở các ứng dụng và website TsuMIND. Mọi tính năng dọn dẹp, gỡ phần mềm, giao diện Sáng/Tối và dữ liệu trên máy vẫn miễn phí.",
  "pro.terms": "TsuMIND Pro {price} cho 1 năm, KHÔNG tự gia hạn. Gia hạn sớm được cộng thêm 1 năm vào thời hạn còn lại. Hết hạn mà chưa gia hạn, tài khoản trở về bản miễn phí: huy hiệu và giao diện Pro tắt; mọi tính năng và dữ liệu trên thiết bị vẫn giữ nguyên.",
  "pro.price": "490.000 ₫",
  "pro.buy": "Nâng cấp Pro",
  "pro.renew": "Gia hạn",
  "badge.pro": "Tài khoản Pro",
  "badge.donor": "Đã ủng hộ TsuMIND",
  "badge.donorText": "Ủng hộ",
  "renew.title": "Gia hạn TsuMIND Pro",
  "renew.body": "Gói TsuMIND Pro của bạn hết hạn sau {n} ngày (ngày {date}). Gia hạn để giữ huy hiệu và giao diện Pro. Nếu không gia hạn, tài khoản sẽ trở về bản miễn phí; mọi tính năng và dữ liệu trên thiết bị vẫn giữ nguyên.",
  "renew.primary": "Gia hạn",
  "renew.later": "Để sau",
  "expired.title": "TsuMIND Pro đã hết hạn",
  "expired.body": "Tài khoản đã trở về bản miễn phí: huy hiệu và giao diện Pro đã tắt. Mọi tính năng và dữ liệu trên thiết bị vẫn giữ nguyên.",
  "expired.primary": "Gia hạn",
  "expired.close": "Đóng",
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
  "export.hint": "Lưu thư mục sao lưu (.reg, kịch bản khôi phục, nhật ký giao dịch) và cài đặt hiển thị thành một tệp .tsubak. Không kèm thông tin đăng nhập.",
  "theme.group": "Giao diện",
  "theme.light": "Sáng",
  "theme.dark": "Tối",
  "theme.system": "Hệ thống",
  "locale.group": "Ngôn ngữ",
  "locale.system": "Theo hệ thống",
  "locale.vi": "Tiếng Việt",
  "locale.en": "English",
} as const;

export type TranslationKey = keyof typeof vi;

const en: Record<TranslationKey, string> = {
  "app.title": "TsuCwico",
  "app.subtitle": "Deep Windows debloater & software removal",

  "nav.software": "Software",
  "nav.tweaks": "Tweaks",
  "nav.activity": "Activity",
  "nav.about": "About",

  "scan.run": "Scan system",
  "scan.rerun": "Rescan",
  "scan.running": "Scanning…",
  "scan.quick": "Quick scan",
  "scan.full": "Full scan",
  "scan.deep": "Deep scan",
  "scan.deepHint":
    "Includes residue, system components and disk measurement. Noticeably slower.",
  "scan.empty": "Nothing scanned yet. Press “Scan system” to begin.",
  "scan.noResults": "No items match the current filters.",
  "scan.itemsFound": "items",
  "scan.reclaimable": "Reclaimable",
  "scan.lastScan": "Last scan",

  "filter.search": "Search by name, publisher, package id…",
  "filter.kindLabel": "Filter by kind",
  "filter.safetyLabel": "Filter by safety class",
  "filter.sortLabel": "Sort by",
  "filter.allKinds": "All kinds",
  "filter.allSafety": "All safety classes",
  "filter.sort": "Sort",
  "sort.name": "Name",
  "sort.size": "Size",
  "sort.safety": "Safety",
  "sort.publisher": "Publisher",
  "sort.kind": "Kind",
  "sort.installDate": "Installed",

  "safety.safe": "Safe",
  "safety.caution": "Caution",
  "safety.unknown": "Unknown",
  "safety.critical": "Critical",
  "safety.safe.short": "Removable with no effect on Windows",
  "safety.caution.short": "Removable, but costs a secondary feature",
  "safety.unknown.short": "Unclassified - check it yourself",
  "safety.critical.short": "Cannot be removed - Windows depends on it",

  "kind.registry_uninstall": "Program",
  "kind.appx_package": "UWP app",
  "kind.appx_provisioned": "Provisioned package",
  "kind.windows_service": "Service",
  "kind.scheduled_task": "Scheduled task",
  "kind.startup_entry": "Startup entry",
  "kind.windows_capability": "Windows capability",
  "kind.optional_feature": "Optional feature",
  "kind.leftover": "Leftover",

  "select.all": "Select all Safe items",
  "select.none": "Clear selection",
  "select.count": "selected",
  "select.blocked": "Critical items cannot be selected",

  "action.review": "Review plan",
  "action.preview": "Dry run (changes nothing)",
  "action.remove": "Remove",
  "action.cancel": "Cancel",
  "action.close": "Close",
  "action.back": "Back",
  "action.confirm": "I understand, continue",
  "action.details": "Details",
  "action.copy": "Copy",
  "action.openBackups": "Open backup folder",

  "plan.title": "Removal plan",
  "plan.steps": "steps",
  "plan.rejected": "Skipped for safety",
  "plan.deepClean": "Deep clean residue (folders + registry)",
  "plan.restorePoint": "Create a System Restore Point first",
  "plan.registryBackup": "Export .reg backups of the keys being touched",
  "plan.killProcesses": "Terminate the software's running processes",
  "plan.dryRun": "Dry run - nothing is changed",
  "plan.empty": "Nothing left to do after the safety checks.",
  "plan.confirmTitle": "Confirm an action that is not easily undone",
  "plan.confirmBody":
    "You are about to remove software from this machine. A System Restore Point and .reg backups are taken first, but make sure you genuinely do not need the items below.",

  "confirm.caution.title": "This item needs its own confirmation",
  "confirm.caution.body":
    "This item is classified Caution or Unknown. Removal will succeed, but you may lose a feature.",

  "run.title": "Running",
  "run.done": "Finished",
  "run.succeeded": "succeeded",
  "run.failed": "failed",
  "run.skipped": "skipped",
  "run.freed": "freed",
  "run.restorePointCreated": "Restore point created",
  "run.rebootRequired": "A restart is required to finish.",
  "run.transactionLog": "Transaction log",

  "tweaks.title": "System tweaks",
  "tweaks.subtitle":
    "Every change is individually selectable, and most of them can be undone.",
  "tweaks.recommended": "Select the recommended set",
  "tweaks.apply": "Apply selected",
  "tweaks.revert": "Revert selected",
  "tweaks.oneWay": "Cannot be undone",
  "tweaks.requiresRestart": "Needs a restart",

  "activity.title": "Activity log",
  "activity.empty": "Nothing has happened in this session yet.",

  "about.title": "About",
  "about.engine": "Engine",
  "about.safetyDb": "Safety database",
  "about.rules": "rules",
  "about.backupDir": "Backup folder",
  "about.os": "Operating system",
  "about.release": "Release",
  "about.arch": "Architecture",
  "about.website": "TsuCwico website",
  "about.madeBy": "Made by",
  "about.donate": "Support TsuMIND",
  "about.donateNote": "Voluntary, 100% goes to the developer, unlocks nothing.",
  "about.localData": "Your data stays on this PC",
  "about.localDataBody": "TsuCwico needs no account and sends none of your data to the internet or the cloud. Its only connection is the update check, which carries nothing about your PC or you. Only if you choose to sign in with TsuMIND (optional) does the app ask tsumind.com for your account's Pro status, with a random installation id - nothing about this PC.",
  "account.title": "TsuMIND account",
  "account.optional": "Not signed in. Optional: every TsuCwico feature works without signing in. Sign in to your TsuMIND account for your badge and Pro benefits.",
  "account.signIn": "Sign in in your browser",
  "account.why": "Why sign in?",
  "account.openPage": "Open account page",
  "account.delete": "Delete account",
  "account.deleteTitle": "Delete your TsuMIND account?",
  "account.deleteBody": "The account is shared by every TsuMIND product. The next step opens the security page on tsumind.com, where you confirm your identity and request the deletion. Nothing on this PC is touched.",
  "account.deleteConfirm": "Open the deletion page",
  "account.sessionExpired": "Your session expired - sign in again.",
  "account.state.restricted": "Account restricted",
  "account.state.suspended": "Account suspended",
  "account.state.locked": "Account locked",
  "account.state.pending_deletion": "Account pending deletion",
  "account.reason.account_restricted": "The email verification deadline has passed. Verify on the account page to lift the restriction.",
  "account.reason.account_suspended": "The account is suspended for a violation or unusual activity.",
  "account.reason.account_locked": "Too many failed sign-ins. The lock lifts after a while.",
  "account.reason.account_deactivated": "The account is deactivated.",
  "account.reason.account_pending_deletion": "You asked for this account to be deleted.",
  "account.reason.other": "See the account page for details.",
  "account.stateHint": "Everything that runs on this PC keeps working.",
  "account.appeal": "Appeal",
  "account.signingIn": "Waiting for the browser…",
  "account.signingInHint": "Finish signing in in the browser that just opened, then come back here.",
  "account.cancel": "Cancel",
  "account.signOut": "Sign out",
  "account.signedIn": "Signed in",
  "account.free": "Free version",
  "account.proUntil": "TsuMIND Pro until {date}",
  "account.proExpired": "TsuMIND Pro expired on {date}",
  "account.devices": "In use on {n} devices in the last 30 days",
  "account.err.signin_cancelled": "Sign-in cancelled.",
  "account.err.signin_denied": "TsuMIND did not allow the sign-in. Please try again.",
  "account.err.signin_network": "Could not reach tsumind.com. The app keeps working as usual.",
  "account.err.signin_rejected": "The sign-in reply was invalid and was refused to protect you.",
  "account.err.signin_storage": "Could not store the sign-in on this PC.",
  "pro.title": "TsuMIND Pro",
  "pro.positioning": "TsuMIND apps are free; projects labelled OPEN publish their source code on GitHub. TsuMIND Pro is optional: choose Pro to support the author in maintaining and developing the project, and your account gets the extra benefits below.",
  "pro.benefits": "Benefits available now: the Pro badge next to your account name in TsuMIND apps and websites. Every cleanup and uninstall feature, Light/Dark themes and the data on this PC stay free.",
  "pro.terms": "TsuMIND Pro {price} for 1 year, does NOT renew automatically. Renewing early adds 1 year to your remaining time. If it expires without renewal, your account returns to the free version: the Pro badge and Pro themes are turned off; all features and data on your devices stay intact.",
  "pro.price": "490,000 ₫",
  "pro.buy": "Upgrade to Pro",
  "pro.renew": "Renew",
  "badge.pro": "Pro account",
  "badge.donor": "Supported TsuMIND",
  "badge.donorText": "Supporter",
  "renew.title": "Renew TsuMIND Pro",
  "renew.body": "Your TsuMIND Pro expires in {n} days (on {date}). Renew to keep the Pro badge and Pro themes. If you don't renew, your account returns to the free version; all features and data on your devices stay intact.",
  "renew.primary": "Renew",
  "renew.later": "Later",
  "expired.title": "TsuMIND Pro has expired",
  "expired.body": "Your account is back on the free version: the Pro badge and Pro themes are off. All features and data on your devices stay intact.",
  "expired.primary": "Renew",
  "expired.close": "Close",
  "pager.label": "Rows per page",
  "pager.perPage": "/ page",
  "pager.items": "items",
  "pager.filteredFrom": "(filtered from {n})",
  "pager.selected": "{n} selected",
  "pager.announce": "Showing {from} to {to} of {total} items",
  "pager.nav": "Pagination",
  "pager.prev": "Previous page",
  "pager.next": "Next page",
  "pager.software": "Software list",
  "pager.tweaks": "Tweak catalogue",
  "pager.plan": "Items in the plan",

  "elevation.required": "Not running as Administrator",
  "elevation.body":
    "Scanning still works but the list will be incomplete, and nothing can be removed. Relaunch with administrative rights.",
  "elevation.relaunch": "Relaunch as Administrator",
  "elevation.ok": "Running as Administrator",

  "restore.unavailable": "System Protection is off",
  "restore.unavailableBody":
    "No restore point can be created. Turn on System Protection for the system drive in Settings › System › About › System protection before removing anything.",

  "detail.publisher": "Publisher",
  "detail.version": "Version",
  "detail.size": "Size",
  "detail.installed": "Installed",
  "detail.location": "Install location",
  "detail.registryKey": "Registry key",
  "detail.uninstallString": "Uninstall command",
  "detail.quietUninstall": "Silent uninstall command",
  "detail.package": "Package name",
  "detail.service": "Service name",
  "detail.processes": "Processes",
  "detail.running": "Running",
  "detail.why": "Why it is classified this way",

  "error.title": "Something went wrong",
  "update.downloading": "Downloading…",
  "update.installing": "Installing…",
  "update.restarting": "Restarting…",
  "update.failed": "The update did not complete",
  "update.cancel": "Cancel",
  "update.retry": "Try again",
  "update.manual": "Download manually",
  "update.checking": "Checking for updates…",
  "update.checkFailed": "Could not check for updates",
  "update.checkFailedBody":
    "The update server could not be reached, so the app started normally. It will check again next time.",
  "update.upToDate": "You are on the latest version",
  "gate.opened": "The download page is open in your browser. Reopen the app once the update is installed.",
  "gate.openFailed": "Could not open the download page",
  "gate.scoopCopied": "Update command copied. Paste it into PowerShell and press Enter:",
  "gate.scoopRun": "Run this command in PowerShell:",
  "gate.downloadOpened": "The official download page is open in your browser.",
  "export.done": "Data exported",
  "export.doneBody": "files",
  "export.failed": "Could not export data",
  "export.title": "Export data",
  "export.hint": "Saves the backup folder (.reg files, restore scripts, transaction logs) and display settings as one .tsubak file. No sign-in details are included.",
  "theme.group": "Theme",
  "theme.light": "Light",
  "theme.dark": "Dark",
  "theme.system": "System",
  "locale.group": "Language",
  "locale.system": "Match system",
  "locale.vi": "Tiếng Việt",
  "locale.en": "English",
};

const TABLES: Record<Locale, Record<TranslationKey, string>> = { vi, en };

export function translator(locale: Locale) {
  const table = TABLES[locale];
  return (key: TranslationKey): string => table[key];
}

export function safetyLabel(locale: Locale, safety: SafetyClass): string {
  return translator(locale)(`safety.${safety}` as TranslationKey);
}

export function safetyBlurb(locale: Locale, safety: SafetyClass): string {
  return translator(locale)(`safety.${safety}.short` as TranslationKey);
}

export function kindLabel(locale: Locale, kind: SourceKind): string {
  return translator(locale)(`kind.${kind}` as TranslationKey);
}

/** Byte counts, in the reader's locale conventions. */
export function formatBytes(locale: Locale, bytes: number | undefined): string {
  if (bytes === undefined || bytes === 0) return "-";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit + 1 < units.length) {
    value /= 1024;
    unit += 1;
  }
  const formatted = new Intl.NumberFormat(locale === "vi" ? "vi-VN" : "en-US", {
    maximumFractionDigits: unit === 0 ? 0 : 1,
  }).format(value);
  return `${formatted} ${units[unit]}`;
}

const pad2 = (n: number) => String(n).padStart(2, "0");

/**
 * `HH:mm DD/MM/YYYY` in local time, in both languages - the date format is
 * mandatory across the tsumind ecosystem (DESIGN_SYSTEM.md section 4), so it
 * does not follow the locale the way `Intl` would ("9 thg 11, 2026").
 */
export function formatDateTime(_locale: Locale, iso: string | undefined): string {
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
