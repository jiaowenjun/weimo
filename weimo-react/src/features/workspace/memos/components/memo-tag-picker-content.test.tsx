import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoTagPickerContent } from "@/features/workspace/memos/components/memo-tag-picker-content";

vi.mock("@/features/workspace/tags/components/tag-picker-tree", () => ({
  TagPickerTree: ({ onPickTag }: { onPickTag: (tag: string) => void }) => (
    <div>
      <button type="button" onClick={() => onPickTag("已有标签")}>
        mock-tag-item
      </button>
    </div>
  ),
}));

afterEach(() => {
  cleanup();
});

describe("MemoTagPickerContent", () => {
  it("uses a shared flex scroll region", () => {
    render(
      <MemoTagPickerContent
        title="选择标签"
        newTagInput=""
        excludeTags={[]}
        onNewTagInputChange={() => undefined}
        onPickTag={() => undefined}
        onCancel={() => undefined}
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
        title="选择标签"
        newTagInput="  新标签  "
        excludeTags={[]}
        onNewTagInputChange={() => undefined}
        onPickTag={onPickTag}
        onCancel={() => undefined}
      />,
    );

    fireEvent.keyDown(screen.getByLabelText("新标签名称"), {
      key: "Enter",
    });

    expect(onPickTag).toHaveBeenCalledWith("新标签");
  });

  it("submits a trimmed tag when clicking the confirm button on desktop", () => {
    const onPickTag = vi.fn();

    render(
      <MemoTagPickerContent
        title="选择标签"
        newTagInput="  确认标签  "
        excludeTags={[]}
        onNewTagInputChange={() => undefined}
        onPickTag={onPickTag}
        onCancel={() => undefined}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "确认添加标签" }));

    expect(onPickTag).toHaveBeenCalledWith("确认标签");
  });

  it("disables the confirm button when input is empty or whitespace on desktop", () => {
    render(
      <MemoTagPickerContent
        title="选择标签"
        newTagInput="   "
        excludeTags={[]}
        onNewTagInputChange={() => undefined}
        onPickTag={() => undefined}
        onCancel={() => undefined}
      />,
    );

    expect(screen.getByRole("button", { name: "确认添加标签" })).toBeDisabled();
  });

  it("fills the input instead of submitting when clicking a tag list item", () => {
    const onPickTag = vi.fn();
    const onNewTagInputChange = vi.fn();

    render(
      <MemoTagPickerContent
        title="选择标签"
        newTagInput=""
        excludeTags={[]}
        onNewTagInputChange={onNewTagInputChange}
        onPickTag={onPickTag}
        onCancel={() => undefined}
      />,
    );

    fireEvent.click(screen.getByText("mock-tag-item"));

    expect(onNewTagInputChange).toHaveBeenCalledWith("已有标签");
    expect(onPickTag).not.toHaveBeenCalled();
  });

  it("invokes onCancel when clicking the cancel button on desktop", () => {
    const onCancel = vi.fn();

    render(
      <MemoTagPickerContent
        title="选择标签"
        newTagInput=""
        excludeTags={[]}
        onNewTagInputChange={() => undefined}
        onPickTag={() => undefined}
        onCancel={onCancel}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "取消" }));

    expect(onCancel).toHaveBeenCalledTimes(1);
  });

  it("hides the inline header, cancel, and confirm buttons in modal presentation", () => {
    render(
      <MemoTagPickerContent
        presentation="modal"
        title="选择标签"
        newTagInput="触控标签"
        excludeTags={[]}
        onNewTagInputChange={() => undefined}
        onPickTag={() => undefined}
        onCancel={() => undefined}
      />,
    );

    expect(screen.queryByText("选择标签")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "取消" })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "确认添加标签" })).not.toBeInTheDocument();
  });

  it("renders the title prop in the header", () => {
    render(
      <MemoTagPickerContent
        title={
          <>
            修改旧标签 <span className="italic">#工作/子</span>
          </>
        }
        newTagInput=""
        excludeTags={[]}
        onNewTagInputChange={() => undefined}
        onPickTag={() => undefined}
        onCancel={() => undefined}
      />,
    );

    expect(screen.getByText("#工作/子")).toBeInTheDocument();
  });
});
