"use client";

import { useRef, useState } from "react";
import { Pencil, Trash } from "lucide-react";
import { toast } from "sonner";

import { useDeleteMemoMutation, useUpdateMemoMutation } from "@/features/workspace/memos/query/use-memo-mutations";
import type { Memo } from "@/features/workspace/model/workspace.types";
import { MemoCardDisplay } from "@/features/workspace/memos/components/memo-card-display";
import { MemoCardEditor } from "@/features/workspace/memos/components/memo-card-editor";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { MemoDeleteDialog } from "@/features/workspace/memos/components/memo-delete-dialog";
import {
  type ActionMenuItem,
} from "@/shared/ui/responsive-action-menu";
import { toUserMessage } from "@/infra/utils/error";
import { formatMemoTimestamp } from "@/features/workspace/memos/lib/memo-format";
import type { MarkdownEditorHandle } from "@/features/editor/components/markdown-editor";
import { appendMemoTag, replaceMemoTag } from "@/features/workspace/memos/lib/memo-tag-draft";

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
  const updateMemoMutation = useUpdateMemoMutation(memo.id);
  const deleteMemoMutation = useDeleteMemoMutation();
  const setSelectedTag = useWorkspaceFilterStore((state) => state.setSelectedTag);
  const editorRef = useRef<MarkdownEditorHandle>(null);
  const [editOpen, setEditOpen] = useState(false);
  const [editDraft, setEditDraft] = useState<string | null>(null);
  const [editTags, setEditTags] = useState<string[] | null>(null);
  const [deleteOpen, setDeleteOpen] = useState(false);
  const baseDraft = memo.content.trim();
  const timestamp = formatMemoTimestamp(memo.createdAt);

  const useOverlayEditor = isCompactWorkspace || prefersTouchSurface;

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

  function handleAddTag(tag: string) {
    setEditTags((prev) => (prev ? appendMemoTag(prev, tag) : prev));
  }

  function handleReplaceTag(oldTag: string, newTag: string) {
    setEditTags((prev) => (prev ? replaceMemoTag(prev, oldTag, newTag) : prev));
  }

  async function handleSave(markdown: string) {
    try {
      const content = markdown.trim();
      const tags = editTags ?? memo.tags;
      await updateMemoMutation.mutateAsync({ content, tags });
      handleCloseEdit();
      toast.success("已保存");
    } catch (error) {
      toast.error(toUserMessage(error, "保存失败"));
    }
  }

  function handleSaveFromEditor() {
    const md = editorRef.current?.getMarkdown();
    if (md !== undefined) {
      void handleSave(md);
    }
  }

  async function handleDelete() {
    try {
      await deleteMemoMutation.mutateAsync(memo.id);
      setDeleteOpen(false);
      toast.success("已删除");
    } catch (error) {
      toast.error(toUserMessage(error, "删除失败"));
    }
  }

  function handleOverlayEditorOpenChange(nextOpen: boolean) {
    if (!nextOpen) {
      handleCloseEdit();
    }
  }

  const currentDraft = editDraft ?? baseDraft;

  if (editOpen && !useOverlayEditor) {
    return (
      <>
        <MemoCardEditor
          embedded
          open={editOpen}
          timestamp={timestamp}
          draft={currentDraft}
          tags={editTags ?? memo.tags}
          saving={updateMemoMutation.isPending}
          editorRef={editorRef}
          onOpenChange={handleOverlayEditorOpenChange}
          onSave={handleSave}
          onCancel={handleCloseEdit}
          onSaveFromEditor={handleSaveFromEditor}
          onDraftChange={(markdown) => setEditDraft(markdown)}
          onTagClick={setSelectedTag}
          onAddTag={handleAddTag}
          onReplaceTag={handleReplaceTag}
        />
        <MemoDeleteDialog
          open={deleteOpen}
          deleting={deleteMemoMutation.isPending}
          onOpenChange={setDeleteOpen}
          onConfirm={handleDelete}
        />
      </>
    );
  }

  const menuItems: ActionMenuItem[] = [
    {
      key: "edit",
      label: "编辑",
      icon: <Pencil />,
      onSelect: handleOpenEdit,
    },
    {
      key: "delete",
      label: "删除",
      icon: <Trash />,
      tone: "destructive",
      onSelect: () => setDeleteOpen(true),
    },
  ];

  return (
    <>
      <MemoCardDisplay
        timestamp={timestamp}
        content={memo.content}
        tags={memo.tags}
        menuItems={menuItems}
        useOverlayEditor={useOverlayEditor}
        onOpenEdit={handleOpenEdit}
        onTagClick={setSelectedTag}
      />
      <MemoCardEditor
        embedded={false}
        open={useOverlayEditor && editOpen}
        timestamp={timestamp}
        draft={currentDraft}
        tags={editTags ?? memo.tags}
        saving={updateMemoMutation.isPending}
        editorRef={editorRef}
        onOpenChange={handleOverlayEditorOpenChange}
        onSave={handleSave}
        onCancel={handleCloseEdit}
        onSaveFromEditor={handleSaveFromEditor}
        onDraftChange={(markdown) => setEditDraft(markdown)}
        onTagClick={setSelectedTag}
        onAddTag={handleAddTag}
        onReplaceTag={handleReplaceTag}
      />
      <MemoDeleteDialog
        open={deleteOpen}
        deleting={deleteMemoMutation.isPending}
        onOpenChange={setDeleteOpen}
        onConfirm={handleDelete}
      />
    </>
  );
}
