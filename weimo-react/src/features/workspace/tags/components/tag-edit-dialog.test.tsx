import type { ReactNode } from "react";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { TagEditDialog } from "@/features/workspace/tags/components/tag-edit-dialog";

vi.mock("@/features/workspace/tags/components/tag-picker-tree", () => ({
  TagPickerTree: ({ onPickTag }: { onPickTag: (tag: string) => void }) => (
    <div>
      <button type="button" onClick={() => onPickTag("已有标签")}>
        mock-tag-item
      </button>
    </div>
  ),
}));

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
      disabled?: boolean;
      form?: string;
      type?: "button" | "submit";
    };
    children: ReactNode;
  }) =>
    open ? (
      <section aria-label={title}>
        {topBarAction ? (
          <button
            type={topBarAction.type ?? "button"}
            form={topBarAction.form}
            disabled={topBarAction.disabled}
            aria-label={topBarAction.ariaLabel}
          >
            ok
          </button>
        ) : null}
        {children}
      </section>
    ) : null,
}));

afterEach(() => {
  cleanup();
});

describe("TagEditDialog", () => {
  it("submits the trimmed draft through the shared top-bar form action", () => {
    const onSubmit = vi.fn();

    render(
      <TagEditDialog
        open
        title="添加新标签"
        draft="  归档/整理  "
        excludeTags={[]}
        placeholder="输入标签名称"
        inputAriaLabel="标签名称"
        confirmAriaLabel="确认添加标签"
        scrollRegionTestId="memo-tag-picker-scroll-region"
        onOpenChange={() => undefined}
        onDraftChange={() => undefined}
        onSubmit={onSubmit}
      />,
    );

    expect(screen.getByRole("region", { name: "添加新标签" })).toBeInTheDocument();
    expect(
      screen.getByTestId("memo-tag-picker-scroll-region"),
    ).toHaveClass("overflow-y-auto");

    fireEvent.click(screen.getByRole("button", { name: "确认添加标签" }));

    expect(onSubmit).toHaveBeenCalledWith("归档/整理");
  });

  it("disables the shared top-bar action when the draft is blank", () => {
    render(
      <TagEditDialog
        open
        title="添加新标签"
        draft="   "
        excludeTags={[]}
        placeholder="输入标签名称"
        inputAriaLabel="标签名称"
        confirmAriaLabel="确认添加标签"
        onOpenChange={() => undefined}
        onDraftChange={() => undefined}
        onSubmit={() => undefined}
      />,
    );

    expect(screen.getByRole("button", { name: "确认添加标签" })).toBeDisabled();
  });
});
