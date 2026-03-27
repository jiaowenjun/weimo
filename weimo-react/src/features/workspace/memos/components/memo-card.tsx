"use client";

import { useState } from "react";
import { MoreVertical, PencilLine, Trash2 } from "lucide-react";
import { toast } from "sonner";

import { MarkdownEditor } from "@/features/editor/components/markdown-editor";
import { MarkdownPreview } from "@/features/editor/components/markdown-preview";
import { useDeleteMemoMutation, useUpdateMemoMutation } from "@/features/workspace/memos/query/use-memo-mutations";
import type { Memo, TagTree } from "@/features/workspace/model/workspace.types";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { toUserMessage } from "@/lib/error";
import {
  appendTagsToContent,
  formatMemoTimestamp,
  parseMemoEditorContent,
} from "@/lib/memo";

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
  const [editOpen, setEditOpen] = useState(false);
  const [editDraft, setEditDraft] = useState<string | null>(null);
  const [deleteOpen, setDeleteOpen] = useState(false);
  const baseDraft = appendTagsToContent(memo.content, memo.tags);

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
      await updateMemoMutation.mutateAsync(parseMemoEditorContent(markdown));
      handleCloseEdit();
      toast.success("已保存");
    } catch (error) {
      toast.error(toUserMessage(error, "保存失败"));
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

  if (editOpen && !isCompactWorkspace) {
    return (
      <>
        <article className="content-auto-card w-full max-w-full min-w-0 overflow-hidden rounded-[1.5rem] border border-primary/25 bg-background/76 px-4 py-4">
          <div className="mb-4 flex items-center justify-between gap-3 text-xs text-muted-foreground">
            <span>编辑笔记</span>
            <span>{formatMemoTimestamp(memo.createdAt)}</span>
          </div>
          <MarkdownEditor
            tagTree={tagTree}
            initialContent={currentDraft}
            onSave={handleSave}
            onCancel={handleCloseEdit}
            onMarkdownChange={setEditDraft}
            saving={updateMemoMutation.isPending}
            autoFocus
            mode="editor"
            saveLabel="保存修改"
          />
        </article>
        {deleteDialog}
      </>
    );
  }

  return (
    <>
      <article
        className="content-auto-card transition-interactive-colors group w-full max-w-full min-w-0 overflow-hidden rounded-[1.5rem] border border-border/60 bg-background/72 px-4 py-4 hover:bg-background/94 focus-within:bg-background/94 sm:px-5"
        onDoubleClick={!isCompactWorkspace ? handleOpenEdit : undefined}
      >
        <div className="flex items-center justify-between gap-3 text-xs text-muted-foreground">
          <span>{formatMemoTimestamp(memo.createdAt)}</span>

          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button
                size="icon"
                variant="ghost"
                aria-label="更多操作"
                className="transition-interactive-opacity h-8 w-8 opacity-100 sm:opacity-0 sm:group-hover:opacity-100 sm:group-focus-within:opacity-100"
              >
                <MoreVertical />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
              <DropdownMenuItem onClick={handleOpenEdit}>
                <PencilLine />
                编辑
              </DropdownMenuItem>
              <DropdownMenuItem
                className="text-destructive focus:text-destructive"
                onClick={() => setDeleteOpen(true)}
              >
                <Trash2 />
                删除
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </div>

        <div className="mt-3">
          <MarkdownPreview content={memo.content} />
        </div>

        {memo.tags.length > 0 ? (
          <div className="mt-4 flex min-w-0 flex-wrap items-center gap-2">
            {memo.tags.map((tag) => (
              <button
                key={tag}
                type="button"
                className="transition-interactive max-w-full truncate rounded-full bg-panel px-3 py-1 text-xs text-muted-foreground hover:bg-primary/10 hover:text-primary"
                onClick={() => setSelectedTag(tag)}
              >
                #{tag}
              </button>
            ))}
          </div>
        ) : null}
      </article>

      <Dialog
        open={isCompactWorkspace && editOpen}
        onOpenChange={(nextOpen) => {
          if (!nextOpen) {
            handleCloseEdit();
          }
        }}
      >
        <DialogContent className="max-h-[calc(100dvh-1rem)] w-[min(calc(100vw-1rem),44rem)] overflow-hidden rounded-[1.75rem] border-border/70 bg-panel/96 p-4 sm:p-5">
          <DialogHeader className="pr-8">
            <DialogTitle className="text-base tracking-[-0.02em] text-foreground">
              编辑笔记
            </DialogTitle>
            <DialogDescription>{formatMemoTimestamp(memo.createdAt)}</DialogDescription>
          </DialogHeader>

          <MarkdownEditor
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
          />
        </DialogContent>
      </Dialog>

      {deleteDialog}
    </>
  );
}
