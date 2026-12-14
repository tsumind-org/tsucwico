/**
 * The IPC boundary.
 *
 * Every call the front end makes to the engine goes through this module, and
 * nothing else imports `@tauri-apps/api` directly. That gives one place to
 * translate errors, and one place to fall back to fixtures when the UI runs
 * in a plain browser - which is how the interface gets developed and reviewed
 * without a Windows machine in the loop.
 */

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AboutInfo,
  AccountPage,
  AccountView,
  RenewalNotice,
  ApiError,
  PlanOptions,
  ProgressEvent,
  RemovalPlan,
  RunReport,
  ScanOptions,
  ScanReport,
  Selection,
  TweakCatalog,
  TweakOutcome,
  ExportSettings,
  ExportSummary,
  UpdateAction,
  UpdateProgress,
  UpdateStatus,
} from "./types";
import * as fixtures from "./fixtures";
import { GATE_ERROR_CODES } from "./gate";

const PROGRESS_EVENT = "cwico://progress";
const UPDATE_PROGRESS_EVENT = "cwico://update-progress";

/** `true` when running inside the Tauri window rather than a plain browser. */
export const isDesktop = (): boolean =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export class CwicoError extends Error {
  constructor(
    readonly code: string,
    message: string,
  ) {
    super(message);
    this.name = "CwicoError";
  }
}

function toCwicoError(error: unknown): CwicoError {
  if (error && typeof error === "object" && "code" in error && "message" in error) {
    const api = error as ApiError;
    return new CwicoError(api.code, api.message);
  }
  return new CwicoError("other", String(error));
}

/**
 * Fired when a call came back `update_required` (server `426`) or
 * `untrusted_client` (`403`): the app re-runs the version gate at once
 * instead of waiting for the next 6-hour check (ADR-0003 mục 7).
 */
export const GATE_SIGNAL_EVENT = "cwico:gate-signal";

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    const failure = toCwicoError(error);
    if (GATE_ERROR_CODES.includes(failure.code)) {
      window.dispatchEvent(new Event(GATE_SIGNAL_EVENT));
    }
    throw failure;
  }
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

export async function about(): Promise<AboutInfo> {
  if (!isDesktop()) return fixtures.about();
  return call<AboutInfo>("about");
}

export async function scan(options?: ScanOptions): Promise<ScanReport> {
  if (!isDesktop()) return fixtures.scan(options);
  return call<ScanReport>("scan", { options: options ?? null });
}

export async function buildPlan(
  selections: Selection[],
  options?: PlanOptions,
): Promise<RemovalPlan> {
  if (!isDesktop()) return fixtures.buildPlan(selections, options);
  return call<RemovalPlan>("build_plan", {
    selections,
    options: options ?? null,
  });
}

export async function executePlan(plan: RemovalPlan): Promise<RunReport> {
  if (!isDesktop()) return fixtures.executePlan(plan);
  return call<RunReport>("execute_plan", { plan });
}

export async function tweakCatalog(): Promise<TweakCatalog> {
  if (!isDesktop()) return fixtures.tweakCatalog();
  return call<TweakCatalog>("tweak_catalog");
}

export async function applyTweaks(
  ids: string[],
  enable: boolean,
  dryRun: boolean,
): Promise<TweakOutcome[]> {
  if (!isDesktop()) return fixtures.applyTweaks(ids, enable);
  return call<TweakOutcome[]>("apply_tweaks", { ids, enable, dryRun });
}

/**
 * Open https://tsumind.com.
 *
 * The Rust command takes no URL: it always opens the product site. A command
 * that accepted an arbitrary URL would be a phishing primitive if the web
 * view were ever compromised.
 */
export async function openProductSite(): Promise<void> {
  if (!isDesktop()) {
    window.open("https://cwico.tsumind.com", "_blank", "noopener,noreferrer");
    return;
  }
  return call<void>("open_product_site");
}

