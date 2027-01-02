/**
 * Application shell and the one place selection state lives.
 *
 * The flow the whole interface is built around:
 *
 *   scan → select → build a plan → read what was refused → confirm → run
 *
 * The plan step is not optional and not skippable. Every destructive action
 * passes through `buildPlan`, which is the same Rust code path the CLI uses,
 * so the front end cannot invent a shortcut around the safety gate.
 */

import { useCallback, useEffect, useMemo, useState } from "react";
import * as api from "./api";
import { CwicoError } from "./api";
import { formatDateTime, translator } from "./i18n";
import {
  initialTheme,
  type ThemeChoice,
} from "./defaults";
import type {
  AboutInfo,
  ExportSettings,
  UpdateStatus,
  ProgressEvent,
  RemovalPlan,
  RunReport,
  ScanOptions,
  ScanReport,
  Selection,
  SoftwareItem,
  Tweak,
  TweakOutcome,
} from "./types";
import { DEFAULT_PLAN_OPTIONS, DEFAULT_SCAN_OPTIONS } from "./types";
import { Brand } from "./components/Brand";
import { NavIcon } from "./components/NavIcon";
import { SettingsView } from "./components/SettingsView";
import { overviewState } from "./overview";
import { AboutView } from "./components/AboutView";
import { ExternalDialog } from "./components/ExternalDialog";
import { ConfirmCaution } from "./components/ConfirmCaution";
import { PlanDialog } from "./components/PlanDialog";
import { RunPanel, eventToLine, type LogLine } from "./components/RunPanel";
import { SoftwareTable } from "./components/SoftwareTable";
import { TweaksView } from "./components/TweaksView";
import { UpdateGate } from "./components/UpdateGate";
import { UnofficialNotice } from "./components/UnofficialNotice";
import {
  storedPageSizes,
  RECHECK_INTERVAL_MS,
  dueOnResume,
  gateKind,
  badgeLevel,
  gateToShow,
  shouldApplyRecheck,
} from "./gate";
import { withoutUrls } from "./external";
import { Button, Notice, Panel, ProgressBar } from "./components/primitives";
import { formatBytes } from "./i18n";

import { RESUME_KEY, type Tab, decodeResume, encodeResume } from "./resume";

const THEME_KEY = "cwico.theme";
/** Chỉ Sáng / Tối / Hệ thống; lần đầu theo hệ thống (PRODUCT_POLICY 1, xem defaults.ts). */
const systemDark = () => window.matchMedia("(prefers-color-scheme: dark)").matches;

