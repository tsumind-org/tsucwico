// The confirmation shown before anything leaves the app for the browser
// (PRODUCT_POLICY 3.9). A native modal <dialog>: top layer (so it also covers
// the update gate), built-in focus trap, Esc fires `cancel`.

import { useEffect, useId, useRef, useSyncExternalStore } from "react";
import type { Locale } from "../types";
import { externalGate } from "../api";
import { confirmText } from "../external";
import { Button } from "./primitives";

export function ExternalDialog({ locale }: { locale: Locale }) {
  const request = useSyncExternalStore(externalGate.subscribe, externalGate.current);
  const ref = useRef<HTMLDialogElement>(null);
  const cancelRef = useRef<HTMLButtonElement>(null);
  const titleId = useId();
  const bodyId = useId();

  useEffect(() => {
    const dialog = ref.current;
    if (!dialog || !request) return;
    const origin = document.activeElement;
    if (!dialog.open) dialog.showModal();
    cancelRef.current?.focus();
    return () => {
      if (dialog.open) dialog.close();
      if (origin instanceof HTMLElement && origin.isConnected) origin.focus();
    };
  }, [request]);

  if (!request) return null;
  const text = confirmText(locale, request);
  const url = new URL(request.url);
  const rest = `${url.pathname}${url.search}${url.hash}`;

  return (
    <dialog
      ref={ref}
      role="alertdialog"
      aria-labelledby={titleId}
      aria-describedby={bodyId}
      data-external-dialog=""
      onCancel={(event) => {
        event.preventDefault();
        externalGate.cancel();
      }}
      onClick={(event) => {
        if (event.target === event.currentTarget) externalGate.cancel();
      }}
      className="m-auto w-[min(32rem,calc(100vw-2rem))] rounded-xl border p-0 backdrop:bg-black/50"
      style={{
        background: "var(--surface-panel)",
        color: "var(--text-primary)",
        borderColor: "var(--border-subtle)",
      }}
    >
      <div className="p-6">
        <h2 id={titleId} className="text-base font-semibold">
          {text.title}
        </h2>
        <div id={bodyId}>
          <p className="mt-2 text-sm" style={{ color: "var(--text-secondary)" }}>
            {text.body}
          </p>
          <p className="selectable mt-3 break-all font-mono text-[12px]">
            {url.protocol}//<strong>{url.host}</strong>
            {rest}
          </p>
        </div>
        <div className="mt-6 flex justify-end gap-2">
          <Button ref={cancelRef} className="min-h-11" onClick={() => externalGate.cancel()}>
            {text.cancel}
          </Button>
          <Button variant="primary" className="min-h-11" onClick={() => void externalGate.confirm()}>
            {text.primary}
          </Button>
        </div>
      </div>
    </dialog>
  );
}