export const DOWNLOAD_URL = "https://cwico.tsumind.com/tai-ve/";

/** "Tải bản chính thức" (APP_INTEGRITY 2.3). Fixed URL, held by Rust. */
export async function openDownloadPage(): Promise<void> {
  if (!isDesktop()) {
    window.open(DOWNLOAD_URL, "_blank", "noopener,noreferrer");
    return;
  }
  return call<void>("open_download_page");
}

export async function openMakerSite(): Promise<void> {
  if (!isDesktop()) {
    window.open("https://tsumind.com", "_blank", "noopener,noreferrer");
    return;
  }
  return call<void>("open_maker_site");
}

/** The ecosystem donation page; the app never embeds account details (PRODUCT_POLICY 7.4). */
export const DONATE_URL = "https://tsumind.com/ung-ho?app=tsucwico";
export const PRO_URL = "https://tsumind.com/pro?app=tsucwico"; // chỉ dùng khi xem trước trên trình duyệt; bản Windows lấy URL từ Rust (đổi host OIDC ở TM5);

/**
 * Local keys of notices that no longer exist - the "several devices, no Pro"
 * notice (PRODUCT_POLICY 7.3, removed) and the LG3 sign-in reminder
 * (AUTH_AND_ACCOUNT 14.4). Deleted at start-up; mirrors
 * `cwico_core::pro::LEGACY_LOCAL_KEYS`.
 */
export const LEGACY_LOCAL_KEYS = [
  "tsu.pro_notice.last_shown",
  "tsu.signin_reminder.next_at",
  "tsu.signin_reminder.dismiss_count",
] as const;

/**
 * Renewal reminder or expiry notice due now (PRODUCT_POLICY 7.6), decided in
 * `cwico_core::pro::renewal`. `lastActiveMs` = when the window last went to
 * the background, null on a cold start.
 */
export async function proRenewalNotice(lastActiveMs: number | null): Promise<RenewalNotice | null> {
  if (!isDesktop()) return fixtures.proRenewalNotice();
  return call<RenewalNotice | null>("pro_renewal_notice", { lastActiveMs });
}

/** The account as cached: offline, instant. */
export async function accountStatus(): Promise<AccountView> {
  if (!isDesktop()) return fixtures.account();
  return call<AccountView>("account_status");
}

/** Re-reads the entitlement when signed in; signed out = no network at all. */
export async function accountRefresh(force = false): Promise<AccountView> {
  if (!isDesktop()) return fixtures.account();
  return call<AccountView>("account_refresh", { force });
}

/** Opens the system browser on tsumind.com; resolves once the user is back. */
export async function accountSignIn(): Promise<AccountView> {
  if (!isDesktop()) return fixtures.account();
  return call<AccountView>("account_sign_in");
}

export async function accountSignInCancel(): Promise<void> {
  if (!isDesktop()) return;
  return call<void>("account_sign_in_cancel");
}

export async function accountSignOut(): Promise<AccountView> {
  if (!isDesktop()) return fixtures.signedOut();
  return call<AccountView>("account_sign_out");
}

const ACCOUNT_PAGES: Record<AccountPage, string> = {
  profile: "https://tsudev.com/settings/profile", // TMNC-EXCEPTION: chờ TM5
  deletion: "https://tsudev.com/settings/security", // TMNC-EXCEPTION: chờ TM5
  "why-sign-in": "https://tsumind.com/privacy#dang-nhap", // TMNC-EXCEPTION: chờ TM5
  appeal: "https://tsumind.com/rules#bao-cao", // TMNC-EXCEPTION: chờ TM5
};

/** A fixed page of the sign-in gateway; on the desktop Rust holds the URL. */
export async function openAccountPage(page: AccountPage): Promise<void> {
  if (!isDesktop()) {
    window.open(ACCOUNT_PAGES[page], "_blank", "noopener,noreferrer");
    return;
  }
  return call<void>("open_account_page", { page });
}

