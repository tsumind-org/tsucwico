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
import { createExternalGate } from "./external";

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

// Every way out of the app. None of these opens anything by itself: they ask
// `externalGate`, and `ExternalDialog` calls `confirm()`. Rust checks the URL
// again against its pinned allowlist (`mo_ngoai`).
export const externalGate = createExternalGate(async (url) => {
  if (!isDesktop()) {
    window.open(url, "_blank", "noopener,noreferrer");
    return;
  }
  return call<void>("mo_ngoai", { url });
});

export const PRODUCT_URL = "https://cwico.tsumind.com/";
export const DOWNLOAD_URL = "https://cwico.tsumind.com/download/";
export const MAKER_URL = "https://tsumind.com/";

export function openProductSite(): Promise<boolean> {
  return externalGate.request({ url: PRODUCT_URL, destination: "product" });
}

export function openDownloadPage(): Promise<boolean> {
  return externalGate.request({ url: DOWNLOAD_URL, destination: "download" });
}

export function openMakerSite(): Promise<boolean> {
  return externalGate.request({ url: MAKER_URL, destination: "home" });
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
      behind: 0,
      channel: "github",
      unofficial: false,
    };
  }
}

/** Taskbar badge and window title; the preview in a browser has neither. */
export function showUpdateBadge(behind: number): void {
  if (!isDesktop()) return;
  const highContrast = window.matchMedia("(forced-colors: active)").matches;
  void invoke("update_badge", { behind, highContrast }).catch(() => undefined);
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
// `null`: the user cancelled at the confirmation.
export async function openUpdate(): Promise<UpdateAction | null> {
  const action = !isDesktop() ? await fixtures.openUpdate() : await call<UpdateAction>("open_update");
  if (action.kind === "open") {
    const opened = await externalGate.request({ url: action.url, destination: "download" });
    if (!opened) return null;
  }
  return action;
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

// `true` for a localStorage key left by builds that had Pro or the optional
// login (ADR-0030). Such keys are deleted at start-up.
export function isLegacyLocalKey(key: string): boolean {
  return key.startsWith("tsu.pro_") || key.startsWith("tsu.sign");
}
