"use client";

import { useRef, useState } from "react";
import { toast } from "sonner";

import type { MarkdownEditorHandle } from "@/features/editor/components/markdown-editor";
import { formatMemoTimestamp } from "@/features/workspace/memos/lib/memo-format";
import { appendMemoTag, replaceMemoTag } from "@/features/workspace/memos/lib/memo-tag-draft";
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
  const [editOpen, setEditOpen] = useState(false);
  const [editDraft, setEditDraft] = useState<string | null>(null);
  const [editTags, setEditTags] = useState<string[] | null>(null);
  const [deleteOpen, setDeleteOpen] = useState(false);

  const baseDraft = memo.content.trim();
  const timestamp = formatMemoTimestamp(memo.createdAt);
  const useOverlayEditor = isCompactWorkspace || prefersTouchSurface;
  const currentDraft = editDraft ?? baseDraft;
  const currentTags = editTags ?? memo.tags;

  function handleOpenEdit() {
    setEditDraft(baseDraft);
    setEditTags([...memo.tags]);
    setEditOpen(true);
  }

  function handleCloseEdit() {
    setEditOpen(false);
    setEditDraft(null);
    setEditTags(null);
  }

  function handleOverlayEditorOpenChange(nextOpen: boolean) {
    if (!nextOpen) {
      handleCloseEdit();
    }
  }

  function handleAddTag(tag: string) {
    setEditTags((prev) => (prev ? appendMemoTag(prev, tag) : prev));
  }

  function handleReplaceTag(oldTag: string, newTag: string) {
    setEditTags((prev) => (prev ? replaceMemoTag(prev, oldTag, newTag) : prev));
  }

  async function handleSave(markdown: string) {
    try {
      await updateMemoMutation.mutateAsync({
        content: markdown.trim(),
        tags: currentTags,
      });
      handleCloseEdit();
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
      setDeleteOpen(false);
      toast.success("已删除");
    } catch (error) {
      toast.error(toUserMessage(error, "删除失败"));
    }
  }

  return {
    editorRef,
    timestamp,
    useOverlayEditor,
    editOpen,
    currentDraft,
    currentTags,
    deleteOpen,
    saving: updateMemoMutation.isPending,
    deleting: deleteMemoMutation.isPending,
    setSelectedTag,
    setDeleteOpen,
    setEditDraft,
    handleOpenEdit,
    handleCloseEdit,
    handleOverlayEditorOpenChange,
    handleAddTag,
    handleReplaceTag,
    handleSave,
    handleSaveFromEditor,
    handleDelete,
  };
}
