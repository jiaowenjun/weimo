import type { ReactNode } from "react";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import {
  TagPickerDialog,
  resolveTagPickerDialogCopy,
} from "@/features/workspace/tags/components/tag-picker-dialog";

vi.mock("@/features/workspace/tags/components/tag-picker-options", () => ({
  TagPickerOptions: ({ onPickTag }: { onPickTag: (tag: string) => void }) => (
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

describe("resolveTagPickerDialogCopy", () => {
  it("derives add, replace, and rename copy", () => {
    expect(resolveTagPickerDialogCopy("add")).toMatchObject({
      title: "添加新标签",
      placeholder: "输入新标签",
      inputAriaLabel: "新标签名称",
      confirmAriaLabel: "确认添加标签",
    });
    expect(resolveTagPickerDialogCopy("replace", "工作")).toMatchObject({
      title: "替换标签 #工作",
      confirmAriaLabel: "确认替换标签",
    });
    expect(resolveTagPickerDialogCopy("rename", "项目/重构")).toMatchObject({
      title: "修改标签 #项目/重构",
      placeholder: "输入标签名称",
      inputAriaLabel: "标签名称",
      confirmAriaLabel: "确认修改标签",
    });
  });
});

describe("TagPickerDialog", () => {
  it("submits the trimmed draft through the shared top-bar form action", () => {
    const onSubmit = vi.fn();

    render(
      <TagPickerDialog
        open
        variant="replace"
        targetTag="工作"
        draft="  归档/整理  "
        excludeTags={[]}
        onOpenChange={() => undefined}
        onDraftChange={() => undefined}
        onSubmit={onSubmit}
      />,
    );

    expect(screen.getByRole("region", { name: "替换标签 #工作" })).toBeInTheDocument();
    expect(screen.getByLabelText("新标签名称")).toHaveAttribute(
      "placeholder",
      "输入新标签",
    );

    fireEvent.click(screen.getByRole("button", { name: "确认替换标签" }));

    expect(onSubmit).toHaveBeenCalledWith("归档/整理");
  });

  it("disables submit and uses rename copy when the draft is blank", () => {
    render(
      <TagPickerDialog
        open
        variant="rename"
        targetTag="工作"
        draft="   "
        excludeTags={["工作"]}
        onOpenChange={() => undefined}
        onDraftChange={() => undefined}
        onSubmit={() => undefined}
      />,
    );

    expect(screen.getByRole("region", { name: "修改标签 #工作" })).toBeInTheDocument();
    expect(screen.getByLabelText("标签名称")).toHaveAttribute(
      "placeholder",
      "输入标签名称",
    );
    expect(screen.getByRole("button", { name: "确认修改标签" })).toBeDisabled();
  });
});
