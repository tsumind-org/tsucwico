/**
 * The confirmation step.
 *
 * This dialog exists because a debloater's worst outcome is a user who did
 * not realise what they had selected. So it shows, in order: what will be
 * backed up first, exactly which items go and by which steps, and - most
 * importantly - what the engine *refused* to do and why. A silently dropped
 * selection would teach users that the checkbox is a suggestion.
 */

import type { RemovalPlan } from "../types";
import { kindLabel, stepLabel, translator } from "../i18n";
import { Button, Modal, Notice, SafetyBadge } from "./primitives";
import { Pager } from "./Pager";
import { usePaged } from "../pagination";
import { deepCleanTargets } from "../overview";

interface Props {
  open: boolean;
  plan: RemovalPlan | null;
  busy: boolean;
  /** Xoá tận gốc tàn dư: mặc định tắt, chọn ở đây (DESIGN_SYSTEM 5.1). */
  deepClean: boolean;
  onDeepCleanChange: (value: boolean) => void;
  onClose: () => void;
  onDryRun: () => void;
  onExecute: () => void;
}

export function PlanDialog({
  open,
  plan,
  busy,
  deepClean,
  onDeepCleanChange,
  onClose,
  onDryRun,
  onExecute,
}: Props) {
  const t = translator();
  if (!plan) return null;

  const totalSteps =
    plan.preamble.length +
    plan.items.reduce((sum, item) => sum + item.steps.length, 0);

  return (
    <Modal
      open={open}
      title={t("plan.title")}
      onClose={onClose}
      footer={
        <>
          <Button variant="ghost" onClick={onClose} disabled={busy}>
            {t("action.cancel")}
          </Button>
          <Button variant="outline" onClick={onDryRun} disabled={busy || !plan.items.length}>
            {t("action.preview")}
          </Button>
          <Button
            variant="danger"
            onClick={onExecute}
            disabled={busy || !plan.items.length}
          >
            {t("action.remove")} ({plan.items.length})
          </Button>
        </>
      }
    >
      {plan.items.length === 0 ? (
        <Notice tone="warning" title={t("plan.empty")} />
      ) : (
        <>
          <Notice tone="warning" title={t("plan.confirmTitle")}>
            {t("plan.confirmBody")}
          </Notice>

          <div className="cw-card mt-4 p-3.5">
            <label className="flex items-start gap-2 text-[13px]">
              <input
                type="checkbox"
                checked={deepClean}
                disabled={busy}
                onChange={(event) => onDeepCleanChange(event.target.checked)}
                className="mt-0.5 h-4 w-4 accent-[var(--primary)]"
              />
              <span>
                <span className="font-medium">{t("plan.deepClean")}</span>
                {!deepClean && (
                  <span className="mt-0.5 block" style={{ color: "var(--text-secondary)" }}>
                    {t("plan.deepCleanHint")}
                  </span>
                )}
              </span>
            </label>
            {deepClean && <DeepCleanList items={plan.items} />}
          </div>

          {plan.preamble.length > 0 && (
            <ul className="mt-4 space-y-1.5">
              {plan.preamble.map((step) => (
                <li
                  key={step.kind}
                  className="flex items-center gap-2 text-[13px]"
                  style={{ color: "var(--text-secondary)" }}
                >
                  <span style={{ color: "var(--success)" }}>✓</span>
                  {step.kind === "createRestorePoint"
                    ? t("plan.restorePoint")
                    : t("plan.registryBackup")}
                </li>
              ))}
            </ul>
          )}

          <p className="mt-5 mb-2 text-[13px]" style={{ color: "var(--text-muted)" }}>
            {plan.items.length} × {t("scan.itemsFound")} · {totalSteps} {t("plan.steps")}
          </p>

          <PlanItems items={plan.items} />
        </>
      )}

      {plan.rejected.length > 0 && (
        <>
          <h3 className="mt-6 mb-2 text-sm font-semibold">{t("plan.rejected")}</h3>
          <ul className="space-y-2">
            {plan.rejected.map((rejection) => (
              <li
                key={rejection.itemId}
                className="rounded-[var(--r-control)] border px-3.5 py-2.5"
                style={{
                  borderColor:
                    rejection.code === "protected_component"
                      ? "color-mix(in srgb, var(--danger) 35%, transparent)"
                      : "var(--border-subtle)",
                  background:
                    rejection.code === "protected_component"
                      ? "color-mix(in srgb, var(--danger) 7%, transparent)"
                      : "var(--surface-sunken)",
                }}
              >
                <div className="flex items-center gap-2">
                  <span aria-hidden="true">
                    {rejection.code === "protected_component" ? "⛊" : "⚠"}
                  </span>
                  <span className="text-sm font-medium">{rejection.name}</span>
                  <code
                    className="rounded-[var(--r-control)] px-1 text-[11px]"
                    style={{ background: "var(--surface-panel)", color: "var(--text-muted)" }}
                  >
                    {rejection.code}
                  </code>
                </div>
                <p className="mt-1 text-[12px]" style={{ color: "var(--text-secondary)" }}>
                  {rejection.detail}
                </p>
              </li>
            ))}
          </ul>
        </>
      )}
    </Modal>
  );
}

