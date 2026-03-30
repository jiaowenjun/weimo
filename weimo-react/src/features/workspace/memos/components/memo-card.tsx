"use client";

import { useRef, useState, type ReactNode } from "react";
import { Check, MoreVertical, Pencil, Trash, X } from "lucide-react";
import { toast } from "sonner";

import {
  MarkdownEditor,
  type MarkdownEditorHandle,
} from "@/features/editor/components/markdown-editor";
import { MarkdownPreview } from "@/features/editor/components/markdown-preview";
import { useDeleteMemoMutation, useUpdateMemoMutation } from "@/features/workspace/memos/query/use-memo-mutations";
import type { Memo, TagTree } from "@/features/workspace/model/workspace.types";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { Button } from "@/shared/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/ui/dialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/shared/ui/dropdown-menu";
import { toUserMessage } from "@/infra/utils/error";
import { formatMemoTimestamp } from "@/features/workspace/memos/lib/memo-format";

function MemoTagBar({
  tags,
  onTagClick,
}: {
  tags: string[];
  onTagClick: (tag: string) => void;
}) {
  if (tags.length === 0) return null;
  return (
    <div className="mt-4 flex min-w-0 flex-wrap items-center gap-2 border-t border-border/40 pt-3">
      {tags.map((tag) => (
        <button
          key={tag}
          type="button"
          className="transition-interactive max-w-full truncate rounded-full bg-panel px-3 py-1 text-xs text-muted-foreground hover:bg-primary/10 hover:text-primary"
          onClick={() => onTagClick(tag)}
        >
          #{tag}
        </button>
      ))}
    </div>
  );
}

function MemoCardHeader({
  timestamp,
  actions,
}: {
  timestamp: string;
  actions?: ReactNode;
}) {
  return (
    <div className="flex min-h-8 items-center justify-between gap-3 text-xs text-muted-foreground">
      <span>{timestamp}</span>
      {actions}
    </div>
  );
}

function MemoEditActions({
  onCancel,
  onSave,
  saving,
}: {
  onCancel: () => void;
  onSave: () => void;
  saving: boolean;
}) {
  return (
    <div className="flex shrink-0 items-center gap-1">
      <Button
        type="button"
        size="icon"
        variant="ghost"
        aria-label="取消"
        className="h-8 w-8"
        onMouseDown={(event) => event.preventDefault()}
        onClick={onCancel}
      >
        <X className="h-4 w-4" />
      </Button>
      <Button
        type="button"
        size="icon"
        aria-label="保存修改"
        className="h-8 w-8 shadow-[0_16px_40px_-24px_rgba(153,81,31,0.62)]"
        onMouseDown={(event) => event.preventDefault()}
        onClick={onSave}
        disabled={saving}
      >
        <Check className="h-4 w-4" />
      </Button>
    </div>
  );
}

interface MemoCardProps {
  memo: Memo;
  tagTree?: TagTree;
  isCompactWorkspace: boolean;
}

