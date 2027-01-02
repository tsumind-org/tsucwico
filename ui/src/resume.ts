// "Mở lại đúng màn hình" after a one-click update (APP_INTEGRITY 2.7 bước 4).
//
// The tab is written just before "Cập nhật ngay" hands over to the elevated
// instance; the copy the installer restarts reads it once and forgets it.
// Pure, so `npm test` pins the rules without a browser.

export const TABS = ["overview", "software", "tweaks", "activity", "settings", "about"] as const;
export type Tab = (typeof TABS)[number];

export const RESUME_KEY = "cwico.resume";

/** An update that has not come back within this long is not resumed. */
export const RESUME_TTL_MS = 30 * 60 * 1000;

export function encodeResume(tab: Tab, nowMs: number): string {
  return JSON.stringify({ v: 1, tab, at: nowMs });
}

/** The tab to reopen, or `null` for anything stale, foreign or malformed. */
export function decodeResume(raw: string | null, nowMs: number): Tab | null {
  if (!raw) return null;
  let value: unknown;
  try {
    value = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!value || typeof value !== "object") return null;
  const { v, tab, at } = value as { v?: unknown; tab?: unknown; at?: unknown };
  if (v !== 1 || typeof at !== "number" || typeof tab !== "string") return null;
  if (!(TABS as readonly string[]).includes(tab)) return null;
  const age = nowMs - at;
  if (age < 0 || age > RESUME_TTL_MS) return null;
  return tab as Tab;
}
