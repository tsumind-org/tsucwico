/**
 * The full-screen, non-dismissable frame shared by the update gate and the
 * "unofficial version" screen (APP_INTEGRITY 2.2/2.3).
 *
 * It replaces the whole application, so nothing behind it can be reached;
 * focus is still trapped inside, Esc does nothing, and there is no close
 * control. Exactly two buttons - the primary action and "Xuất dữ liệu" -
 * whatever else the caller shows is status text, never another control.
 */

import { useEffect, useId, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import type { ExportSettings, ExportSummary } from "../types";
import { formatBytes, translator } from "../i18n";
import * as api from "../api";
import type { GateText } from "../gate";
import type { BadgeLevel } from "../gate";
import { Brand } from "./Brand";
import { Button, Notice } from "./primitives";

const FOCUSABLE =
  'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

export function GateScreen({
  text,
  onPrimary,
  primaryBusy,
  exportSettings,
  children,
  badge = null,
}: {
  text: GateText;
  onPrimary: () => void;
  primaryBusy: boolean;
  exportSettings: () => ExportSettings;
  /** Status under the body: progress, the Scoop command, an error. */
  children?: ReactNode;
  /** "Out of date" badge on the logo (APP_INTEGRITY 2.6). */
  badge?: BadgeLevel | null;
}) {
  const t = translator();
  const titleId = useId();
  const bodyId = useId();
  const dialogRef = useRef<HTMLDivElement>(null);
  const primaryRef = useRef<HTMLButtonElement>(null);
  const [exporting, setExporting] = useState(false);
  const [exported, setExported] = useState<ExportSummary | null>(null);
  const [exportError, setExportError] = useState<string | null>(null);

  useEffect(() => {
    primaryRef.current?.focus();
    // Esc must not close or leave the gate, wherever focus happens to be.
    const swallowEscape = (event: globalThis.KeyboardEvent) => {
      // The external-link confirmation sits above the gate and owns Esc.
      if (document.querySelector("dialog[data-external-dialog][open]")) return;
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
      }
    };
    document.addEventListener("keydown", swallowEscape, true);
    return () => document.removeEventListener("keydown", swallowEscape, true);
  }, []);

  // Focus that lands outside (a click on the background) comes back in.
  useEffect(() => {
    const pull = (event: FocusEvent) => {
      const dialog = dialogRef.current;
      if (document.querySelector("dialog[data-external-dialog][open]")) return;
      if (dialog && event.target instanceof Node && !dialog.contains(event.target)) {
        primaryRef.current?.focus();
      }
    };
    document.addEventListener("focusin", pull);
    return () => document.removeEventListener("focusin", pull);
  }, []);

  const trapTab = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key !== "Tab") return;
    const nodes = Array.from(
      dialogRef.current?.querySelectorAll<HTMLElement>(FOCUSABLE) ?? [],
    );
    const first = nodes[0];
    const last = nodes[nodes.length - 1];
    if (!first || !last) return;
    const active = document.activeElement;
    if (event.shiftKey && (active === first || !dialogRef.current?.contains(active))) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && active === last) {
      event.preventDefault();
      first.focus();
    }
  };

  const runExport = async () => {
    setExporting(true);
    setExportError(null);
    try {
      const summary = await api.exportData(exportSettings());
      if (summary) setExported(summary);
    } catch (cause) {
      setExportError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setExporting(false);
    }
  };

  return (
    <div
      className="fixed inset-0 z-[100] flex flex-col items-center justify-center overflow-y-auto px-6 py-8"
      style={{ background: "var(--surface-app)" }}
    >
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        aria-describedby={bodyId}
        onKeyDown={trapTab}
        className="w-full max-w-lg"
      >
        <div className="mb-7 flex items-center">
          <Brand size="md" linked={false} badge={badge} />
        </div>

        <div
          className="rounded-xl border p-6"
          style={{
            background: "var(--surface-panel)",
            borderColor: "var(--border-subtle)",
            boxShadow: "var(--shadow-panel)",
          }}
        >
          <h1 id={titleId} className="text-lg font-semibold">
            {text.title}
          </h1>
          <p id={bodyId} className="selectable mt-2 text-sm leading-relaxed" style={{ color: "var(--text-secondary)" }}>
            {text.body}
          </p>

          <div aria-live="polite">
            {children}
            {exported && (
              <div className="mt-5">
                <Notice tone="success" title={t("export.done")}>
                  {exported.files} {t("export.doneBody")} · {formatBytes(exported.bytes)}
                </Notice>
              </div>
            )}
            {exportError && (
              <div className="mt-5">
                <Notice tone="danger" title={t("export.failed")}>
                  <span className="selectable break-all font-mono text-[12px]">{exportError}</span>
                </Notice>
              </div>
            )}
          </div>

          <div className="mt-6 flex flex-col gap-2 sm:flex-row-reverse">
            <Button
              ref={primaryRef}
              variant="primary"
              onClick={onPrimary}
              disabled={primaryBusy}
              className="flex-1 justify-center py-2.5 text-base"
            >
              {text.primary}
            </Button>
            <Button
              variant="outline"
              onClick={() => void runExport()}
              disabled={exporting}
              className="flex-1 justify-center py-2.5 text-base"
            >
              {text.secondary}
            </Button>
          </div>
        </div>
      </div>
    </div>
  );
}