export function MemoCard({
  memo,
  tagTree,
  isCompactWorkspace,
}: MemoCardProps) {
  const updateMemoMutation = useUpdateMemoMutation(memo.id);
  const deleteMemoMutation = useDeleteMemoMutation();
  const setSelectedTag = useWorkspaceFilterStore((state) => state.setSelectedTag);
  const editorRef = useRef<MarkdownEditorHandle>(null);
  const [editOpen, setEditOpen] = useState(false);
  const [editDraft, setEditDraft] = useState<string | null>(null);
  const [deleteOpen, setDeleteOpen] = useState(false);
  const baseDraft = memo.content.trim();

  function handleOpenEdit() {
    setEditDraft(baseDraft);
    setEditOpen(true);
  }

  function handleCloseEdit() {
    setEditOpen(false);
    setEditDraft(null);
  }

  async function handleSave(markdown: string) {
    try {
      const content = markdown.trim();
      await updateMemoMutation.mutateAsync({ content, tags: memo.tags });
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

  const currentDraft = editDraft ?? baseDraft;
  const deleteDialog = (
    <Dialog open={deleteOpen} onOpenChange={setDeleteOpen}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>删除笔记</DialogTitle>
          <DialogDescription>
            确定删除这条笔记？这个操作无法撤销。
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="outline" onClick={() => setDeleteOpen(false)}>
            取消
          </Button>
          <Button variant="destructive" onClick={handleDelete} disabled={deleteMemoMutation.isPending}>
            删除
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );

  const editHeaderActions = (
    <MemoEditActions
      onCancel={handleCloseEdit}
      onSave={handleSaveFromEditor}
      saving={updateMemoMutation.isPending}
    />
  );

  if (editOpen && !isCompactWorkspace) {
    return (
      <>
        <article className="content-auto-card w-full max-w-full min-w-0 overflow-hidden rounded-[1.5rem] border border-primary/25 bg-background/76 px-4 py-4 lg:px-5">
          <MemoCardHeader
            timestamp={formatMemoTimestamp(memo.createdAt)}
            actions={editHeaderActions}
          />
          <MarkdownEditor
            ref={editorRef}
            tagTree={tagTree}
            initialContent={currentDraft}
            onSave={handleSave}
            onCancel={handleCloseEdit}
            onMarkdownChange={setEditDraft}
            saving={updateMemoMutation.isPending}
            autoFocus
            autoFocusPosition="start"
            mode="editor"
            scrollVariant="editor-embedded"
            saveLabel="保存修改"
            hideBottomActions
            className="mt-3 border-0 rounded-none bg-transparent px-0 py-0"
            footerSlotBeforeControls={
              <MemoTagBar tags={memo.tags} onTagClick={setSelectedTag} />
            }
          />
        </article>
        {deleteDialog}
      </>
    );
  }

  return (
    <>
      <article
        className="content-auto-card transition-interactive-colors w-full max-w-full min-w-0 overflow-hidden rounded-[1.5rem] border border-border/60 bg-background/72 px-4 py-4 hover:bg-background/94 focus-within:bg-background/94 lg:px-5"
        onDoubleClick={!isCompactWorkspace ? handleOpenEdit : undefined}
      >
        <MemoCardHeader
          timestamp={formatMemoTimestamp(memo.createdAt)}
          actions={
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button
                  size="icon"
                  variant="ghost"
                  aria-label="更多操作"
                  className="transition-interactive-opacity h-8 w-8 opacity-100"
                >
                  <MoreVertical />
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end" className="w-44">
                <DropdownMenuItem onClick={handleOpenEdit}>
                  <Pencil />
                  编辑
                </DropdownMenuItem>
                <DropdownMenuItem tone="destructive" onClick={() => setDeleteOpen(true)}>
                  <Trash />
                  删除
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
          }
        />

        <div className="mt-3">
          <MarkdownPreview content={memo.content} />
        </div>

        <MemoTagBar tags={memo.tags} onTagClick={setSelectedTag} />
      </article>

      <Dialog
        open={isCompactWorkspace && editOpen}
        onOpenChange={(nextOpen) => {
          if (!nextOpen) {
            handleCloseEdit();
          }
        }}
      >
        <DialogContent
          hideCloseButton
          className="max-h-[calc(100dvh-1rem)] w-[min(calc(100vw-1rem),44rem)] overflow-hidden rounded-[1.75rem] border-border/70 bg-panel/96 p-4 lg:p-5 max-lg:top-[3%] max-lg:translate-y-0 max-lg:max-h-[52dvh] max-lg:min-h-0 max-lg:flex max-lg:flex-col"
        >
          <DialogTitle className="sr-only">编辑笔记</DialogTitle>
          <MemoCardHeader
            timestamp={formatMemoTimestamp(memo.createdAt)}
            actions={editHeaderActions}
          />

          <MarkdownEditor
            ref={editorRef}
            tagTree={tagTree}
            initialContent={currentDraft}
            onSave={handleSave}
            onCancel={handleCloseEdit}
            onMarkdownChange={setEditDraft}
            saving={updateMemoMutation.isPending}
            autoFocus
            autoFocusPosition="start"
            mode="editor"
            saveLabel="保存修改"
            hideBottomActions
            className="border-0 rounded-none bg-transparent px-0 py-0 max-lg:min-h-0 max-lg:flex-1"
            footerSlotBeforeControls={
              <MemoTagBar tags={memo.tags} onTagClick={setSelectedTag} />
            }
          />
        </DialogContent>
      </Dialog>

      {deleteDialog}
    </>
  );
}
