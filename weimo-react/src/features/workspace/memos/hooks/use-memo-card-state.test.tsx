import { act, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { useMemoCardState } from "@/features/workspace/memos/hooks/use-memo-card-state";
import type { Memo } from "@/features/workspace/model/workspace.types";

const updateMutateAsync = vi.fn();
const deleteMutateAsync = vi.fn();
const setSelectedTag = vi.fn();
const toastSuccess = vi.fn();
const toastError = vi.fn();

vi.mock("sonner", () => ({
  toast: {
    success: (...args: unknown[]) => toastSuccess(...args),
    error: (...args: unknown[]) => toastError(...args),
  },
}));

vi.mock("@/features/workspace/memos/query/use-memo-mutations", () => ({
  useUpdateMemoMutation: () => ({
    isPending: false,
    mutateAsync: updateMutateAsync,
  }),
  useDeleteMemoMutation: () => ({
    isPending: false,
    mutateAsync: deleteMutateAsync,
  }),
}));

vi.mock("@/features/workspace/store/filter.store", () => ({
  useWorkspaceFilterStore: (
    selector: (state: { setSelectedTag: typeof setSelectedTag }) => unknown,
  ) => selector({ setSelectedTag }),
}));

const memo: Memo = {
  id: 7,
  content: "初始内容",
  tags: ["项目/重构"],
  createdAt: "2026-04-01T10:00:00.000Z",
  updatedAt: "2026-04-01T10:00:00.000Z",
};

beforeEach(() => {
  updateMutateAsync.mockReset();
  deleteMutateAsync.mockReset();
  setSelectedTag.mockReset();
  toastSuccess.mockReset();
  toastError.mockReset();
});

describe("useMemoCardState", () => {
  it("uses embedded edit on desktop card double click and dialog edit for action menu", () => {
    const { result } = renderHook(() =>
      useMemoCardState({
        memo,
        isCompactWorkspace: false,
        prefersTouchSurface: false,
      }),
    );

    expect(result.current.useOverlayEditor).toBe(false);

    act(() => {
      result.current.handleOpenEdit();
    });

    expect(result.current.editOpen).toBe(true);
    expect(result.current.useOverlayEditor).toBe(false);

    act(() => {
      result.current.handleCloseEdit();
      result.current.handleOpenEditDialog();
    });

    expect(result.current.editOpen).toBe(true);
    expect(result.current.useOverlayEditor).toBe(true);
  });

  it("saves the edited draft and tag draft through the memo mutation", async () => {
    updateMutateAsync.mockResolvedValue(undefined);

    const { result } = renderHook(() =>
      useMemoCardState({
        memo,
        isCompactWorkspace: false,
        prefersTouchSurface: false,
      }),
    );

    act(() => {
      result.current.handleOpenEdit();
      result.current.handleAddTag("项目/缓存");
      result.current.setEditDraft("更新后的草稿");
    });

    await act(async () => {
      await result.current.handleSave("  更新后的草稿  ");
    });

    expect(updateMutateAsync).toHaveBeenCalledWith({
      content: "更新后的草稿",
      tags: ["项目/重构", "项目/缓存"],
    });
    expect(result.current.editOpen).toBe(false);
    expect(result.current.currentTags).toEqual(["项目/重构"]);
    expect(toastSuccess).toHaveBeenCalledWith("已保存");
  });

  it("deletes the current memo and closes the delete dialog", async () => {
    deleteMutateAsync.mockResolvedValue(undefined);

    const { result } = renderHook(() =>
      useMemoCardState({
        memo,
        isCompactWorkspace: true,
        prefersTouchSurface: false,
      }),
    );

    act(() => {
      result.current.setDeleteOpen(true);
    });

    expect(result.current.useOverlayEditor).toBe(true);

    await act(async () => {
      await result.current.handleDelete();
    });

    await waitFor(() => {
      expect(deleteMutateAsync).toHaveBeenCalledWith();
    });
    expect(result.current.deleteOpen).toBe(false);
    expect(toastSuccess).toHaveBeenCalledWith("已删除");
  });
});
