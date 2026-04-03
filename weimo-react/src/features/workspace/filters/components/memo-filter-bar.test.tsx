import type { ReactNode } from "react";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { MemoFilterBar } from "@/features/workspace/filters/components/memo-filter-bar";

vi.mock("@/shared/ui/responsive-dialog", () => ({
  ResponsiveDialog: ({
    open,
    title,
    topBarAction,
    children,
  }: {
    open: boolean;
    title: string;
    topBarAction?: {
      ariaLabel: string;
      onAction?: () => void;
    };
    children: ReactNode;
  }) =>
    open ? (
      <section aria-label={title}>
        {topBarAction ? (
          <button type="button" aria-label={topBarAction.ariaLabel} onClick={topBarAction.onAction}>
            ok
          </button>
        ) : null}
        {children}
      </section>
    ) : null,
}));

beforeEach(() => {
  vi.spyOn(window, "requestAnimationFrame").mockImplementation((callback: FrameRequestCallback) => {
    callback(0);
    return 1;
  });
  vi.spyOn(window, "cancelAnimationFrame").mockImplementation(() => undefined);
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe("MemoFilterBar", () => {
  it("opens the filter dialog, focuses the search field, and closes through the top-bar action", async () => {
    render(
      <MemoFilterBar
        searchValue="已有搜索"
        dateLabel=""
        dateMode="day"
        dateValue=""
        showSidebarToggle
        hasComposerDraft={false}
        onSearchChange={() => undefined}
        onClearSearch={() => undefined}
        onDateModeChange={() => undefined}
        onDateValueChange={() => undefined}
        onClearDateFilter={() => undefined}
        onOpenSidebar={() => undefined}
        onOpenComposer={() => undefined}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "搜索与筛选" }));

    const dialog = await screen.findByRole("region", { name: "搜索与筛选" });
    expect(dialog).toBeInTheDocument();

    await waitFor(() =>
      expect(screen.getByRole("textbox", { name: "搜索笔记" })).toHaveFocus(),
    );

    fireEvent.click(screen.getByRole("button", { name: "完成筛选" }));

    await waitFor(() =>
      expect(
        screen.queryByRole("region", { name: "搜索与筛选" }),
      ).not.toBeInTheDocument(),
    );
  });
});
