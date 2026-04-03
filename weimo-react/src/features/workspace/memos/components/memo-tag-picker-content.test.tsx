import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoTagPickerContent } from "@/features/workspace/memos/components/memo-tag-picker-content";

const mockUseDeviceCapabilities = vi.fn();

vi.mock("@/shared/hooks/use-device-capabilities", () => ({
  useDeviceCapabilities: () => mockUseDeviceCapabilities(),
}));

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
  vi.clearAllMocks();
});

describe("MemoTagPickerContent", () => {
  it("uses a shared flex scroll region", () => {
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: false,
    });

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
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: false,
    });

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
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: false,
    });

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
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: false,
    });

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
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: false,
    });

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
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: false,
    });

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

  it("hides the inline cancel and confirm buttons on touch surfaces", () => {
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: true,
    });

    render(
      <MemoTagPickerContent
        title="选择标签"
        newTagInput="触控标签"
        excludeTags={[]}
        onNewTagInputChange={() => undefined}
        onPickTag={() => undefined}
        onCancel={() => undefined}
      />,
    );

    expect(screen.queryByRole("button", { name: "取消" })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "确认添加标签" })).not.toBeInTheDocument();
  });

  it("renders the title prop in the header", () => {
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: false,
    });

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
