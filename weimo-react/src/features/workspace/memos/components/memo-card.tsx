"use client";

import { useRef, useState } from "react";
import { MoreVertical, Pencil, Trash } from "lucide-react";
import { toast } from "sonner";

import { MarkdownPreview } from "@/features/editor/components/markdown-preview";
import { useDeleteMemoMutation, useUpdateMemoMutation } from "@/features/workspace/memos/query/use-memo-mutations";
import type { Memo } from "@/features/workspace/model/workspace.types";
import { MemoTagBar } from "@/features/workspace/memos/components/memo-tag-bar";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { Button } from "@/shared/ui/button";
import { smallIconButtonVariants } from "@/shared/ui/interactive-styles";
import { MemoDeleteDialog } from "@/features/workspace/memos/components/memo-delete-dialog";
import { MemoEditorSurface } from "@/features/workspace/memos/components/memo-editor-surface";
import { ResponsiveEditorOverlay } from "@/features/workspace/memos/components/responsive-editor-overlay";
import {
  ResponsiveActionMenu,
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
        <article className="content-auto-card w-full max-w-full min-w-0 overflow-hidden rounded-[1.5rem] border border-primary/25 bg-background/76 px-4 py-4 lg:px-5">
          <MemoEditorSurface
            editorRef={editorRef}
            headerLabel={timestamp}
            initialContent={currentDraft}
            tags={editTags ?? memo.tags}
            saving={updateMemoMutation.isPending}
            onSave={handleSave}
            onCancel={handleCloseEdit}
            onSaveFromEditor={handleSaveFromEditor}
            onMarkdownChange={setEditDraft}
            onTagClick={setSelectedTag}
            onAddTag={handleAddTag}
            onReplaceTag={handleReplaceTag}
            saveAriaLabel="保存修改"
            scrollVariant="editor-embedded"
            className="mt-3 border-0 rounded-none bg-transparent px-0 py-0"
          />
        </article>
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

  const overlayEditor = (
    <ResponsiveEditorOverlay
      open={useOverlayEditor && editOpen}
      onOpenChange={handleOverlayEditorOpenChange}
      title="编辑笔记"
      description="修改笔记正文与标签，完成后可保存。"
      desktopContentClassName="max-lg:top-[3%] max-lg:translate-y-0 max-lg:max-h-[52dvh] max-lg:min-h-0 max-lg:flex max-lg:flex-col"
    >
      <MemoEditorSurface
        editorRef={editorRef}
        headerLabel={timestamp}
        initialContent={currentDraft}
        tags={editTags ?? memo.tags}
        saving={updateMemoMutation.isPending}
        onSave={handleSave}
        onCancel={handleCloseEdit}
        onSaveFromEditor={handleSaveFromEditor}
        onMarkdownChange={setEditDraft}
        onTagClick={setSelectedTag}
        onAddTag={handleAddTag}
        onReplaceTag={handleReplaceTag}
        saveAriaLabel="保存修改"
        className={prefersTouchSurface
          ? "border-0 rounded-none bg-transparent px-0 py-0 min-h-0 flex-1"
          : "border-0 rounded-none bg-transparent px-0 py-0 max-lg:min-h-0 max-lg:flex-1"}
      />
    </ResponsiveEditorOverlay>
  );

  return (
    <>
      <article
        className="group content-auto-card transition-interactive-colors w-full max-w-full min-w-0 overflow-hidden rounded-[1.5rem] border border-border/60 bg-background/72 px-4 py-4 hover:bg-background/94 focus-within:bg-background/94 lg:px-5"
        onDoubleClick={!useOverlayEditor ? handleOpenEdit : undefined}
      >
        <div className="flex min-h-8 items-center justify-between gap-3 text-xs text-muted-foreground">
          <span>{timestamp}</span>
          <ResponsiveActionMenu
            items={menuItems}
            trigger={
              <Button
                size="icon"
                variant="ghost"
                aria-label="更多操作"
                className={smallIconButtonVariants({ visibility: "reveal" })}
              >
                <MoreVertical />
              </Button>
            }
          />
        </div>

        <div className="mt-3">
          <MarkdownPreview content={memo.content} />
        </div>

        <MemoTagBar tags={memo.tags} onTagClick={setSelectedTag} />
      </article>

      {overlayEditor}
      <MemoDeleteDialog
        open={deleteOpen}
        deleting={deleteMemoMutation.isPending}
        onOpenChange={setDeleteOpen}
        onConfirm={handleDelete}
      />
    </>
  );
}
