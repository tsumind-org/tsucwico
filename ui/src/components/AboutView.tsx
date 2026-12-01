/**
 * The about panel.
 *
 * Beyond version numbers, it reports how much protection is actually loaded -
 * how many Safe, Caution and Critical rules the safety database contains - so
 * a user can tell at a glance whether the guard rails are in place, and where
 * the rollback artefacts for their last run were written.
 */

import { useState } from "react";
import type { AboutInfo, AccountView, ExportSettings, ExportSummary, Locale } from "../types";
import { formatBytes, formatDate, translator } from "../i18n";
import { AccountPanel } from "./AccountPanel";
import { Brand, MakerBrand } from "./Brand";
import { Button, Notice, Panel } from "./primitives";
import { exportData, openBackupDir, openDonatePage, openProductSite } from "../api";

export function AboutView({
  info,
  locale,
  account,
  onAccountChange,
  exportSettings,
}: {
  info: AboutInfo | null;
  locale: Locale;
  account: AccountView;
  onAccountChange: (next: AccountView) => void;
  exportSettings: () => ExportSettings;
}) {
  const t = translator(locale);
  const [exporting, setExporting] = useState(false);
  const [exported, setExported] = useState<ExportSummary | null>(null);
  const [exportError, setExportError] = useState<string | null>(null);
  const runExport = async () => {
    setExporting(true);
    setExportError(null);
    setExported(null);
    try {
      const summary = await exportData(exportSettings());
      if (summary) setExported(summary);
    } catch (cause) {
      setExportError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setExporting(false);
    }
  };
  if (!info) return null;

  const rows: [string, string][] = [
    [t("about.engine"), `cwico-core ${info.appVersion}`],
    [t("about.release"), info.appRelease],
    [t("about.os"), info.platform.osDescription],
    [t("about.arch"), info.platform.arch],
    [
      t("about.safetyDb"),
      `v${info.safetyDbVersion} (${formatDate(info.safetyDbUpdated)}) - ${info.safetyRules} ${t(
        "about.rules",
      )}`,
    ],
    [t("about.backupDir"), info.backupDir],
  ];

  return (
    <div className="mx-auto flex max-w-2xl flex-col gap-4">
      <Panel className="flex flex-col items-center gap-4 py-8 text-center">
        <Brand size="lg" />
        <div>
          <p className="text-sm font-medium">{t("app.subtitle")}</p>
          <p className="selectable mt-1 text-[13px]" style={{ color: "var(--text-muted)" }}>
            {info.appRelease} · MIT
          </p>
        </div>
        <div className="flex flex-wrap justify-center gap-2">
          <Button variant="primary" onClick={() => void openProductSite()}>
            {t("about.website")} ↗
          </Button>
          <Button onClick={() => void openDonatePage()}>{t("about.donate")} ↗</Button>
        </div>
        <p className="text-[12px]" style={{ color: "var(--text-muted)" }}>
          {t("about.donateNote")}
        </p>
        <p className="flex items-center gap-1.5 text-[12px]" style={{ color: "var(--text-muted)" }}>
          {t("about.madeBy")} <MakerBrand size="sm" />
        </p>
      </Panel>

      <AccountPanel account={account} locale={locale} onChange={onAccountChange} />

      <Panel>
        <h3 className="mb-1 text-sm font-semibold">{t("about.localData")}</h3>
        <p className="text-[13px]" style={{ color: "var(--text-secondary)" }}>
          {t("about.localDataBody")}
        </p>
      </Panel>

      <Panel>
        <h3 className="mb-3 text-sm font-semibold">{t("about.safetyDb")}</h3>
        <div className="grid grid-cols-3 gap-3">
          {[
            { label: t("safety.safe"), value: info.safeRules, colour: "var(--success)" },
            { label: t("safety.caution"), value: info.cautionRules, colour: "var(--warning)" },
            { label: t("safety.critical"), value: info.criticalRules, colour: "var(--danger)" },
          ].map((cell) => (
            <div
              key={cell.label}
              className="rounded-lg border px-3 py-3 text-center"
              style={{
                borderColor: `color-mix(in srgb, ${cell.colour} 30%, transparent)`,
                background: `color-mix(in srgb, ${cell.colour} 7%, transparent)`,
              }}
            >
              <p className="font-display text-2xl font-semibold tabular-nums" style={{ color: cell.colour }}>
                {cell.value}
              </p>
              <p className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
                {cell.label}
              </p>
            </div>
          ))}
        </div>
      </Panel>

      <Panel>
        <dl className="space-y-2.5">
          {rows.map(([label, value]) => (
            <div key={label} className="flex flex-wrap items-baseline gap-2">
              <dt
                className="w-40 shrink-0 text-[12px] font-semibold uppercase tracking-wide"
                style={{ color: "var(--text-muted)" }}
              >
                {label}
              </dt>
              <dd className="selectable min-w-0 flex-1 break-all font-mono text-[12px]">
                {value}
              </dd>
            </div>
          ))}
        </dl>
        <div className="mt-4">
          <Button variant="outline" onClick={() => void openBackupDir()}>
            {t("action.openBackups")}
          </Button>
        </div>
      </Panel>

      <Panel>
        <h3 className="mb-1 text-sm font-semibold">{t("export.title")}</h3>
        <p className="text-[13px]" style={{ color: "var(--text-secondary)" }}>
          {t("export.hint")}
        </p>
        <div className="mt-4">
          <Button variant="outline" onClick={() => void runExport()} disabled={exporting}>
            {t("export.title")}
          </Button>
        </div>
        <div aria-live="polite">
          {exported && (
            <div className="mt-4">
              <Notice tone="success" title={t("export.done")}>
                {exported.files} {t("export.doneBody")} · {formatBytes(locale, exported.bytes)}
              </Notice>
            </div>
          )}
          {exportError && (
            <div className="mt-4">
              <Notice tone="danger" title={t("export.failed")}>
                <span className="selectable break-all font-mono text-[12px]">{exportError}</span>
              </Notice>
            </div>
          )}
        </div>
      </Panel>

      {!info.platform.systemRestoreAvailable && (
        <Notice tone="warning" title={t("restore.unavailable")}>
          {t("restore.unavailableBody")}
        </Notice>
      )}
    </div>
  );
}
