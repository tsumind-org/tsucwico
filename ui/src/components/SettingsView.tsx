/**
 * "Cài đặt": giao diện Sáng / Tối / Hệ thống và tuỳ chọn quét sâu.
 * Hai thứ này trước đây nằm ở thanh trên và thanh công cụ của tab Phần mềm.
 */

import { THEME_CHOICES, type ThemeChoice } from "../defaults";
import { translator } from "../i18n";
import { Panel } from "./primitives";

interface Props {
  theme: ThemeChoice;
  onTheme: (theme: ThemeChoice) => void;
  deepScan: boolean;
  onDeepScan: (value: boolean) => void;
}

export function SettingsView({ theme, onTheme, deepScan, onDeepScan }: Props) {
  const t = translator();
  return (
    <div className="flex max-w-2xl flex-col gap-3">
      <h2 className="text-lg font-semibold">{t("settings.title")}</h2>

      <Panel>
        <h3 className="mb-3 text-sm font-semibold">{t("theme.group")}</h3>
        <div role="radiogroup" aria-label={t("theme.group")} className="flex flex-wrap gap-2">
          {THEME_CHOICES.map((choice, i) => (
            <button
              key={choice}
              type="button"
              role="radio"
              aria-checked={theme === choice}
              tabIndex={theme === choice ? 0 : -1}
              onClick={() => onTheme(choice)}
              onKeyDown={(e) => {
                const step =
                  e.key === "ArrowRight" || e.key === "ArrowDown"
                    ? 1
                    : e.key === "ArrowLeft" || e.key === "ArrowUp"
                      ? -1
                      : 0;
                if (!step) return;
                e.preventDefault();
                const next = THEME_CHOICES[(i + step + THEME_CHOICES.length) % THEME_CHOICES.length] as ThemeChoice;
                onTheme(next);
                (e.currentTarget.parentElement?.querySelectorAll("button")[THEME_CHOICES.indexOf(next)] as
                  | HTMLButtonElement
                  | undefined)?.focus();
              }}
              className={`cw-btn ${theme === choice ? "cw-btn--primary" : ""}`}
            >
              {t(`theme.${choice}`)}
            </button>
          ))}
        </div>
      </Panel>

      <Panel>
        <h3 className="mb-3 text-sm font-semibold">{t("settings.scanTitle")}</h3>
        <label className="flex items-start gap-2 text-[13px]" style={{ color: "var(--text-secondary)" }}>
          <input
            type="checkbox"
            checked={deepScan}
            onChange={(event) => onDeepScan(event.target.checked)}
            className="mt-0.5 h-4 w-4 accent-[var(--primary)]"
          />
          <span>
            <span className="font-medium" style={{ color: "var(--text-primary)" }}>
              {t("scan.deep")}
            </span>
            <br />
            {t("scan.deepHint")}
          </span>
        </label>
      </Panel>
    </div>
  );
}
