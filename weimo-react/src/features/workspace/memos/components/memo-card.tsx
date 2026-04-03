"use client";

import { Pencil, Trash } from "lucide-react";

import type { Memo } from "@/features/workspace/model/workspace.types";
import { MemoCardDisplay } from "@/features/workspace/memos/components/memo-card-display";
import { MemoCardEditor } from "@/features/workspace/memos/components/memo-card-editor";
import { useMemoCardState } from "@/features/workspace/memos/hooks/use-memo-card-state";
import { MemoDeleteDialog } from "@/features/workspace/memos/components/memo-delete-dialog";
import {
  type ActionMenuItem,
} from "@/shared/ui/responsive-action-menu";

interface MemoCardProps {
  memo: Memo;
  isCompactWorkspace: boolean;
  prefersTouchSurface: boolean;
}

export function MemoCard({
  memo,
  isCompactWorkspace,
  prefersTouchSurface,
}: MemoCardProps) {
  const memoCard = useMemoCardState({
    memo,
    isCompactWorkspace,
    prefersTouchSurface,
  });

  if (memoCard.editOpen && !memoCard.useOverlayEditor) {
    return (
      <>
        <MemoCardEditor
          embedded
          open={memoCard.editOpen}
          timestamp={memoCard.timestamp}
          draft={memoCard.currentDraft}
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

  const menuItems: ActionMenuItem[] = [
    {
      key: "edit",
      label: "编辑",
      icon: <Pencil />,
      onSelect: memoCard.handleOpenEditDialog,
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
        useOverlayEditor={memoCard.useOverlayEditor}
        onOpenEdit={memoCard.handleOpenEdit}
        onTagClick={memoCard.setSelectedTag}
      />
      <MemoCardEditor
        embedded={false}
        open={memoCard.useOverlayEditor && memoCard.editOpen}
        timestamp={memoCard.timestamp}
        draft={memoCard.currentDraft}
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
