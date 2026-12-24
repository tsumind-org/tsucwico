// The one pending "leave the app" request (PRODUCT_POLICY 3.9). No React and
// no IPC here, so `npm test` can pin the rule: nothing opens until the user
// confirms, and a confirmation opens exactly once.

export type Destination = "home" | "product" | "download";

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

const DESTINATION = { home: "trang chủ", product: "trang sản phẩm", download: "trang tải về" };

export function confirmText(request: ExternalRequest) {
  const what = DESTINATION[request.destination];
  const host = new URL(request.url).host;
  return {
    title: `Mở ${what} trên ${host}?`,
    body: "TsuCwico sẽ mở trình duyệt của bạn tới địa chỉ dưới đây. Bạn có thể quay lại TsuCwico bất cứ lúc nào.",
    primary: `Mở ${what}`,
    cancel: "Huỷ",
  };
}

// The updater's own error text without the addresses in it: users never see a
// GitHub URL (PRODUCT_POLICY 3.10).
export function withoutUrls(message: string) {
  return message.replace(/\s*(?:for url\s*)?\(?https?:\/\/[^\s)]+\)?/gi, "");
}
