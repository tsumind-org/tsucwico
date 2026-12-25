/**
 * The version gate's pure rules (APP_INTEGRITY 2.2/2.3, ADR-0003 mục 8-9).
 *
 * Kept free of React and of the IPC layer so `npm test` can pin the exact
 * wording and the timing rules without a browser.
 */

import type { UpdateStatus } from "./types";

/** Re-check while the app is open (APP_INTEGRITY 2.2). */
export const RECHECK_INTERVAL_MS = 6 * 60 * 60 * 1000;
/** Coming back after this long in the background counts as a new open. */
export const RESUME_AFTER_MS = 30 * 60 * 1000;

export type GateKind = "lock" | "unofficial";

/**
 * Which blocking screen a status calls for. A newer version wins over
 * "unofficial": updating to the official release fixes both.
 */
export function gateKind(status: UpdateStatus | null): GateKind | null {
  if (!status) return null;
  if (status.available) return "lock";
  if (status.unofficial) return "unofficial";
  return null;
}

/**
 * Whether a check that finished while the app was running may replace the
 * current status. Only a result that closes a gate does: a failed or "up to
 * date" re-check must not flash the "could not check" banner mid-session.
 */
export function shouldApplyRecheck(next: UpdateStatus): boolean {
  return gateKind(next) !== null;
}

/**
 * A gate found while a removal plan is running waits until it finishes - the
 * gate never cuts into a write (ADR-0003 mục 8).
 */
export function gateToShow(
  status: UpdateStatus | null,
  pending: UpdateStatus | null,
  running: boolean,
): UpdateStatus | null {
  if (gateKind(status)) return status;
  if (pending && !running) return pending;
  return null;
}

/** The "out of date" badge (APP_INTEGRITY 2.6): one version behind, or more. */
export type BadgeLevel = "warning" | "critical";

export function badgeLevel(status: UpdateStatus | null): BadgeLevel | null {
  if (!status?.available) return null;
  return status.behind >= 2 ? "critical" : "warning";
}

/** Accessible labels, verbatim from APP_INTEGRITY 2.6. */
export const BADGE_LABEL: Record<BadgeLevel, string> = {
  warning: "Có phiên bản mới - cần cập nhật",
  critical: "Đã cũ nhiều phiên bản - cần cập nhật ngay",
};

/** `true` when returning to the window should trigger a check. */
export function dueOnResume(hiddenAtMs: number | null, nowMs: number): boolean {
  return hiddenAtMs !== null && nowMs - hiddenAtMs >= RESUME_AFTER_MS;
}

/** Command error codes that mean "check the gate again now". */
export const GATE_ERROR_CODES: readonly string[] = ["update_required", "untrusted_client"];

// ---------------------------------------------------------------------------
// Verbatim text - APP_INTEGRITY 2.2 and 2.3. Do not paraphrase.
// ---------------------------------------------------------------------------

export interface GateText {
  title: string;
  body: string;
  primary: string;
  secondary: string;
}

const LOCK = {
  title: "Cần cập nhật ứng dụng",
  body: (next: string, current: string) =>
    `Đã có phiên bản ${next}. Để bảo vệ an toàn cho bạn và hệ thống, phiên bản ${current} không còn được sử dụng. Vui lòng cập nhật lên phiên bản mới nhất.`,
  primary: "Cập nhật ngay",
};

const UNOFFICIAL = {
  title: "Phiên bản không chính thức",
  body: "Ứng dụng này đã bị sửa đổi hoặc không được tải từ nguồn chính thức nên không thể kết nối với hệ thống TsuMIND. Hãy tải bản chính thức tại tsumind.com.",
  primary: "Tải bản chính thức",
};

const EXPORT = "Xuất dữ liệu";

export function lockText(next: string, current: string): GateText {
  return { title: LOCK.title, body: LOCK.body(next, current), primary: LOCK.primary, secondary: EXPORT };
}

export function unofficialText(): GateText {
  return { ...UNOFFICIAL, secondary: EXPORT };
}

/** The `{mới}` of the lock text, whichever source reported it. */
export function newerVersion(status: UpdateStatus): string {
  return status.latest ?? status.newRelease ?? status.newVersion ?? "";
}

/** Rows-per-page choices kept by `pagination.ts`, for "Xuất dữ liệu". */
export const PAGE_SIZE_PREFIX = "tsumind.pagesize.";
/** Khoá trước đợt đổi tên (TM7): chỉ đọc khi khoá mới trống. */
export const LEGACY_PAGE_SIZE_PREFIX = "tsudev.pagesize."; // TMNC-EXCEPTION: đọc cài đặt cũ, không ghi

/** The storage calls `storedPageSizes` needs (window.localStorage fits). */
export interface PageSizeStore {
  readonly length: number;
  key(index: number): string | null;
  getItem(key: string): string | null;
}

/**
 * Every remembered page size, by table. A value under the new key wins; an old
 * `tsudev.pagesize.*` value still counts when the new one is missing, so an TMNC-EXCEPTION: nói về khoá cũ
 * export right after the rename does not drop the user's choices.
 */
export function storedPageSizes(store: PageSizeStore): Record<string, number> {
  const current: Record<string, number> = {};
  const legacy: Record<string, number> = {};
  for (let i = 0; i < store.length; i += 1) {
    const key = store.key(i);
    if (!key) continue;
    let into: Record<string, number>;
    let table: string;
    if (key.startsWith(PAGE_SIZE_PREFIX)) {
      into = current;
      table = key.slice(PAGE_SIZE_PREFIX.length);
    } else if (key.startsWith(LEGACY_PAGE_SIZE_PREFIX)) {
      into = legacy;
      table = key.slice(LEGACY_PAGE_SIZE_PREFIX.length);
    } else {
      continue;
    }
    const size = Number(store.getItem(key));
    if (Number.isInteger(size) && size > 0) into[table] = size;
  }
  return { ...legacy, ...current };
}

// ---------------------------------------------------------------------------
// One-click update failures - APP_INTEGRITY 2.7 bước 5: one sentence, then
// "Thử lại" and "Tải thủ công". The running build is untouched in every case.
// ---------------------------------------------------------------------------

const UPDATE_FAILURE: Record<string, string> = {
    update_network: "Không tải được bản cập nhật, hãy kiểm tra kết nối mạng rồi thử lại.",
    update_signature: "Bản cập nhật tải về không qua được bước kiểm tra chữ ký nên đã bị huỷ.",
    update_not_newer: "Bản tải về không mới hơn bản đang dùng nên đã dừng cập nhật.",
    update_disk: "Không ghi được bản cập nhật vào máy do hết chỗ trống hoặc tệp đang bị khoá.",
    update_location:
      "Ứng dụng không nằm trong Program Files nên không tự cập nhật được, hãy tải bản cài đặt thủ công.",
    update_uac_declined: "Cập nhật cần quyền quản trị và hộp thoại xác nhận đã bị từ chối.",
    update_elevation: "Không nhận được quyền quản trị để cập nhật, hãy tải bản cài đặt thủ công.",
    update_busy: "Một lượt cập nhật khác đang chạy.",
    update_failed: "Cập nhật không thành công, bản đang dùng vẫn giữ nguyên.",
};

/** The one sentence shown when "Cập nhật ngay" stops, by error code. */
export function updateFailureText(code: string): string {
  return UPDATE_FAILURE[code] ?? UPDATE_FAILURE.update_failed ?? "";
}