export async function openProPage(): Promise<void> {
  if (!isDesktop()) {
    window.open(PRO_URL, "_blank", "noopener,noreferrer");
    return;
  }
  return call<void>("open_pro_page");
}

export async function openDonatePage(): Promise<void> {
  if (!isDesktop()) {
    window.open(DONATE_URL, "_blank", "noopener,noreferrer");
    return;
  }
  return call<void>("open_donate_page");
}

export async function openBackupDir(): Promise<void> {
  if (!isDesktop()) return;
  return call<void>("open_backup_dir");
}

export async function relaunchAsAdmin(): Promise<void> {
  if (!isDesktop()) return;
  return call<void>("relaunch_as_admin");
}

// ---------------------------------------------------------------------------
// Updates
// ---------------------------------------------------------------------------

/**
 * Ask whether a newer release exists.
 *
 * Never throws: a check that could not run comes back with `checked: false`
 * and the app carries on. Failing open is deliberate - a server outage must
 * not lock every user out of the tool at once.
 */
export async function checkForUpdate(): Promise<UpdateStatus> {
  if (!isDesktop()) return fixtures.checkForUpdate();
  try {
    return await invoke<UpdateStatus>("check_for_update");
  } catch (error) {
    return {
      available: false,
      checked: false,
      checkError: String(error),
      currentRelease: "",
      currentVersion: "",
      channel: "github",
      unofficial: false,
    };
  }
}

/**
 * "Cập nhật ngay" with a signed package (APP_INTEGRITY 2.7). Not elevated:
 * one UAC prompt, then this window closes and the elevated copy carries on.
 * Elevated: download, check, install, restart. Only returns on failure,
 * with a `CwicoError` whose code picks the sentence (`updateFailureText`).
 */
export async function installUpdate(): Promise<void> {
  if (!isDesktop()) return fixtures.installUpdate();
  return call<void>("install_update");
}

/** "Huỷ" while downloading: `installUpdate` then fails with `update_cancelled`. */
export async function cancelUpdate(): Promise<void> {
  if (!isDesktop()) return fixtures.cancelUpdate();
  return call<void>("cancel_update");
}

/** `true` in the elevated copy "Cập nhật ngay" started: begin at once. */
export async function updateLaunch(): Promise<boolean> {
  if (!isDesktop()) return false;
  try {
    return await invoke<boolean>("update_launch");
  } catch {
    return false;
  }
}

/**
 * "Update now" when there is no package to install: opens the download page
 * the Rust side verified, or returns the Scoop command to show. Takes no URL
 * on purpose (ADR-0003 mục 9).
 */
export async function openUpdate(): Promise<UpdateAction> {
  if (!isDesktop()) return fixtures.openUpdate();
  return call<UpdateAction>("open_update");
}

/**
 * "Xuất dữ liệu": the save dialog is opened by the Rust side; resolves to
 * `null` when the user cancels it.
 */
export async function exportData(settings: ExportSettings): Promise<ExportSummary | null> {
  if (!isDesktop()) return fixtures.exportData(settings);
  return call<ExportSummary | null>("export_data", { settings });
}

export async function onUpdateProgress(
  handler: (progress: UpdateProgress) => void,
): Promise<UnlistenFn> {
  if (!isDesktop()) return fixtures.onUpdateProgress(handler);
  return listen<UpdateProgress>(UPDATE_PROGRESS_EVENT, (event) =>
    handler(event.payload),
  );
}

// ---------------------------------------------------------------------------
// Progress
// ---------------------------------------------------------------------------

/** Subscribe to engine progress. Returns an unsubscribe function. */
export async function onProgress(
  handler: (event: ProgressEvent) => void,
): Promise<UnlistenFn> {
  if (!isDesktop()) return fixtures.onProgress(handler);
  return listen<ProgressEvent>(PROGRESS_EVENT, (event) => handler(event.payload));
}
