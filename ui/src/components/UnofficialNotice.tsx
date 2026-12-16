/**
 * "Phiên bản không chính thức" (APP_INTEGRITY 2.3, ADR-0003 mục 7).
 *
 * Shown when tsudev.com answered `403 {"error":"untrusted_client"}`. Same // TMNC-EXCEPTION: bản kê phiên bản do máy chủ trung tâm phục vụ, đổi host ở B10
 * frame as the update gate: verbatim wording, exactly two buttons -
 * "Tải bản chính thức" (a fixed URL held by Rust) and "Xuất dữ liệu".
 * The app never claims to be "verified": a desktop build has no attestation.
 */

import { useState } from "react";
import type { ExportSettings, Locale } from "../types";
import { translator } from "../i18n";
import * as api from "../api";
import { unofficialText } from "../gate";
import { GateScreen } from "./GateScreen";
import { Notice } from "./primitives";

export function UnofficialNotice({
  locale,
  exportSettings,
}: {
  locale: Locale;
  exportSettings: () => ExportSettings;
}) {
  const t = translator(locale);
  const [state, setState] = useState<"idle" | "opening" | "opened" | "failed">("idle");
  const [error, setError] = useState<string | null>(null);

  const download = async () => {
    setState("opening");
    setError(null);
    try {
      setState((await api.openDownloadPage()) ? "opened" : "idle");
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
      setState("failed");
    }
  };

  return (
    <GateScreen
      text={unofficialText(locale)}
      locale={locale}
      onPrimary={() => void download()}
      primaryBusy={state === "opening"}
      exportSettings={exportSettings}
    >
      {state === "opened" && (
        <div className="mt-5">
          <Notice tone="info" title={t("gate.downloadOpened")} />
        </div>
      )}
      {state === "failed" && error && (
        <div className="mt-5">
          <Notice tone="danger" title={t("gate.openFailed")}>
            <span className="selectable break-all font-mono text-[12px]">{error}</span>
          </Notice>
        </div>
      )}
    </GateScreen>
  );
}