/** The plan's items, paged inside their own frame (DATA_TABLE: modals too). */
function PlanItems({ items }: { items: RemovalPlan["items"] }) {
  const t = translator();
  const paged = usePaged("plan", items, String(items.length));
  return (
    <div className="overflow-hidden rounded-[var(--r-control)] border" style={{ borderColor: "var(--border-subtle)" }}>
    <ul
      className="divide-y"
      style={{ borderColor: "var(--border-subtle)" }}
    >
      {paged.pageItems.map((item) => (
        <li
          key={item.itemId}
          className="px-3.5 py-2.5"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <div className="flex flex-wrap items-center gap-2">
            <SafetyBadge safety={item.safety} compact />
            <span className="text-sm font-medium">{item.name}</span>
            <span className="text-[11px]" style={{ color: "var(--text-muted)" }}>
              {kindLabel(item.source)}
            </span>
          </div>
          <ol
            className="mt-1.5 flex flex-wrap gap-1.5 text-[11px]"
            style={{ color: "var(--text-muted)" }}
          >
            {item.steps.map((step, index) => (
              <li
                key={`${item.itemId}-${step.kind}-${index}`}
                className="rounded-[var(--r-control)] px-1.5 py-0.5"
                style={{ background: "var(--surface-sunken)" }}
              >
                {index + 1}. {stepLabel(step.kind)}
              </li>
            ))}
          </ol>
        </li>
      ))}
    </ul>
      <Pager paged={paged} label={t("pager.plan")} />
    </div>
  );
}

/** Thư mục và khoá registry sẽ bị xoá thêm, lấy từ chính kế hoạch backend dựng. */
function DeepCleanList({ items }: { items: RemovalPlan["items"] }) {
  const t = translator();
  const groups = items
    .map((item) => ({ item, ...deepCleanTargets(item.steps) }))
    .filter((group) => group.files.length + group.registry.length > 0);
  if (groups.length === 0) {
    return (
      <p className="mt-2 text-[12px]" style={{ color: "var(--text-secondary)" }}>
        {t("plan.deepCleanNone")}
      </p>
    );
  }
  return (
    <div className="selectable mt-3 max-h-56 space-y-3 overflow-y-auto text-[12px]">
      {groups.map(({ item, files, registry }) => (
        <div key={item.itemId}>
          <p className="font-medium">{item.name}</p>
          {files.length > 0 && (
            <>
              <p style={{ color: "var(--text-muted)" }}>{t("plan.deepCleanFiles")}</p>
              <ul className="font-mono" style={{ color: "var(--text-secondary)" }}>
                {files.map((path) => (
                  <li key={path} className="break-all">{path}</li>
                ))}
              </ul>
            </>
          )}
          {registry.length > 0 && (
            <>
              <p style={{ color: "var(--text-muted)" }}>{t("plan.deepCleanRegistry")}</p>
              <ul className="font-mono" style={{ color: "var(--text-secondary)" }}>
                {registry.map((key) => (
                  <li key={key} className="break-all">{key}</li>
                ))}
              </ul>
            </>
          )}
        </div>
      ))}
    </div>
  );
}
