// The one pending "leave the app" request (PRODUCT_POLICY 3.9). No React and
// no IPC here, so `npm test` can pin the rule: nothing opens until the user
// confirms, and a confirmation opens exactly once.

export type Destination = "home" | "product" | "download" | "support";

export interface ExternalRequest {
  url: string;
  destination: Destination;
}

type Listener = () => void;

export function createExternalGate(open: (url: string) => Promise<void>) {
  let pending: ExternalRequest | null = null;
  let settle: { resolve: (opened: boolean) => void; reject: (cause: unknown) => void } | null = null;
  const listeners = new Set<Listener>();
  const set = (next: ExternalRequest | null) => {
    pending = next;
    for (const listener of listeners) listener();
  };
  return {
    current: () => pending,
    subscribe(listener: Listener) {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    // Resolves `true` once the confirmed URL was handed to the browser and
    // `false` on Cancel; rejects if opening failed.
    request(next: ExternalRequest): Promise<boolean> {
      // A second exit while one is waiting for an answer is dropped.
      if (pending) return Promise.resolve(false);
      return new Promise((resolve, reject) => {
        settle = { resolve, reject };
        set(next);
      });
    },
    cancel() {
      if (!pending) return;
      const waiting = settle;
      settle = null;
      set(null);
      waiting?.resolve(false);
    },
    async confirm() {
      const taken = pending;
      if (!taken) return;
      const waiting = settle;
      settle = null;
      set(null);
      try {
        await open(taken.url);
        waiting?.resolve(true);
      } catch (cause) {
        waiting?.reject(cause);
      }
    },
  };
}

const DESTINATION = {
  vi: { home: "trang chủ", product: "trang sản phẩm", download: "trang tải về", support: "trang đồng hành" },
  en: { home: "the home page", product: "the product page", download: "the download page", support: "the support page" },
};

export function confirmText(locale: "vi" | "en", request: ExternalRequest) {
  const what = DESTINATION[locale][request.destination];
  const host = new URL(request.url).host;
  return locale === "vi"
    ? {
        title: `Mở ${what} trên ${host}?`,
        body: "TsuCwico sẽ mở trình duyệt của bạn tới địa chỉ dưới đây. Bạn có thể quay lại TsuCwico bất cứ lúc nào.",
        primary: `Mở ${what}`,
        cancel: "Huỷ",
      }
    : {
        title: `Open ${what} on ${host}?`,
        body: "TsuCwico will open your browser at the address below. You can come back to TsuCwico at any time.",
        primary: `Open ${what}`,
        cancel: "Cancel",
      };
}

// Verbatim in Vietnamese: UNG_HO_VA_MO_NGOAI_APP.md section 2 (ADR-0038).
export function supportText(locale: "vi" | "en") {
  return locale === "vi"
    ? {
        button: "Đồng hành",
        title: "Mời tác giả ly cà phê",
        paragraphs: [
          "TsuCwico miễn phí và không quảng cáo. Nếu TsuCwico giúp bạn tiết kiệm thời gian, hãy mời tác giả một ly cà phê để có thêm động lực duy trì và phát triển TsuCwico.",
          "Đồng hành là tự nguyện và không mở khoá gì thêm: mọi tính năng vẫn miễn phí cho tất cả mọi người.",
          "Kênh đồng hành chỉ được công bố tại tsumind.com.",
        ],
        primary: "Mở trang đồng hành",
        close: "Đóng",
      }
    : {
        button: "Support",
        title: "Buy the author a coffee",
        paragraphs: [
          "TsuCwico is free and has no ads. If TsuCwico saves you time, buy the author a coffee to help keep TsuCwico maintained and improving.",
          "Support is voluntary and unlocks nothing: every feature stays free for everyone.",
          "Support channels are published only at tsumind.com.",
        ],
        primary: "Open the support page",
        close: "Close",
      };
}
