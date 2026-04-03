import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { TagPickerContent } from "@/features/workspace/tags/components/tag-picker-content";

vi.mock("@/features/workspace/tags/components/tag-picker-options", () => ({
  TagPickerOptions: ({ onPickTag }: { onPickTag: (tag: string) => void }) => (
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

describe("TagPickerContent", () => {
  it("fills the input instead of submitting when clicking an option", () => {
    const onSubmit = vi.fn();
    const onDraftChange = vi.fn();

    render(
      <TagPickerContent
        draft=""
        excludeTags={[]}
        placeholder="输入标签名称"
        inputAriaLabel="标签名称"
        onDraftChange={onDraftChange}
        onSubmit={onSubmit}
      />,
    );

    fireEvent.click(screen.getByText("mock-tag-item"));

    expect(onDraftChange).toHaveBeenCalledWith("已有标签");
    expect(onSubmit).not.toHaveBeenCalled();
  });

  it("submits a trimmed tag when pressing Enter", () => {
    const onSubmit = vi.fn();

    render(
      <TagPickerContent
        draft="  工作/整理  "
        excludeTags={[]}
        placeholder="输入标签名称"
        inputAriaLabel="标签名称"
        onDraftChange={() => undefined}
        onSubmit={onSubmit}
      />,
    );

    fireEvent.keyDown(screen.getByLabelText("标签名称"), { key: "Enter" });

    expect(onSubmit).toHaveBeenCalledWith("工作/整理");
  });

  it("shows error text instead of helper text", () => {
    render(
      <TagPickerContent
        draft="工作"
        excludeTags={[]}
        placeholder="输入标签名称"
        inputAriaLabel="标签名称"
        error="重命名失败"
        helperText="支持使用 / 创建多级标签。"
        onDraftChange={() => undefined}
        onSubmit={() => undefined}
      />,
    );

    expect(screen.getByText("重命名失败")).toBeInTheDocument();
    expect(screen.queryByText("支持使用 / 创建多级标签。")).not.toBeInTheDocument();
  });
});
