// Màn "Tổng quan" (DESIGN_SYSTEM 5.1, màn đầu tiên): một câu trạng thái nói thật.
// Thuần, để `npm test` ghim quy tắc mà không cần trình duyệt.

export type OverviewState =
  | { kind: "never" }
  | { kind: "scanning" }
  | { kind: "scanned"; total: number; safe: number; reclaimableBytes: number };

interface ReportLike {
  items: { safety: string }[];
  stats: { reclaimableBytes: number };
}

export function overviewState(scanning: boolean, report: ReportLike | null): OverviewState {
  if (scanning) return { kind: "scanning" };
  if (!report) return { kind: "never" };
  return {
    kind: "scanned",
    total: report.items.length,
    safe: report.items.filter((item) => item.safety === "safe").length,
    reclaimableBytes: report.stats.reclaimableBytes,
  };
}

/** Thư mục, khoá registry mà kế hoạch sẽ xoá thêm khi chọn "xoá tận gốc tàn dư". */
export function deepCleanTargets(
  steps: { kind: string; [key: string]: unknown }[],
): { files: string[]; registry: string[] } {
  const files: string[] = [];
  const registry: string[] = [];
  const strings = (value: unknown): string[] =>
    Array.isArray(value) ? value.filter((v): v is string => typeof v === "string") : [];
  for (const step of steps) {
    if (step.kind === "deepCleanFiles") files.push(...strings(step.paths));
    if (step.kind === "deepCleanRegistry") registry.push(...strings(step.keys), ...strings(step.values));
  }
  return { files, registry };
}
