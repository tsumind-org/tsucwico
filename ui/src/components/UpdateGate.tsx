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
 * With a signed package from GitHub (`lockSource: "github"`) it installs it,
 * as before. Otherwise - the manifest or a `426` got there before
 * `latest.json`, or Scoop manages the install - it asks Rust for the action:
 * open the download page Rust verified, or show (and copy) the Scoop command.
 * The web view never hands Rust a URL.
 */

import { useEffect, useState } from "react";
import type { ExportSettings, Locale, UpdateAction, UpdateProgress, UpdateStatus } from "../types";
import { formatBytes, translator } from "../i18n";
import * as api from "../api";
import { lockText, newerVersion } from "../gate";
import { GateScreen } from "./GateScreen";
import { Notice, ProgressBar } from "./primitives";

type Phase = "idle" | "downloading" | "installing" | "failed" | "opening" | "opened";

export function UpdateGate({
  status,
  locale,
  exportSettings,
}: {
  status: UpdateStatus;
  locale: Locale;
  exportSettings: () => ExportSettings;
}) {
  const t = translator(locale);
  const [phase, setPhase] = useState<Phase>("idle");
  const [progress, setProgress] = useState<UpdateProgress | null>(null);
  const [error, setError] = useState<string | null>(null);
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
    setPhase("downloading");
    try {
      await api.installUpdate();
      // Only reached if the installer returned without replacing the process.
      setPhase("installing");
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
      setPhase("failed");
    }
  };

  const openUpdate = async () => {
    setError(null);
    setPhase("opening");
    try {
      const next = await api.openUpdate();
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

  const busy = phase === "downloading" || phase === "installing" || phase === "opening";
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
      {(phase === "downloading" || phase === "installing") && (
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
          <ProgressBar value={phase === "installing" ? undefined : fraction} />
          {phase === "installing" && (
            <p className="mt-2 text-[12px]" style={{ color: "var(--text-muted)" }}>
              {t("update.restarting")}
            </p>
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

      {phase === "failed" && error && (
        <div className="mt-5">
          <Notice
            tone="danger"
            title={status.lockSource === "github" ? t("update.failed") : t("gate.openFailed")}
          >
            <span className="selectable break-all font-mono text-[12px]">{error}</span>
          </Notice>
        </div>
      )}
    </GateScreen>
  );
}
