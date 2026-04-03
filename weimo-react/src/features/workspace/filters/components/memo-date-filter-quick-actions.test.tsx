import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { MemoDateFilterQuickActions } from "@/features/workspace/filters/components/memo-date-filter-quick-actions";

describe("MemoDateFilterQuickActions", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date("2026-04-03T09:00:00"));
  });

  afterEach(() => {
    cleanup();
    vi.useRealTimers();
  });

  it("shows the matching quick action as selected for the active filter", () => {
    render(
      <MemoDateFilterQuickActions
        dateMode="month"
        dateValue="2026-04"
        onDateModeChange={() => undefined}
        onDateValueChange={() => undefined}
      />,
    );

    expect(screen.getByRole("button", { name: "今天" })).toHaveAttribute("aria-pressed", "false");

    const currentMonthButton = screen.getByRole("button", { name: "本月" });
    expect(currentMonthButton).toHaveAttribute("aria-pressed", "true");
    expect(currentMonthButton).toHaveClass("bg-background", "text-foreground");

    expect(screen.getByRole("button", { name: "今年" })).toHaveAttribute("aria-pressed", "false");
  });

  it("applies the preset mode and value when a quick action is clicked", () => {
    const onDateModeChange = vi.fn();
    const onDateValueChange = vi.fn();

    render(
      <MemoDateFilterQuickActions
        dateMode="day"
        dateValue=""
        onDateModeChange={onDateModeChange}
        onDateValueChange={onDateValueChange}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "今年" }));

    expect(onDateModeChange).toHaveBeenCalledWith("year");
    expect(onDateValueChange).toHaveBeenCalledWith("2026");
  });
});
