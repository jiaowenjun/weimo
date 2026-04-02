import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { buildHeatmapDays, buildHeatmapMonthLabels } from "@/features/workspace/stats/lib/heatmap";

describe("heatmap helpers", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("keeps month labels anchored to the correct generated columns", () => {
    vi.setSystemTime(new Date(2026, 3, 2, 12, 0, 0));

    const cells = buildHeatmapDays([]);

    expect(buildHeatmapMonthLabels(cells)).toEqual([
      { name: "2月", columnIndex: 3 },
      { name: "3月", columnIndex: 7 },
      { name: "4月", columnIndex: 12 },
    ]);
  });

  it("derives month labels directly from heatmap date strings", () => {
    const labels = buildHeatmapMonthLabels([
      { date: "2026-03-30", count: 0 },
      { date: "2026-03-31", count: 0 },
      { date: "2026-04-01", count: 0 },
      { date: "2026-04-02", count: 0 },
      { date: "2026-04-03", count: 0 },
      { date: "2026-04-04", count: 0 },
      { date: "2026-04-05", count: 0 },
    ]);

    expect(labels).toEqual([{ name: "4月", columnIndex: 0 }]);
  });
});
