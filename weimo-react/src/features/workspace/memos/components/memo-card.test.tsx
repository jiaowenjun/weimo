import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { MemoCard } from "@/features/workspace/memos/components/memo-card";
import type { Memo } from "@/features/workspace/model/workspace.types";

const useMemoCardStateMock = vi.fn();
const overlayCalls: Record<string, unknown>[] = [];

vi.mock("@/features/workspace/memos/hooks/use-memo-card-state", () => ({
  useMemoCardState: (args: unknown) => useMemoCardStateMock(args),
}));

vi.mock("@/features/workspace/memos/components/memo-card-display", () => ({
  MemoCardDisplay: ({
    menuItems,
  }: {
    menuItems: Array<{ key: string; label: string; onSelect: () => void }>;
  }) => (
    <div>
      {menuItems.map((item) => (
        <button
          key={item.key}
          type="button"
          onClick={item.onSelect}
        >
          {item.label}
        </button>
      ))}
    </div>
  ),
}));

vi.mock("@/features/workspace/memos/components/memo-note-editor-overlay", () => ({
  MemoNoteEditorOverlay: (props: Record<string, unknown>) => {
    overlayCalls.push(props);
    return <div>memo-note-editor-overlay:{String(props.open)}:{String(props.variant)}</div>;
  },
}));

vi.mock("@/features/workspace/memos/components/memo-delete-dialog", () => ({
  MemoDeleteDialog: ({ open }: { open: boolean }) => (
    <div>memo-delete-dialog:{String(open)}</div>
  ),
}));

const memo: Memo = {
  id: 1,
  content: "正文",
  tags: ["工作"],
  createdAt: "2026-04-01T10:00:00.000Z",
  updatedAt: "2026-04-01T10:00:00.000Z",
};

describe("MemoCard", () => {
  it("routes edit through the shared note editor overlay", () => {
    const handleOpenEdit = vi.fn();

    useMemoCardStateMock.mockReturnValue({
      timestamp: "2026-04-01",
      editOpen: true,
      currentDraft: "更新中的正文",
      currentTags: ["工作", "项目/重构"],
      deleteOpen: false,
      saving: true,
      deleting: false,
      editorRef: { current: null },
      setSelectedTag: vi.fn(),
      setDeleteOpen: vi.fn(),
      setEditDraft: vi.fn(),
      handleOpenEdit,
      handleCloseEdit: vi.fn(),
      handleOverlayEditorOpenChange: vi.fn(),
      handleAddTag: vi.fn(),
      handleReplaceTag: vi.fn(),
      handleSave: vi.fn(),
      handleSaveFromEditor: vi.fn(),
      handleDelete: vi.fn(),
    });

    render(<MemoCard memo={memo} />);

    fireEvent.click(screen.getByRole("button", { name: "编辑" }));

    expect(handleOpenEdit).toHaveBeenCalledTimes(1);
    expect(screen.getByText("memo-note-editor-overlay:true:edit")).toBeInTheDocument();
    expect(overlayCalls).toHaveLength(1);
    expect(overlayCalls[0]).toMatchObject({
      variant: "edit",
      open: true,
      initialContent: "更新中的正文",
      tags: ["工作", "项目/重构"],
      saving: true,
    });
  });
});
