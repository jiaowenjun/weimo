import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoTagPickerContent } from "@/features/workspace/memos/components/memo-tag-picker-content";

vi.mock("@/features/workspace/tags/components/tag-picker-tree", () => ({
  TagPickerTree: () => <div>mock-tag-picker-tree</div>,
}));

afterEach(() => {
  cleanup();
});

describe("MemoTagPickerContent", () => {
  it("uses a native scroll container for the desktop popover", () => {
    render(
      <MemoTagPickerContent
        newTagInput=""
        excludeTags={[]}
        viewMode="list"
        scrollVariant="popover"
        onNewTagInputChange={() => undefined}
        onPickTag={() => undefined}
        onViewModeChange={() => undefined}
      />,
    );

    const region = screen.getByTestId("memo-tag-picker-scroll-region");

    expect(region).toHaveClass("max-h-[min(calc(50dvh-4.5rem),18rem)]");
    expect(region).toHaveClass("overflow-y-auto");
    expect(region).toHaveClass("scrollbar-subtle");
  });

  it("keeps the sheet variant as a flex scroll region", () => {
    render(
      <MemoTagPickerContent
        newTagInput=""
        excludeTags={[]}
        viewMode="list"
        scrollVariant="sheet"
        onNewTagInputChange={() => undefined}
        onPickTag={() => undefined}
        onViewModeChange={() => undefined}
      />,
    );

    const region = screen.getByTestId("memo-tag-picker-scroll-region");

    expect(region).toHaveClass("min-h-0");
    expect(region).toHaveClass("flex-1");
    expect(region).toHaveClass("overflow-y-auto");
  });
});
