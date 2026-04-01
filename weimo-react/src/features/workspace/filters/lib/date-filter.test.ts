import { describe, expect, it } from "vitest";

import {
  adaptMemoDateInputValue,
  buildMemoDateFilter,
  formatLocalDateInputValue,
  formatLocalMonthInputValue,
  formatLocalYearInputValue,
  formatMemoDateFilterLabel,
  getMemoDateFilterDay,
} from "@/features/workspace/filters/lib/date-filter";

describe("date-filter", () => {
  it("builds valid day, month and year filters", () => {
    expect(buildMemoDateFilter("day", "2026-03-31")).toEqual({
      kind: "day",
      year: 2026,
      month: 3,
      day: 31,
    });
    expect(buildMemoDateFilter("month", "2026-03")).toEqual({
      kind: "month",
      year: 2026,
      month: 3,
    });
    expect(buildMemoDateFilter("year", "2026")).toEqual({
      kind: "year",
      year: 2026,
    });
  });

  it("rejects invalid day and month inputs", () => {
    expect(buildMemoDateFilter("day", "2026-02-30")).toBeUndefined();
    expect(buildMemoDateFilter("day", "not-a-date")).toBeUndefined();
    expect(buildMemoDateFilter("month", "2026-13")).toBeUndefined();
    expect(buildMemoDateFilter("year", "26")).toBeUndefined();
  });

  it("formats labels and heatmap day correctly", () => {
    const filter = buildMemoDateFilter("day", "2026-03-09");

    expect(formatMemoDateFilterLabel(filter)).toBe("日期 2026年3月9日");
    expect(getMemoDateFilterDay(filter)).toBe("2026-03-09");
  });

  it("adapts input values across modes", () => {
    expect(adaptMemoDateInputValue("2026-03-31", "month")).toBe("2026-03");
    expect(adaptMemoDateInputValue("2026-03-31", "year")).toBe("2026");
    expect(adaptMemoDateInputValue("2026-03", "day")).toBe("");
    expect(adaptMemoDateInputValue("", "year")).toBe("");
  });

  it("formats local input values from a Date instance", () => {
    const date = new Date("2026-03-31T08:09:10.000Z");

    expect(formatLocalDateInputValue(date)).toBe("2026-03-31");
    expect(formatLocalMonthInputValue(date)).toBe("2026-03");
    expect(formatLocalYearInputValue(date)).toBe("2026");
  });
});
