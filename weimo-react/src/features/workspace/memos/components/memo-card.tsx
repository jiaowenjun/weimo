"use client";

import { Pencil, Trash } from "lucide-react";

import type { Memo } from "@/features/workspace/model/workspace.types";
import { MemoCardDisplay } from "@/features/workspace/memos/components/memo-card-display";
import { MemoNoteEditorOverlay } from "@/features/workspace/memos/components/memo-note-editor-overlay";
import { useMemoCardState } from "@/features/workspace/memos/hooks/use-memo-card-state";
import { MemoDeleteDialog } from "@/features/workspace/memos/components/memo-delete-dialog";
import {
  type ActionMenuItem,
} from "@/shared/ui/responsive-action-menu";

interface MemoCardProps {
  memo: Memo;
}

export function MemoCard({ memo }: MemoCardProps) {
  const memoCard = useMemoCardState({ memo });

  const menuItems: ActionMenuItem[] = [
    {
      key: "edit",
      label: "编辑",
      icon: <Pencil />,
      onSelect: memoCard.handleOpenEdit,
    },
    {
      key: "delete",
      label: "删除",
      icon: <Trash />,
      tone: "destructive",
      onSelect: () => memoCard.setDeleteOpen(true),
    },
  ];

  return (
    <>
      <MemoCardDisplay
        timestamp={memoCard.timestamp}
        content={memo.content}
        tags={memo.tags}
        menuItems={menuItems}
        onTagClick={memoCard.setSelectedTag}
      />
      <MemoNoteEditorOverlay
        variant="edit"
        open={memoCard.editOpen}
        initialContent={memoCard.currentDraft}
        tags={memoCard.currentTags}
        saving={memoCard.saving}
        editorRef={memoCard.editorRef}
        onOpenChange={memoCard.handleOverlayEditorOpenChange}
        onSave={memoCard.handleSave}
        onCancel={memoCard.handleCloseEdit}
        onSaveFromEditor={memoCard.handleSaveFromEditor}
        onDraftChange={memoCard.setEditDraft}
        onTagClick={memoCard.setSelectedTag}
        onAddTag={memoCard.handleAddTag}
        onReplaceTag={memoCard.handleReplaceTag}
      />
      <MemoDeleteDialog
        open={memoCard.deleteOpen}
        deleting={memoCard.deleting}
        onOpenChange={memoCard.setDeleteOpen}
        onConfirm={memoCard.handleDelete}
      />
    </>
  );
}
