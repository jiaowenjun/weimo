"use client";

import { useState } from "react";

import { appendMemoTag, replaceMemoTag } from "@/features/workspace/memos/lib/memo-tag-draft";
import type { Memo } from "@/features/workspace/model/workspace.types";

export function useMemoCardDraftState(memo: Memo) {
  const [editOpen, setEditOpen] = useState(false);
  const [editDraft, setEditDraft] = useState<string | null>(null);
  const [editTags, setEditTags] = useState<string[] | null>(null);
  const [deleteOpen, setDeleteOpen] = useState(false);

  const baseDraft = memo.content.trim();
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

  return {
    currentDraft,
    currentTags,
    deleteOpen,
    editOpen,
    setDeleteOpen,
    setEditDraft,
    handleAddTag,
    handleCloseEdit,
    handleOpenEdit,
    handleOverlayEditorOpenChange,
    handleReplaceTag,
  };
}
