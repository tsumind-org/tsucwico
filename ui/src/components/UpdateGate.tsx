/**
 * The blocking update screen (APP_INTEGRITY 2.2, ADR-0003 mục 9).
 *
 * When a newer release is confirmed - by `latest.json`, by the signed version
 * manifest or by a server `426` - this replaces the entire application. The
 * wording is the standard's, verbatim, and there are exactly two buttons:
 * "Cập nhật ngay" and "Xuất dữ liệu". No dismiss, no "later", no language
 * switch (the language follows Settings / Windows).
 *
 * ## Why blocking, for a tool that usually should not
 *
 * The safety database decides what this tool will and will not remove. A
 * correction to it ships as a new version; a user on last month's build is
 * running last month's idea of what is safe to delete, with Administrator
 * rights. The gate is only reached when a newer version is *confirmed*; a
 * failed check leaves the app running normally (`update.rs`, `integrity.rs`).
 *
 * ## "Cập nhật ngay"
 *
 * With a signed package from GitHub (`lockSource: "github"`) it is the
 * one-click update of APP_INTEGRITY 2.7: one UAC prompt (the app installs per
 * machine, ADR-0004), then progress with "Huỷ" in this same screen, then the
 * app restarts on the tab it was on. A failure is one sentence plus "Thử lại"
 * and "Tải thủ công"; the running build is untouched. Otherwise - the manifest or a `426` got there before
 * `latest.json`, or Scoop manages the install - it asks Rust for the action:
 * open the download page Rust verified, or show (and copy) the Scoop command.
 * The web view never hands Rust a URL.
 */

import { useEffect, useRef, useState } from "react";
import type { ExportSettings, Locale, UpdateAction, UpdateProgress, UpdateStatus } from "../types";
import { formatBytes, translator } from "../i18n";
import * as api from "../api";
import { lockText, newerVersion, updateFailureText } from "../gate";
import { GateScreen } from "./GateScreen";
import { Button, Notice, ProgressBar } from "./primitives";

type Phase =
  | "idle"
  | "downloading"
  | "cancelling"
  | "installing"
  | "failed"
  | "opening"
  | "opened";

/** `code` of a failed command (`CwicoError`, or the browser preview's). */
const codeOf = (cause: unknown): string =>
  cause && typeof cause === "object" && "code" in cause ? String(cause.code) : "update_failed";

