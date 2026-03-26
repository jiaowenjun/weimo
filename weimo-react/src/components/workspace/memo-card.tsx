"use client";

import { useEffect, useState } from "react";
import { MoreVertical, PencilLine, Trash2 } from "lucide-react";
import { toast } from "sonner";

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
import { Skeleton } from "@/components/ui/skeleton";
import { useDeleteMemoMutation, useMemoQuery, useUpdateMemoMutation } from "@/hooks/use-weimo-data";
import { toUserMessage } from "@/lib/error";
import {
  appendTagsToContent,
  formatMemoTimestamp,
  parseMemoEditorContent,
} from "@/lib/memo";
import type { MemoId } from "@/lib/types";
import { useUiStore } from "@/store/ui-store";
import { MarkdownEditor } from "@/components/workspace/markdown-editor";
import { MarkdownPreview } from "@/components/workspace/markdown-preview";

export function MemoCard({ id }: { id: MemoId }) {
  const { data: memo, isLoading, isError } = useMemoQuery(id);
  const updateMemoMutation = useUpdateMemoMutation(id);
  const deleteMemoMutation = useDeleteMemoMutation();
  const setSelectedTag = useUiStore((state) => state.setSelectedTag);
  const [isEditing, setIsEditing] = useState(false);
  const [draft, setDraft] = useState("");
  const [deleteOpen, setDeleteOpen] = useState(false);

  useEffect(() => {
    if (memo && !isEditing) {
      setDraft(appendTagsToContent(memo.content, memo.tags));
    }
  }, [memo, isEditing]);

  if (isLoading) {
    return (
      <div className="min-w-0 overflow-hidden space-y-3 rounded-[1.4rem] border border-border/60 bg-background/68 px-5 py-4">
        <Skeleton className="h-4 w-32" />
        <Skeleton className="h-4 w-full" />
        <Skeleton className="h-4 w-5/6" />
        <Skeleton className="h-8 w-28 rounded-full" />
      </div>
    );
  }

  if (!memo || isError) {
    return (
      <div className="min-w-0 overflow-hidden rounded-[1.4rem] border border-destructive/20 bg-destructive/10 px-5 py-4 text-sm text-destructive">
        这条笔记加载失败了，请稍后重试。
      </div>
    );
  }

  async function handleSave() {
    try {
      await updateMemoMutation.mutateAsync(parseMemoEditorContent(draft));
      setIsEditing(false);
      toast.success("已保存");
    } catch (error) {
      toast.error(toUserMessage(error, "保存失败"));
    }
  }

  async function handleDelete() {
    try {
      await deleteMemoMutation.mutateAsync(id);
      setDeleteOpen(false);
      toast.success("已删除");
    } catch (error) {
      toast.error(toUserMessage(error, "删除失败"));
    }
  }

  if (isEditing) {
    return (
      <article className="min-w-0 overflow-hidden rounded-[1.5rem] border border-primary/25 bg-background/76 px-4 py-4">
        <div className="mb-4 flex items-center justify-between gap-3 text-xs text-muted-foreground">
          <span>编辑笔记</span>
          <span>{formatMemoTimestamp(memo.createdAt)}</span>
        </div>
        <MarkdownEditor
          value={draft}
          onChange={setDraft}
          onSave={handleSave}
          onCancel={() => {
            setDraft(appendTagsToContent(memo.content, memo.tags));
            setIsEditing(false);
          }}
          saving={updateMemoMutation.isPending}
          autoFocus
          mode="editor"
          previewMode="toggle"
          saveLabel="保存修改"
        />
      </article>
    );
  }

  return (
    <>
      <article
        className="group min-w-0 overflow-hidden rounded-[1.5rem] border border-border/60 bg-background/72 px-5 py-4 transition-colors duration-200 hover:bg-background/94 focus-within:bg-background/94"
        onDoubleClick={() => setIsEditing(true)}
      >
        <div className="flex items-center justify-between gap-3 text-xs text-muted-foreground">
          <span>{formatMemoTimestamp(memo.createdAt)}</span>

          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button
                size="icon"
                variant="ghost"
                aria-label="更多操作"
                className="h-8 w-8 opacity-0 transition-opacity group-hover:opacity-100 group-focus-within:opacity-100"
              >
                <MoreVertical />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
              <DropdownMenuItem onClick={() => setIsEditing(true)}>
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
                className="max-w-full truncate rounded-full bg-panel px-3 py-1 text-xs text-muted-foreground transition hover:bg-primary/10 hover:text-primary"
                onClick={() => setSelectedTag(tag)}
              >
                #{tag}
              </button>
            ))}
          </div>
        ) : null}
      </article>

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
    </>
  );
}
