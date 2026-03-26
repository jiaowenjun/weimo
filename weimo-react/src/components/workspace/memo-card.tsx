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
      <div className="space-y-3 rounded-[1.75rem] border border-border/70 bg-panel px-5 py-5">
        <Skeleton className="h-4 w-32" />
        <Skeleton className="h-4 w-full" />
        <Skeleton className="h-4 w-5/6" />
        <Skeleton className="h-10 w-full rounded-full" />
      </div>
    );
  }

  if (!memo || isError) {
    return (
      <div className="rounded-[1.75rem] border border-destructive/20 bg-destructive/10 px-5 py-4 text-sm text-destructive">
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
      <div className="rounded-[1.75rem] border border-primary/30 bg-panel px-4 py-4 shadow-soft">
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
        />
      </div>
    );
  }

  return (
    <>
      <article
        className="group relative overflow-hidden rounded-[1.75rem] border border-border/70 bg-panel px-5 py-5 shadow-soft transition-[background-color,border-color,box-shadow] duration-200 hover:border-primary/25 hover:bg-panel-soft/70 hover:shadow-pane focus-within:border-primary/30 focus-within:bg-panel-soft/75 focus-within:shadow-pane"
        onDoubleClick={() => setIsEditing(true)}
      >
        <div
          aria-hidden="true"
          className="pointer-events-none absolute inset-y-5 left-0 w-1 rounded-r-full bg-primary/0 transition-colors duration-200 group-hover:bg-primary/55 group-focus-within:bg-primary/65"
        />

        <MarkdownPreview content={memo.content} />

        <div className="mt-5 flex flex-col gap-3 border-t border-border/70 pt-4 transition-colors duration-200 group-hover:border-primary/20 group-focus-within:border-primary/25 sm:flex-row sm:items-center sm:justify-between">
          <div className="flex flex-wrap items-center gap-2">
            {memo.tags.map((tag) => (
              <button
                key={tag}
                type="button"
                className="rounded-full border border-border/70 px-3 py-1 text-xs text-muted-foreground transition hover:border-primary/40 hover:text-primary"
                onClick={() => setSelectedTag(tag)}
              >
                #{tag}
              </button>
            ))}
          </div>

          <div className="flex items-center justify-between gap-3 sm:justify-end">
            <span className="text-xs text-muted-foreground transition-colors duration-200 group-hover:text-foreground/70 group-focus-within:text-foreground/75">
              {formatMemoTimestamp(memo.createdAt)}
            </span>

            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button size="icon" variant="ghost" aria-label="更多操作">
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
        </div>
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