export function UpdateGate({
  status,
  locale,
  exportSettings,
  autoStart = false,
  onBeforeInstall,
}: {
  status: UpdateStatus;
  locale: Locale;
  exportSettings: () => ExportSettings;
  /** The elevated copy "Cập nhật ngay" started: begin without a second click. */
  autoStart?: boolean;
  /** Save what to reopen after the restart (APP_INTEGRITY 2.7 bước 4). */
  onBeforeInstall?: () => void;
}) {
  const t = translator(locale);
  const [phase, setPhase] = useState<Phase>("idle");
  const [progress, setProgress] = useState<UpdateProgress | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [errorCode, setErrorCode] = useState<string>("update_failed");
  const [action, setAction] = useState<UpdateAction | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void api
      .onUpdateProgress((p) => {
        setProgress(p);
        setPhase(p.installing ? "installing" : "downloading");
      })
      .then((fn) => {
        unlisten = fn;
      });
    return () => unlisten?.();
  }, []);

  const install = async () => {
    setError(null);
    setProgress(null);
    setPhase("downloading");
    onBeforeInstall?.();
    try {
      await api.installUpdate();
      // Reached when this window hands over (UAC accepted) or the installer
      // has started; the process is about to exit either way.
      setPhase("installing");
    } catch (cause) {
      const code = codeOf(cause);
      if (code === "update_cancelled") {
        // "Huỷ": back to the modal, still locked, nothing left on disk.
        setPhase("idle");
        return;
      }
      setErrorCode(code);
      setError(cause instanceof Error ? cause.message : String(cause));
      setPhase("failed");
    }
  };

  const cancel = () => {
    setPhase("cancelling");
    void api.cancelUpdate();
  };

  // The elevated copy starts the update itself (one click, one UAC prompt).
  const started = useRef(false);
  useEffect(() => {
    if (autoStart && status.lockSource === "github" && !started.current) {
      started.current = true;
      void install();
    }
  }, [autoStart, status.lockSource]);

  const openUpdate = async () => {
    setError(null);
    setPhase("opening");
    try {
      const next = await api.openUpdate();
      if (!next) {
        setPhase("idle");
        return;
      }
      setAction(next);
      if (next.kind === "scoop") {
        const ok = await navigator.clipboard
          ?.writeText(next.command)
          .then(() => true)
          .catch(() => false);
        setCopied(ok ?? false);
      }
      setPhase("opened");
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
      setPhase("failed");
    }
  };

  const onPrimary = () => {
    if (status.lockSource === "github") void install();
    else void openUpdate();
  };

  const busy =
    phase === "downloading" ||
    phase === "cancelling" ||
    phase === "installing" ||
    phase === "opening";
  const fraction =
    progress?.total && progress.total > 0 ? progress.downloaded / progress.total : undefined;
  const text = lockText(locale, newerVersion(status), status.currentRelease);

  return (
    <GateScreen
      text={text}
      locale={locale}
      onPrimary={onPrimary}
      primaryBusy={busy}
      exportSettings={exportSettings}
    >
      {(phase === "downloading" || phase === "cancelling" || phase === "installing") && (
        <div className="mt-5">
          <div className="mb-1.5 flex items-baseline justify-between text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>
              {phase === "installing" ? t("update.installing") : t("update.downloading")}
            </span>
            {phase === "downloading" && progress && (
              <span className="tabular-nums" style={{ color: "var(--text-muted)" }}>
                {formatBytes(locale, progress.downloaded)}
                {progress.total ? ` / ${formatBytes(locale, progress.total)}` : ""}
              </span>
            )}
          </div>
          <ProgressBar
            value={phase === "installing" ? undefined : fraction}
            label={phase === "installing" ? t("update.installing") : t("update.downloading")}
          />
          {phase === "installing" && (
            <p className="mt-2 text-[12px]" style={{ color: "var(--text-muted)" }}>
              {t("update.restarting")}
            </p>
          )}
          {(phase === "downloading" || phase === "cancelling") && (
            <div className="mt-3 flex justify-end">
              <Button onClick={cancel} disabled={phase === "cancelling"}>
                {t("update.cancel")}
              </Button>
            </div>
          )}
        </div>
      )}

      {phase === "opened" && action?.kind === "open" && (
        <div className="mt-5">
          <Notice tone="info" title={t("gate.opened")} />
        </div>
      )}

      {phase === "opened" && action?.kind === "scoop" && (
        <div className="mt-5">
          <Notice tone="info" title={copied ? t("gate.scoopCopied") : t("gate.scoopRun")}>
            <code
              className="selectable mt-1 block rounded px-2.5 py-2 font-mono text-[13px]"
              style={{ background: "var(--surface-sunken)", color: "var(--text-primary)" }}
            >
              {action.command}
            </code>
          </Notice>
        </div>
      )}

      {phase === "failed" && error && status.lockSource === "github" && (
        <div className="mt-5">
          <Notice tone="danger" title={updateFailureText(locale, errorCode)}>
            <span className="selectable break-all font-mono text-[12px]">{error}</span>
          </Notice>
          <div className="mt-3 flex justify-end gap-2">
            <Button onClick={() => void api.openDownloadPage()}>{t("update.manual")}</Button>
            <Button onClick={() => void install()}>{t("update.retry")}</Button>
          </div>
        </div>
      )}

      {phase === "failed" && error && status.lockSource !== "github" && (
        <div className="mt-5">
          <Notice tone="danger" title={t("gate.openFailed")}>
            <span className="selectable break-all font-mono text-[12px]">{error}</span>
          </Notice>
        </div>
      )}
    </GateScreen>
  );
}