export default function App() {
  const [theme, setTheme] = useState<ThemeChoice>(() => initialTheme(localStorage.getItem(THEME_KEY)));
  const [osDark, setOsDark] = useState(systemDark);
  const dark = theme === "dark" || (theme === "system" && osDark);
  // Reopen the tab the app was on before a one-click update restarted it
  // (APP_INTEGRITY 2.7 bước 4). Read once; the elevated copy that installs
  // leaves it for the copy the installer restarts.
  const [tab, setTab] = useState<Tab>(() => {
    const resumed = decodeResume(localStorage.getItem(RESUME_KEY), Date.now());
    return resumed ?? "overview";
  });
  const [updateLaunch, setUpdateLaunch] = useState(false);
  useEffect(() => {
    void api.updateLaunch().then((elevatedForUpdate) => {
      setUpdateLaunch(elevatedForUpdate);
      if (!elevatedForUpdate) localStorage.removeItem(RESUME_KEY);
    });
  }, []);
  const saveResume = useCallback(() => {
    localStorage.setItem(RESUME_KEY, encodeResume(tab, Date.now()));
  }, [tab]);

  /** `null` while the check is still running - the app is not shown yet. */
  const [update, setUpdate] = useState<UpdateStatus | null>(null);
  /** A gate found by a later check, held back while a plan is running. */
  const [pendingGate, setPendingGate] = useState<UpdateStatus | null>(null);

  const [about, setAbout] = useState<AboutInfo | null>(null);
  const [report, setReport] = useState<ScanReport | null>(null);
  const [scanning, setScanning] = useState(false);
  const [deepScan, setDeepScan] = useState(false);

  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [confirmed, setConfirmed] = useState<Set<string>>(new Set());
  // Việc xoá khó hoàn tác không được đánh dấu sẵn (DESIGN_SYSTEM 5.1): chọn ở bước xác nhận gỡ.
  const [deepClean, setDeepClean] = useState(false);

  /** The Caution/Unknown item awaiting its own acknowledgement. */
  const [pendingConfirm, setPendingConfirm] = useState<SoftwareItem | null>(null);

  const [plan, setPlan] = useState<RemovalPlan | null>(null);
  const [planOpen, setPlanOpen] = useState(false);

  const [running, setRunning] = useState(false);
  const [runOpen, setRunOpen] = useState(false);
  const [runReport, setRunReport] = useState<RunReport | null>(null);
  const [progress, setProgress] = useState<number | undefined>(undefined);

  const [lines, setLines] = useState<LogLine[]>([]);
  const [error, setError] = useState<string | null>(null);

  const [tweaks, setTweaks] = useState<Tweak[]>([]);
  const [tweakBusy, setTweakBusy] = useState(false);
  const [tweakOutcomes, setTweakOutcomes] = useState<TweakOutcome[]>([]);
  const t = translator();

  /** Display settings carried by "Xuất dữ liệu"; Rust re-validates them. */
  const exportSettings = (): ExportSettings => {
    let pageSizes: Record<string, number> = {};
    try {
      pageSizes = storedPageSizes(localStorage);
    } catch {
      /* storage unavailable: export without page sizes */
    }
    return { theme, pageSizes };
  };

  /* ------------------------------------------------------------- effects */

  useEffect(() => {
    document.documentElement.classList.toggle("dark", dark);
    // The ecosystem tokens key off data-theme; the `dark` class stays for Tailwind.
    document.documentElement.dataset.theme = dark ? "dark" : "light";
  }, [dark]);

  useEffect(() => {
    localStorage.setItem(THEME_KEY, theme);
  }, [theme]);

  // "Hệ thống": đổi theo Windows ngay, không cần mở lại app.
  useEffect(() => {
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const onChange = () => setOsDark(mq.matches);
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, []);

  // Checked before the application is shown, because the gate must not appear
  // in the middle of someone's work. Bounded so a hanging request cannot leave
  // the user staring at a splash screen: a timeout is treated exactly like any
  // other failed check, and the app starts normally.
  useEffect(() => {
    const CHECK_TIMEOUT_MS = 10_000;
    let settled = false;

    const settle = (status: UpdateStatus) => {
      if (!settled) {
        settled = true;
        setUpdate(status);
      }
    };

    const timer = window.setTimeout(
      () =>
        settle({
          available: false,
          checked: false,
          checkError: `the update check did not answer within ${
            CHECK_TIMEOUT_MS / 1000
          }s`,
          currentRelease: "",
          behind: 0,
          channel: "github",
          unofficial: false,
          currentVersion: "",
        }),
      CHECK_TIMEOUT_MS,
    );

    void api.checkForUpdate().then((status) => {
      window.clearTimeout(timer);
      settle(status);
    });

    return () => window.clearTimeout(timer);
  }, []);

  // Later checks (APP_INTEGRITY 2.2, ADR-0003 mục 8): every 6 hours, when the
  // window comes back after >= 30 minutes in the background, and right after
  // a call was refused with `426`/`403 untrusted_client`. Only a result that
  // closes the gate is kept; it waits for a running plan (see `gateToShow`).
  useEffect(() => {
    let inFlight = false;
    const recheck = () => {
      if (inFlight) return;
      inFlight = true;
      void api
        .checkForUpdate()
        .then((next) => {
          if (shouldApplyRecheck(next)) setPendingGate(next);
        })
        .finally(() => {
          inFlight = false;
        });
    };
    const timer = window.setInterval(recheck, RECHECK_INTERVAL_MS);
    let hiddenAt: number | null = null;
    const onVisibility = () => {
      if (document.visibilityState === "hidden") {
        hiddenAt = Date.now();
        return;
      }
      const due = dueOnResume(hiddenAt, Date.now());
      hiddenAt = null;
      if (due) recheck();
    };
    document.addEventListener("visibilitychange", onVisibility);
    window.addEventListener(api.GATE_SIGNAL_EVENT, recheck);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", onVisibility);
      window.removeEventListener(api.GATE_SIGNAL_EVENT, recheck);
    };
  }, []);

  // Shown even while a running plan holds the gate back (APP_INTEGRITY 2.6).
  const outdated = pendingGate?.available ? pendingGate : update;
  const behind = outdated?.available ? outdated.behind : 0;
  useEffect(() => api.showUpdateBadge(behind), [behind]);

  // Keys that older builds left behind are cleared here.
  useEffect(() => {
    try {
      for (const key of Object.keys(localStorage)) {
        if (api.isLegacyLocalKey(key)) localStorage.removeItem(key);
      }
    } catch {
      /* storage unavailable: nothing to clean */
    }
  }, []);

  useEffect(() => {
    api.about().then(setAbout).catch(() => setAbout(null));
    api
      .tweakCatalog()
      .then((catalog) => setTweaks(catalog.tweaks))
      .catch(() => setTweaks([]));
  }, []);

  useEffect(() => {
    let counter = 0;
    let unlisten: (() => void) | undefined;

    void api
      .onProgress((event: ProgressEvent) => {
        const line = eventToLine(event, (counter += 1));
        if (line) setLines((previous) => [...previous.slice(-400), line]);

        if (event.type === "stepStarted") {
          setProgress(event.index / Math.max(event.total, 1));
        }
        if (event.type === "runFinished" || event.type === "scanFinished") {
          setProgress(undefined);
        }
      })
      .then((fn) => {
        unlisten = fn;
      });

    return () => unlisten?.();
  }, []);

  /* -------------------------------------------------------------- actions */

  const handleError = useCallback((cause: unknown) => {
    setError(
      cause instanceof CwicoError
        ? `${cause.message} (${cause.code})`
        : String(cause),
    );
  }, []);

  const runScan = useCallback(async () => {
    setScanning(true);
    setError(null);
    setLines([]);
    try {
      const options: ScanOptions = deepScan
        ? {
            ...DEFAULT_SCAN_OPTIONS,
            leftovers: true,
            includeSystemComponents: true,
            includeNonRemovable: true,
            measureDiskUsage: true,
          }
        : DEFAULT_SCAN_OPTIONS;
      const result = await api.scan(options);
      setReport(result);
      // Ids are stable across scans, but an item that vanished must not stay
      // selected or the next plan would fail on a ghost.
      const present = new Set(result.items.map((item) => item.id));
      setSelected((previous) => new Set([...previous].filter((id) => present.has(id))));
    } catch (cause) {
      handleError(cause);
    } finally {
      setScanning(false);
    }
  }, [deepScan, handleError]);

  const items = report?.items ?? [];

  const deselect = useCallback((id: string) => {
    setSelected((previous) => {
      const next = new Set(previous);
      next.delete(id);
      return next;
    });
    setConfirmed((previous) => {
      const next = new Set(previous);
      next.delete(id);
      return next;
    });
  }, []);

  const toggleItem = useCallback(
    (item: SoftwareItem) => {
      // Critical items are not selectable at all - the row renders a lock
      // instead of a checkbox, and this is the second line of that defence.
      if (item.safety === "critical") return;

      if (selected.has(item.id)) {
        deselect(item.id);
        return;
      }

      // Caution and Unknown items need a deliberate acknowledgement, not a
      // tick. The dialog is what sets `confirmed`, and `confirmed` is what
      // the engine requires before it will plan the removal.
      if (item.safety === "caution" || item.safety === "unknown") {
        setPendingConfirm(item);
        return;
      }

      setSelected((previous) => new Set(previous).add(item.id));
    },
    [selected, deselect],
  );

  const acceptPendingConfirm = useCallback(() => {
    if (!pendingConfirm) return;
    setSelected((previous) => new Set(previous).add(pendingConfirm.id));
    setConfirmed((previous) => new Set(previous).add(pendingConfirm.id));
    setPendingConfirm(null);
  }, [pendingConfirm]);

  const selectAllSafe = useCallback(() => {
    setSelected(
      new Set(items.filter((item) => item.safety === "safe").map((item) => item.id)),
    );
    setConfirmed(new Set());
  }, [items]);

  const clearSelection = useCallback(() => {
    setSelected(new Set());
    setConfirmed(new Set());
  }, []);

  const selectionsFor = useCallback(
    (deep: boolean): Selection[] =>
      Array.from(selected, (id) => ({
        itemId: id,
        action: deep ? "uninstall_and_deep_clean" : "uninstall",
        confirmed: confirmed.has(id),
      })),
    [selected, confirmed],
  );
  const selections = useMemo(() => selectionsFor(deepClean), [selectionsFor, deepClean]);

  // Kế hoạch đang mở phải khớp ô "xoá tận gốc": khoá nút trong lúc dựng lại, dựng lỗi thì bỏ kế hoạch cũ.
  const [planBuilding, setPlanBuilding] = useState(false);
  const reviewPlan = useCallback(async (deep: boolean = deepClean) => {
    setError(null);
    setPlanBuilding(true);
    try {
      const built = await api.buildPlan(selectionsFor(deep), {
        ...DEFAULT_PLAN_OPTIONS,
        dryRun: false,
      });
      setPlan(built);
      setPlanOpen(true);
    } catch (cause) {
      setPlanOpen(false);
      setPlan(null);
      handleError(cause);
    } finally {
      setPlanBuilding(false);
    }
  }, [deepClean, selectionsFor, handleError]);

  const changeDeepClean = useCallback(
    (deep: boolean) => {
      setDeepClean(deep);
      void reviewPlan(deep);
    },
    [reviewPlan],
  );

  const execute = useCallback(
    async (dryRun: boolean) => {
      if (!plan) return;
      setPlanOpen(false);
      setLines([]);
      setRunReport(null);
      setRunOpen(true);
      setRunning(true);
      try {
        const target: RemovalPlan = dryRun
          ? await api.buildPlan(selections, { ...DEFAULT_PLAN_OPTIONS, dryRun: true })
          : plan;
        const result = await api.executePlan(target);
        setRunReport(result);
        if (!dryRun) {
          clearSelection();
          await runScan();
        }
      } catch (cause) {
        handleError(cause);
      } finally {
        setRunning(false);
        setProgress(undefined);
      }
    },
    [plan, selections, clearSelection, runScan, handleError],
  );

  const applyTweaks = useCallback(
    async (ids: string[], enable: boolean) => {
      setTweakBusy(true);
      setError(null);
      try {
        setTweakOutcomes(await api.applyTweaks(ids, enable, false));
      } catch (cause) {
        handleError(cause);
      } finally {
        setTweakBusy(false);
      }
    },
    [handleError],
  );

  /* ---------------------------------------------------------------- view */

  const elevated = about?.platform.elevated ?? false;
  const selectedItems = items.filter((item) => selected.has(item.id));
  const selectedBytes = selectedItems.reduce(
    (sum, item) => sum + (item.sizeBytes ?? 0),
    0,
  );

  // Nothing is rendered until the update check has settled: showing the app
  // and then yanking it away a second later would be worse than a brief wait.
  if (update === null) {
    return (
      <div
        className="flex h-full flex-col items-center justify-center gap-5"
        style={{ background: "var(--surface-app)" }}
      >
        <Brand size="lg" />
        <p className="text-sm" style={{ color: "var(--text-muted)" }}>
          {t("update.checking")}
        </p>
        <div className="w-56">
          <ProgressBar />
        </div>
      </div>
    );
  }

  // A gate found mid-session waits until the run has finished AND its report
  // was closed: the report (what was removed, where the backups are) must
  // stay readable; the panel cannot start anything new.
  const gate = gateToShow(update, pendingGate, running || runOpen);
  if (gate && gateKind(gate) === "lock") {
    return (
      <>
      <ExternalDialog />
      <UpdateGate
        status={gate}
        exportSettings={exportSettings}
        autoStart={updateLaunch}
        onBeforeInstall={updateLaunch ? undefined : saveResume}
      />
      </>
    );
  }
  if (gate && gateKind(gate) === "unofficial") {
    return (
      <>
        <ExternalDialog />
        <UnofficialNotice exportSettings={exportSettings} />
      </>
    );
  }

  const NAV_MAIN: Tab[] = ["overview", "software", "tweaks", "activity"];
  const NAV_END: Tab[] = ["settings", "about"];
  const navButton = (id: Tab) => (
    <button
      key={id}
      type="button"
      onClick={() => setTab(id)}
      className="cw-nav"
      aria-current={tab === id ? "page" : undefined}
    >
      <NavIcon tab={id} />
      {t(`nav.${id}`)}
    </button>
  );
  const state = overviewState(scanning, report);

  return (
    <div className="flex h-full">
      {/* ------------------------------------------------------ cột trái */}
      <aside className="cw-side" aria-label={t("app.title")}>
        <div className="mb-4 px-1">
          <Brand size="md" badge={badgeLevel(outdated)} />
        </div>
        <nav className="flex flex-1 flex-col gap-0.5" aria-label={t("app.title")}>
          {NAV_MAIN.map(navButton)}
          <span className="flex-1" />
          {NAV_END.map(navButton)}
        </nav>
      </aside>

      <div className="flex min-w-0 flex-1 flex-col">
      {/* ----------------------------------------------------------- body */}
      <main className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-6 py-5">
        {error && (
          <Notice
            tone="danger"
            title={t("error.title")}
            action={
              <Button variant="ghost" onClick={() => setError(null)}>
                {t("action.close")}
              </Button>
            }
          >
            <span className="selectable">{error}</span>
          </Notice>
        )}

        {!update.checked && (
          <Notice tone="info" title={t("update.checkFailed")}>
            {t("update.checkFailedBody")}
            {update.checkError && (
              <span
                className="selectable mt-1 block font-mono text-[11px]"
                style={{ color: "var(--text-muted)" }}
              >
                {withoutUrls(update.checkError)}
              </span>
            )}
          </Notice>
        )}

        {about && !elevated && (
          <Notice
            tone="warning"
            title={t("elevation.required")}
            action={
              <Button variant="outline" onClick={() => void api.relaunchAsAdmin()}>
                {t("elevation.relaunch")}
              </Button>
            }
          >
            {t("elevation.body")}
          </Notice>
        )}

        {about && elevated && !about.platform.systemRestoreAvailable && (
          <Notice tone="warning" title={t("restore.unavailable")}>
            {t("restore.unavailableBody")}
          </Notice>
        )}

        {tab === "overview" && (
          <div className="flex flex-1 flex-col items-start justify-center gap-5 pl-2">
            <p className="max-w-xl text-xl font-semibold leading-snug" style={{ fontFamily: "var(--font-display)" }}>
              {state.kind === "never" && t("overview.never")}
              {state.kind === "scanning" && t("overview.scanning")}
              {state.kind === "scanned" &&
                t("overview.scanned")
                  .replace("{when}", formatDateTime(report?.startedAt))
                  .replace("{n}", String(state.total))
                  .replace("{safe}", String(state.safe))
                  .replace("{size}", formatBytes(state.reclaimableBytes))}
            </p>
            <Button variant="primary" onClick={() => void runScan()} disabled={scanning}>
              {scanning ? t("scan.running") : report ? t("scan.rerun") : t("scan.run")}
            </Button>
            {scanning && (
              <div className="w-72">
                <ProgressBar />
              </div>
            )}
            {state.kind === "scanned" && (
              <button
                type="button"
                onClick={() => setTab("software")}
                className="cw-btn cw-btn--ghost"
                style={{ paddingLeft: 0, color: "var(--text-link)" }}
              >
                {t("overview.viewList")} →
              </button>
            )}
          </div>
        )}

        {tab === "software" &&
          (report ? (
            <>
              <p className="text-[13px]" style={{ color: "var(--text-muted)" }}>
                {t("scan.lastScan")}: {formatDateTime(report.startedAt)} · {t("scan.reclaimable")}:{" "}
                {formatBytes(report.stats.reclaimableBytes)}
              </p>
              <SoftwareTable
                items={items}
                selected={selected}
                confirmed={confirmed}
                onToggle={toggleItem}
                onSelectAllSafe={selectAllSafe}
                onClearSelection={clearSelection}
              />
            </>
          ) : (
            <p className="text-sm" style={{ color: "var(--text-secondary)" }}>
              {t("scan.empty")}
            </p>
          ))}

        {tab === "settings" && (
          <SettingsView theme={theme} onTheme={setTheme} deepScan={deepScan} onDeepScan={setDeepScan} />
        )}

        {tab === "tweaks" && (
          <TweaksView
            tweaks={tweaks}
            busy={tweakBusy}
            outcomes={tweakOutcomes}
            onApply={(ids, enable) => void applyTweaks(ids, enable)}
          />
        )}

        {tab === "activity" && (
          <Panel className="min-h-0 flex-1 overflow-y-auto">
            <h2 className="mb-3 text-sm font-semibold">{t("activity.title")}</h2>
            {lines.length === 0 ? (
              <p className="text-sm" style={{ color: "var(--text-muted)" }}>
                {t("activity.empty")}
              </p>
            ) : (
              <div className="selectable font-mono text-[12px] leading-relaxed">
                {lines.map((line) => (
                  <div key={line.id}>{line.text}</div>
                ))}
              </div>
            )}
          </Panel>
        )}

        {tab === "about" && (
          <AboutView
            info={about}
            exportSettings={exportSettings}
          />
        )}
      </main>

      {/* ---------------------------------------------------- action bar */}
      {tab === "software" && report && selected.size > 0 && (
        <div
          className="flex shrink-0 items-center gap-4 border-t px-5 py-3"
          style={{
            background: "var(--surface-panel)",
            borderColor: "var(--border-subtle)",
          }}
        >
          <span className="text-sm">
            <strong className="tabular-nums">{selected.size}</strong> {t("select.count")}
            {selectedBytes > 0 && (
              <span style={{ color: "var(--text-muted)" }}>
                {" "}
                · {formatBytes(selectedBytes)}
              </span>
            )}
          </span>
          <span className="flex-1" />
          <Button variant="ghost" onClick={clearSelection}>
            {t("select.none")}
          </Button>
          <Button variant="primary" onClick={() => void reviewPlan(deepClean)}>
            {t("action.review")} →
          </Button>
        </div>
      )}

      {/* --------------------------------------------------------- footer */}
      <footer
        className="flex shrink-0 items-center justify-between gap-3 border-t px-5 py-2 text-[11px]"
        style={{
          background: "var(--surface-sunken)",
          borderColor: "var(--border-subtle)",
          color: "var(--text-muted)",
        }}
      >
        <span>{t("app.title")}</span>
        <span className="selectable">
          {about?.appRelease ?? update.currentRelease}
          {about && ` · ${t("about.safetyDb")} v${about.safetyDbVersion}`}
        </span>
      </footer>
      </div>

      <ConfirmCaution
        item={pendingConfirm}
        onConfirm={acceptPendingConfirm}
        onCancel={() => setPendingConfirm(null)}
      />

      <PlanDialog
        open={planOpen}
        plan={plan}
        busy={running || planBuilding}
        onClose={() => setPlanOpen(false)}
        deepClean={deepClean}
        onDeepCleanChange={changeDeepClean}
        onDryRun={() => void execute(true)}
        onExecute={() => void execute(false)}
      />

      <ExternalDialog />

      <RunPanel
        open={runOpen}
        running={running}
        progress={progress}
        lines={lines}
        report={runReport}
        onClose={() => setRunOpen(false)}
      />

    </div>
  );
}
