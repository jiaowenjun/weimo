"use client";

import { useState } from "react";

import { appendMemoTag, replaceMemoTag } from "@/features/workspace/memos/lib/memo-tag-draft";
import type { Memo } from "@/features/workspace/model/workspace.types";

type MemoCardEditPresentation = "embedded" | "overlay";

export function useMemoCardDraftState(memo: Memo) {
  const [editOpen, setEditOpen] = useState(false);
  const [editDraft, setEditDraft] = useState<string | null>(null);
  const [editTags, setEditTags] = useState<string[] | null>(null);
  const [editPresentation, setEditPresentation] =
    useState<MemoCardEditPresentation>("embedded");
  const [deleteOpen, setDeleteOpen] = useState(false);

  const baseDraft = memo.content.trim();
  const currentDraft = editDraft ?? baseDraft;
  const currentTags = editTags ?? memo.tags;

  function handleOpenEdit(presentation: MemoCardEditPresentation = "embedded") {
    setEditDraft(baseDraft);
    setEditTags([...memo.tags]);
    setEditPresentation(presentation);
    setEditOpen(true);
  }

  function handleCloseEdit() {
    setEditOpen(false);
    setEditDraft(null);
    setEditTags(null);
    setEditPresentation("embedded");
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
    editPresentation,
    setDeleteOpen,
    setEditDraft,
    handleAddTag,
    handleCloseEdit,
    handleOpenEdit,
    handleOverlayEditorOpenChange,
    handleReplaceTag,
  };
}
