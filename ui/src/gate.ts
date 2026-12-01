/**
 * The version gate's pure rules (APP_INTEGRITY 2.2/2.3, ADR-0003 mục 8-9).
 *
 * Kept free of React and of the IPC layer so `npm test` can pin the exact
 * wording and the timing rules without a browser.
 */

import type { Locale, UpdateStatus } from "./types";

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

/** `true` when returning to the window should trigger a check. */
export function dueOnResume(hiddenAtMs: number | null, nowMs: number): boolean {
  return hiddenAtMs !== null && nowMs - hiddenAtMs >= RESUME_AFTER_MS;
}

/** Error codes from account calls that mean "check the gate again now". */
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

const LOCK: Record<Locale, { title: string; body: (next: string, current: string) => string; primary: string }> = {
  vi: {
    title: "Cần cập nhật ứng dụng",
    body: (next, current) =>
      `Đã có phiên bản ${next}. Để bảo vệ an toàn cho bạn và hệ thống, phiên bản ${current} không còn được sử dụng. Vui lòng cập nhật lên phiên bản mới nhất.`,
    primary: "Cập nhật ngay",
  },
  en: {
    title: "Update required",
    body: (next, current) =>
      `Version ${next} is available. To keep you and the system safe, version ${current} can no longer be used. Please update to the latest version.`,
    primary: "Update now",
  },
};

const UNOFFICIAL: Record<Locale, { title: string; body: string; primary: string }> = {
  vi: {
    title: "Phiên bản không chính thức",
    body: "Ứng dụng này đã bị sửa đổi hoặc không được tải từ nguồn chính thức nên không thể kết nối với hệ thống TsuDEV. Hãy tải bản chính thức tại tsudev.com.",
    primary: "Tải bản chính thức",
  },
  en: {
    title: "Unofficial version",
    body: "This app has been modified or was not downloaded from an official source, so it cannot connect to TsuDEV. Please download the official version from tsudev.com.",
    primary: "Download official version",
  },
};

const EXPORT: Record<Locale, string> = { vi: "Xuất dữ liệu", en: "Export data" };

export function lockText(locale: Locale, next: string, current: string): GateText {
  const l = LOCK[locale];
  return { title: l.title, body: l.body(next, current), primary: l.primary, secondary: EXPORT[locale] };
}

export function unofficialText(locale: Locale): GateText {
  const u = UNOFFICIAL[locale];
  return { title: u.title, body: u.body, primary: u.primary, secondary: EXPORT[locale] };
}

/** The `{mới}` of the lock text, whichever source reported it. */
export function newerVersion(status: UpdateStatus): string {
  return status.latest ?? status.newRelease ?? status.newVersion ?? "";
}

/** Rows-per-page choices kept by `pagination.ts`, for "Xuất dữ liệu". */
export const PAGE_SIZE_PREFIX = "tsudev.pagesize.";
