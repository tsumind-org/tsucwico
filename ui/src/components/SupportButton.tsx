// "Đồng hành" (PRODUCT_POLICY 3.7): only in About, never opens by itself.
// Its primary button goes through the same external confirmation as any exit.

import { useState } from "react";
import type { Locale } from "../types";
import { openDonatePage } from "../api";
import { supportText } from "../external";
import { Button, Modal } from "./primitives";

export function SupportButton({ locale }: { locale: Locale }) {
  const [open, setOpen] = useState(false);
  const text = supportText(locale);
  return (
    <>
      <Button onClick={() => setOpen(true)}>
        <span aria-hidden="true">☕</span>
        {text.button}
      </Button>
      <Modal
        open={open}
        title={text.title}
        onClose={() => setOpen(false)}
        width="max-w-md"
        footer={
          <>
            <Button variant="ghost" onClick={() => setOpen(false)}>
              {text.close}
            </Button>
            <Button
              variant="primary"
              onClick={() => {
                setOpen(false);
                void openDonatePage();
              }}
            >
              {text.primary}
            </Button>
          </>
        }
      >
        <div className="space-y-3 text-left text-sm" style={{ color: "var(--text-secondary)" }}>
          {text.paragraphs.map((paragraph) => (
            <p key={paragraph}>{paragraph}</p>
          ))}
        </div>
      </Modal>
    </>
  );
}
