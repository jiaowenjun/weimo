import type { HTMLAttributes, MouseEvent, ReactNode } from "react";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { TagTree } from "@/features/workspace/tags/components/tag-tree";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";

const { useTagTreeQueryMock, mutateAsyncMock, toastSuccessMock } = vi.hoisted(() => ({
  useTagTreeQueryMock: vi.fn(),
  mutateAsyncMock: vi.fn(),
  toastSuccessMock: vi.fn(),
}));

vi.mock("framer-motion", () => ({
  AnimatePresence: ({ children }: { children: ReactNode }) => <>{children}</>,
  m: {
    div: ({ children, ...props }: HTMLAttributes<HTMLDivElement>) => (
      <div {...props}>{children}</div>
    ),
    span: ({ children, ...props }: HTMLAttributes<HTMLSpanElement>) => (
      <span {...props}>{children}</span>
    ),
  },
}));

vi.mock("@/features/workspace/tags/query/use-tag-tree-query", () => ({
  useTagTreeQuery: () => useTagTreeQueryMock(),
}));

vi.mock("@/features/workspace/tags/query/use-rename-tag-mutation", () => ({
  useRenameTagMutation: () => ({
    mutateAsync: mutateAsyncMock,
    isPending: false,
  }),
}));

vi.mock("@/features/workspace/tags/components/tag-picker-tree", () => ({
  TagPickerTree: ({ onPickTag }: { onPickTag: (tag: string) => void }) => (
    <div>
      <button type="button" onClick={() => onPickTag("记/新")}>
        mock-tag-item
      </button>
    </div>
  ),
}));

vi.mock("@/shared/ui/dropdown-menu", () => ({
  DropdownMenu: ({ children }: { children: ReactNode }) => <div>{children}</div>,
  DropdownMenuTrigger: ({ children }: { children: ReactNode }) => children,
  DropdownMenuContent: ({ children }: { children: ReactNode }) => <div>{children}</div>,
  DropdownMenuItem: ({
    children,
    onClick,
  }: {
    children: ReactNode;
    onClick?: (event: MouseEvent<HTMLButtonElement>) => void;
  }) => (
    <button type="button" onClick={onClick}>
      {children}
    </button>
  ),
}));

vi.mock("@/shared/ui/responsive-modal-surface", () => ({
  ResponsiveModalSurface: ({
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
      onAction?: () => void;
      type?: "button" | "submit";
    };
    children: ReactNode;
  }) => (
    (open ? (
      <section data-testid="responsive-modal-surface" aria-label={title}>
        {topBarAction ? (
          <button
            type={topBarAction.type ?? "button"}
            form={topBarAction.form}
            disabled={topBarAction.disabled}
            aria-label={topBarAction.ariaLabel}
            onClick={topBarAction.onAction}
          >
            ok
          </button>
        ) : null}
        {children}
      </section>
    ) : null)
  ),
}));

vi.mock("sonner", () => ({
  toast: {
    success: toastSuccessMock,
  },
}));

beforeEach(() => {
  window.localStorage.clear();
  useTagTreeQueryMock.mockReturnValue({
    data: {
      label: "",
      tag: "",
      item_count: 1,
      children: [
        {
          label: "甜",
          tag: "甜",
          item_count: 1,
          children: [],
        },
      ],
    },
    isLoading: false,
  });
  mutateAsyncMock.mockReset();
  mutateAsyncMock.mockResolvedValue("记/新");
  toastSuccessMock.mockReset();
  useWorkspaceFilterStore.setState({
    selectedTag: "",
    searchDraft: "",
    dateMode: "day",
    dateValue: "",
  });
});

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("TagTree", () => {
  it("opens a centered rename dialog with the existing tag prefilled", () => {
    render(<TagTree />);

    fireEvent.click(screen.getByRole("button", { name: "编辑名称" }));

    expect(screen.getByTestId("responsive-modal-surface")).toHaveAttribute(
      "aria-label",
      "修改标签 #甜",
    );
    expect(screen.getByText("当前标签")).toBeInTheDocument();
    expect(screen.getByText("#甜")).toBeInTheDocument();
    expect(screen.getByLabelText("标签名称")).toHaveValue("甜");
  });

  it("fills the draft from the shared tag picker instead of submitting immediately", () => {
    render(<TagTree />);

    fireEvent.click(screen.getByRole("button", { name: "编辑名称" }));
    fireEvent.click(screen.getByRole("button", { name: "mock-tag-item" }));

    expect(screen.getByLabelText("标签名称")).toHaveValue("记/新");
    expect(mutateAsyncMock).not.toHaveBeenCalled();
  });

  it("submits the trimmed tag name and closes the overlay on success", async () => {
    render(<TagTree />);

    fireEvent.click(screen.getByRole("button", { name: "编辑名称" }));
    fireEvent.change(screen.getByLabelText("标签名称"), {
      target: { value: "  记/整理  " },
    });
    fireEvent.click(screen.getByRole("button", { name: "确认修改标签" }));

    await waitFor(() =>
      expect(mutateAsyncMock).toHaveBeenCalledWith({
        oldTag: "甜",
        newTag: "记/整理",
      }),
    );
    await waitFor(() =>
      expect(screen.queryByTestId("responsive-modal-surface")).not.toBeInTheDocument(),
    );
    expect(toastSuccessMock).toHaveBeenCalledWith("标签名称已更新");
  });

  it("shows an inline error when the rename request fails", async () => {
    mutateAsyncMock.mockRejectedValueOnce(new Error("服务器忙"));

    render(<TagTree />);

    fireEvent.click(screen.getByRole("button", { name: "编辑名称" }));
    fireEvent.change(screen.getByLabelText("标签名称"), {
      target: { value: "记/失败" },
    });
    fireEvent.click(screen.getByRole("button", { name: "确认修改标签" }));

    expect(await screen.findByText("服务器忙")).toBeInTheDocument();
    expect(screen.getByTestId("responsive-modal-surface")).toBeInTheDocument();
  });
});
