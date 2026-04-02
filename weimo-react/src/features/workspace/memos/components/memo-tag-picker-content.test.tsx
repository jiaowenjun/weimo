import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoTagPickerContent } from "@/features/workspace/memos/components/memo-tag-picker-content";

vi.mock("@/features/workspace/tags/components/tag-picker-tree", () => ({
  TagPickerTree: () => <div>mock-tag-picker-tree</div>,
}));

afterEach(() => {
  cleanup();
});

describe("MemoTagPickerContent", () => {
  it("uses a shared flex scroll region", () => {
    render(
      <MemoTagPickerContent
        newTagInput=""
        excludeTags={[]}
        viewMode="list"
        onNewTagInputChange={() => undefined}
        onPickTag={() => undefined}
        onViewModeChange={() => undefined}
      />,
    );

    const region = screen.getByTestId("memo-tag-picker-scroll-region");

    expect(region).toHaveClass("min-h-0");
    expect(region).toHaveClass("flex-1");
    expect(region).toHaveClass("overflow-y-auto");
    expect(region).toHaveClass("scrollbar-subtle");
  });

  it("submits a trimmed tag when pressing Enter", () => {
    const onPickTag = vi.fn();

    render(
      <MemoTagPickerContent
        newTagInput="  新标签  "
        excludeTags={[]}
        viewMode="list"
        onNewTagInputChange={() => undefined}
        onPickTag={onPickTag}
        onViewModeChange={() => undefined}
      />,
    );

    fireEvent.keyDown(screen.getByLabelText("新标签名称"), {
      key: "Enter",
    });

    expect(onPickTag).toHaveBeenCalledWith("新标签");
  });

  it("switches tag picker view through the shared segmented control", () => {
    const onViewModeChange = vi.fn();

    render(
      <MemoTagPickerContent
        newTagInput=""
        excludeTags={[]}
        viewMode="list"
        onNewTagInputChange={() => undefined}
        onPickTag={() => undefined}
        onViewModeChange={onViewModeChange}
      />,
    );

    fireEvent.click(screen.getByLabelText("树形视图"));

    expect(onViewModeChange).toHaveBeenCalledWith("tree");
  });
});
