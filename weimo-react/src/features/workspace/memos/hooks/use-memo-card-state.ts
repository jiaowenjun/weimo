"use client";

import { useRef } from "react";
import { toast } from "sonner";

import type { MarkdownEditorHandle } from "@/features/editor/components/markdown-editor";
import { formatMemoTimestamp } from "@/features/workspace/memos/lib/memo-format";
import { useMemoCardDraftState } from "@/features/workspace/memos/hooks/use-memo-card-draft-state";
import { useDeleteMemoMutation, useUpdateMemoMutation } from "@/features/workspace/memos/query/use-memo-mutations";
import type { Memo } from "@/features/workspace/model/workspace.types";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { toUserMessage } from "@/infra/utils/error";

interface UseMemoCardStateOptions {
  memo: Memo;
  isCompactWorkspace: boolean;
  prefersTouchSurface: boolean;
}

export function useMemoCardState({
  memo,
  isCompactWorkspace,
  prefersTouchSurface,
}: UseMemoCardStateOptions) {
  const updateMemoMutation = useUpdateMemoMutation(memo);
  const deleteMemoMutation = useDeleteMemoMutation(memo);
  const setSelectedTag = useWorkspaceFilterStore((state) => state.setSelectedTag);
  const editorRef = useRef<MarkdownEditorHandle>(null);
  const draftState = useMemoCardDraftState(memo);
  const timestamp = formatMemoTimestamp(memo.createdAt);
  const useOverlayEditor =
    isCompactWorkspace ||
    prefersTouchSurface ||
    draftState.editPresentation === "overlay";

  function handleOpenEdit() {
    draftState.handleOpenEdit(useOverlayEditor ? "overlay" : "embedded");
  }

  function handleOpenEditDialog() {
    draftState.handleOpenEdit("overlay");
  }

  async function handleSave(markdown: string) {
    try {
      await updateMemoMutation.mutateAsync({
        content: markdown.trim(),
        tags: draftState.currentTags,
      });
      draftState.handleCloseEdit();
      toast.success("已保存");
    } catch (error) {
      toast.error(toUserMessage(error, "保存失败"));
    }
  }

  function handleSaveFromEditor() {
    const markdown = editorRef.current?.getMarkdown();
    if (markdown !== undefined) {
      void handleSave(markdown);
    }
  }

  async function handleDelete() {
    try {
      await deleteMemoMutation.mutateAsync();
      draftState.setDeleteOpen(false);
      toast.success("已删除");
    } catch (error) {
      toast.error(toUserMessage(error, "删除失败"));
    }
  }

  return {
    editorRef,
    timestamp,
    useOverlayEditor,
    editOpen: draftState.editOpen,
    currentDraft: draftState.currentDraft,
    currentTags: draftState.currentTags,
    deleteOpen: draftState.deleteOpen,
    saving: updateMemoMutation.isPending,
    deleting: deleteMemoMutation.isPending,
    setSelectedTag,
    setDeleteOpen: draftState.setDeleteOpen,
    setEditDraft: draftState.setEditDraft,
    handleOpenEdit,
    handleOpenEditDialog,
    handleCloseEdit: draftState.handleCloseEdit,
    handleOverlayEditorOpenChange: draftState.handleOverlayEditorOpenChange,
    handleAddTag: draftState.handleAddTag,
    handleReplaceTag: draftState.handleReplaceTag,
    handleSave,
    handleSaveFromEditor,
    handleDelete,
  };
}
