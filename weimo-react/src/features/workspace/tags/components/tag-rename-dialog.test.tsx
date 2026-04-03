import type { ReactNode } from "react";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { TagRenameDialog } from "@/features/workspace/tags/components/tag-rename-dialog";

vi.mock("@/features/workspace/tags/components/tag-picker-tree", () => ({
  TagPickerTree: () => <div data-testid="mock-tag-picker-tree" />,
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

describe("TagRenameDialog", () => {
  it("submits the trimmed draft through the top-bar form action", () => {
    const onSubmit = vi.fn();

    render(
      <TagRenameDialog
        open
        oldTag="工作"
        draft="  归档/整理  "
        error=""
        saving={false}
        saveDisabled={false}
        onOpenChange={() => undefined}
        onDraftChange={() => undefined}
        onSubmit={onSubmit}
      />,
    );

    expect(screen.getByRole("region", { name: "修改标签 #工作" })).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "确认修改标签" }));

    expect(onSubmit).toHaveBeenCalledWith("归档/整理");
  });

  it("disables the top-bar submit action when saving is not allowed", () => {
    render(
      <TagRenameDialog
        open
        oldTag="工作"
        draft="工作"
        error=""
        saving={false}
        saveDisabled
        onOpenChange={() => undefined}
        onDraftChange={() => undefined}
        onSubmit={() => undefined}
      />,
    );

    expect(screen.getByRole("button", { name: "确认修改标签" })).toBeDisabled();
  });
});
