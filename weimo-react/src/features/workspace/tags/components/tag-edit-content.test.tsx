import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { TagEditContent } from "@/features/workspace/tags/components/tag-edit-content";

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

describe("TagEditContent", () => {
  it("fills the input instead of submitting when clicking a tag list item", () => {
    const onSubmit = vi.fn();
    const onDraftChange = vi.fn();

    render(
      <TagEditContent
        title="修改标签"
        draft=""
        excludeTags={[]}
        placeholder="输入标签名称"
        inputAriaLabel="标签名称"
        confirmAriaLabel="确认修改标签"
        onDraftChange={onDraftChange}
        onSubmit={onSubmit}
        onCancel={() => undefined}
      />,
    );

    fireEvent.click(screen.getByText("mock-tag-item"));

    expect(onDraftChange).toHaveBeenCalledWith("已有标签");
    expect(onSubmit).not.toHaveBeenCalled();
  });

  it("submits a trimmed tag when pressing Enter", () => {
    const onSubmit = vi.fn();

    render(
      <TagEditContent
        title="修改标签"
        draft="  工作/整理  "
        excludeTags={[]}
        placeholder="输入标签名称"
        inputAriaLabel="标签名称"
        confirmAriaLabel="确认修改标签"
        onDraftChange={() => undefined}
        onSubmit={onSubmit}
        onCancel={() => undefined}
      />,
    );

    fireEvent.keyDown(screen.getByLabelText("标签名称"), {
      key: "Enter",
    });

    expect(onSubmit).toHaveBeenCalledWith("工作/整理");
  });

  it("disables confirm when submitDisabled is true", () => {
    render(
      <TagEditContent
        title="修改标签"
        draft="工作"
        excludeTags={[]}
        placeholder="输入标签名称"
        inputAriaLabel="标签名称"
        confirmAriaLabel="确认修改标签"
        submitDisabled
        onDraftChange={() => undefined}
        onSubmit={() => undefined}
        onCancel={() => undefined}
      />,
    );

    expect(screen.getByRole("button", { name: "确认修改标签" })).toBeDisabled();
  });

  it("shows error text instead of helper text", () => {
    render(
      <TagEditContent
        title="修改标签"
        draft="工作"
        excludeTags={[]}
        placeholder="输入标签名称"
        inputAriaLabel="标签名称"
        confirmAriaLabel="确认修改标签"
        error="重命名失败"
        helperText="支持使用 / 创建多级标签。"
        onDraftChange={() => undefined}
        onSubmit={() => undefined}
        onCancel={() => undefined}
      />,
    );

    expect(screen.getByText("重命名失败")).toBeInTheDocument();
    expect(screen.queryByText("支持使用 / 创建多级标签。")).not.toBeInTheDocument();
  });

  it("supports rendering without the inline header row in modal presentation", () => {
    render(
      <TagEditContent
        presentation="modal"
        title="修改标签"
        draft="工作"
        excludeTags={[]}
        placeholder="输入标签名称"
        inputAriaLabel="标签名称"
        confirmAriaLabel="确认修改标签"
        onDraftChange={() => undefined}
        onSubmit={() => undefined}
        onCancel={() => undefined}
      />,
    );

    expect(screen.queryByText("修改标签")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "取消" })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "确认修改标签" })).not.toBeInTheDocument();
  });
});
