"use client";

import { FormEvent, useEffect, useId, useMemo, useState } from "react";
import { AnimatePresence, m } from "framer-motion";
import { ChevronRight, Hash, LoaderCircle, MoreHorizontal, PencilLine } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import type { TagTree as TagTreeNode } from "@/features/workspace/model/workspace.types";
import { useRenameTagMutation } from "@/features/workspace/tags/query/use-rename-tag-mutation";
import { useTagTreeQuery } from "@/features/workspace/tags/query/use-tag-tree-query";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { toUserMessage } from "@/lib/error";
import { collapsePreset, motionTransition } from "@/lib/motion";
import { cn } from "@/lib/utils";

interface RenameDialogState {
  oldTag: string;
  draft: string;
  fieldError: string;
}

function containsSelectedTag(node: TagTreeNode, selectedTag: string): boolean {
  if (!selectedTag) {
    return false;
  }

  if (node.tag === selectedTag) {
    return true;
  }

  return node.children.some((child) => containsSelectedTag(child, selectedTag));
}

function TagNode({
  node,
  depth = 0,
  onSelectTag,
  onStartRename,
}: {
  node: TagTreeNode;
  depth?: number;
  onSelectTag?: () => void;
  onStartRename: (node: TagTreeNode) => void;
}) {
  const selectedTag = useWorkspaceFilterStore((state) => state.selectedTag);
  const setSelectedTag = useWorkspaceFilterStore((state) => state.setSelectedTag);
  const hasChildren = node.children.length > 0;
  const [menuOpen, setMenuOpen] = useState(false);
  const [expanded, setExpanded] = useState(() =>
    hasChildren ? containsSelectedTag(node, selectedTag) : false,
  );

  const label = node.label || node.tag.split("/").at(-1) || node.tag || "未命名";
  const isSelected = selectedTag === node.tag;

  useEffect(() => {
    if (hasChildren && containsSelectedTag(node, selectedTag)) {
      setExpanded(true);
    }
  }, [hasChildren, node, selectedTag]);

  return (
    <div className="min-w-0 space-y-0.5">
      <div
        className={cn(
          "transition-interactive-colors group flex min-w-0 items-center gap-1 rounded-[1rem] px-2 py-1 text-sm",
          isSelected
            ? "bg-background text-foreground"
            : "text-muted-foreground hover:bg-background/70 hover:text-foreground",
        )}
        style={{ paddingLeft: `${depth * 14 + 8}px` }}
      >
        {hasChildren ? (
          <button
            type="button"
            className="flex h-7 w-7 shrink-0 items-center justify-center rounded-full hover:bg-black/5 dark:hover:bg-white/5"
            onClick={() => setExpanded((current: boolean) => !current)}
            aria-label={expanded ? `收起标签 ${label}` : `展开标签 ${label}`}
            aria-expanded={expanded}
          >
            <m.span
              animate={{ rotate: expanded ? 90 : 0 }}
              transition={motionTransition.micro}
              className="flex items-center justify-center"
            >
              <ChevronRight className="h-4 w-4" />
            </m.span>
          </button>
        ) : (
          <span className="flex h-7 w-7 shrink-0 items-center justify-center text-muted-foreground">
            <Hash className="h-3.5 w-3.5" />
          </span>
        )}
        <button
          type="button"
          className="min-w-0 flex-1 truncate text-left"
          onClick={() => {
            setSelectedTag(node.tag);
            onSelectTag?.();
          }}
        >
          {label}
        </button>

        <div
          className={cn(
            "ml-auto flex h-8 min-w-[4.75rem] shrink-0 items-center justify-end gap-1",
            "opacity-100",
            "lg:pointer-events-none lg:opacity-0 lg:group-hover:pointer-events-auto lg:group-hover:opacity-100 lg:group-focus-within:pointer-events-auto lg:group-focus-within:opacity-100",
            menuOpen && "lg:pointer-events-auto lg:opacity-100",
          )}
        >
          <span
            className={cn(
              "min-w-[1.75rem] text-right text-xs tabular-nums",
              isSelected ? "text-foreground/70" : "text-muted-foreground",
            )}
          >
            {node.item_count}
          </span>

          <DropdownMenu open={menuOpen} onOpenChange={setMenuOpen}>
            <DropdownMenuTrigger asChild>
              <Button
                type="button"
                size="icon"
                variant="ghost"
                className="h-8 w-8 rounded-[0.85rem] text-muted-foreground hover:bg-background hover:text-foreground"
                aria-label={`打开标签 ${label} 的菜单`}
                onClick={(event) => event.stopPropagation()}
              >
                <MoreHorizontal className="h-4 w-4" />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="w-40">
              <DropdownMenuItem
                onClick={(event) => {
                  event.stopPropagation();
                  onStartRename(node);
                }}
              >
                <PencilLine />
                编辑名称
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
      </div>

      <AnimatePresence initial={false}>
        {expanded ? (
          <m.div
            key={`${node.tag}-children`}
            initial={collapsePreset.initial}
            animate={collapsePreset.animate}
            exit={collapsePreset.exit}
            transition={collapsePreset.transition}
            className="min-w-0 overflow-hidden"
          >
            <div className="min-w-0 space-y-0.5">
              {node.children.map((child) => (
                <TagNode
                  key={child.tag}
                  node={child}
                  depth={depth + 1}
                  onSelectTag={onSelectTag}
                  onStartRename={onStartRename}
                />
              ))}
            </div>
          </m.div>
        ) : null}
      </AnimatePresence>
    </div>
  );
}

export function TagTree({ onSelectTag }: { onSelectTag?: () => void }) {
  const { data, isLoading } = useTagTreeQuery();
  const renameTagMutation = useRenameTagMutation();
  const renameInputId = useId();
  const renameErrorId = useId();
  const [renameDialog, setRenameDialog] = useState<RenameDialogState | null>(null);

  const trimmedRenameDraft = renameDialog?.draft.trim() ?? "";
  const renameUnchanged = useMemo(
    () => trimmedRenameDraft === renameDialog?.oldTag,
    [renameDialog?.oldTag, trimmedRenameDraft],
  );
  const validationError =
    renameDialog && trimmedRenameDraft.length === 0 ? "请输入标签名称" : "";
  const dialogError = renameDialog?.fieldError || validationError;
  const saveDisabled =
    !renameDialog ||
    trimmedRenameDraft.length === 0 ||
    renameUnchanged ||
    renameTagMutation.isPending;

  function handleStartRename(node: TagTreeNode) {
    setRenameDialog({
      oldTag: node.tag,
      draft: node.tag,
      fieldError: "",
    });
  }

  function handleCloseRenameDialog() {
    if (renameTagMutation.isPending) {
      return;
    }

    setRenameDialog(null);
  }

  async function handleRenameSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();

    if (!renameDialog || saveDisabled) {
      return;
    }

    try {
      await renameTagMutation.mutateAsync({
        oldTag: renameDialog.oldTag,
        newTag: trimmedRenameDraft,
      });
      setRenameDialog(null);
      toast.success("标签名称已更新");
    } catch (error) {
      setRenameDialog((current) =>
        current
          ? {
              ...current,
              fieldError: toUserMessage(error, "重命名失败"),
            }
          : current,
      );
    }
  }

  return (
    <>
      <section className="min-w-0">
        {isLoading ? (
          <div className="space-y-2">
            <Skeleton className="h-8 rounded-xl" />
            <Skeleton className="h-8 rounded-xl" />
            <Skeleton className="h-8 rounded-xl" />
            <Skeleton className="h-8 rounded-xl" />
          </div>
        ) : null}

        {!isLoading && data ? (
          <div className="min-w-0 space-y-0.5">
            {data.children.map((node) => (
              <TagNode
                key={node.tag}
                node={node}
                onSelectTag={onSelectTag}
                onStartRename={handleStartRename}
              />
            ))}
          </div>
        ) : null}
      </section>

      <Dialog open={Boolean(renameDialog)} onOpenChange={(open) => !open && handleCloseRenameDialog()}>
        <DialogContent className="w-[min(calc(100vw-1rem),32rem)] rounded-[1.7rem] border-border/70 bg-panel/96 p-4 lg:p-5">
          <DialogHeader className="pr-8">
            <DialogTitle className="text-base tracking-[-0.02em] text-foreground">
              编辑名称
            </DialogTitle>
            <DialogDescription>使用标签层级格式创建多级标签。</DialogDescription>
          </DialogHeader>

          <form className="space-y-3" onSubmit={handleRenameSubmit}>
            <div className="grid grid-cols-[auto_minmax(0,1fr)_auto] items-stretch gap-3">
              <div className="flex h-14 w-14 items-center justify-center rounded-[1.15rem] border border-border/70 bg-panel-soft/88 text-muted-foreground shadow-[inset_0_1px_0_rgba(255,255,255,0.12)]">
                <Hash className="h-6 w-6" />
              </div>

              <Input
                id={renameInputId}
                autoFocus
                value={renameDialog?.draft ?? ""}
                onChange={(event) =>
                  setRenameDialog((current) =>
                    current
                      ? {
                          ...current,
                          draft: event.target.value,
                          fieldError: "",
                        }
                      : current,
                  )
                }
                aria-invalid={Boolean(dialogError)}
                aria-describedby={dialogError ? renameErrorId : undefined}
                placeholder="输入标签名称"
                className="h-14 rounded-[1.15rem] border-border/70 bg-background/82 px-4 text-lg tracking-[-0.03em] shadow-none"
              />

              <Button type="submit" className="h-14 rounded-[1.15rem] px-5" disabled={saveDisabled}>
                {renameTagMutation.isPending ? (
                  <>
                    <LoaderCircle className="animate-spin" />
                    保存中
                  </>
                ) : (
                  "保存"
                )}
              </Button>
            </div>

            {dialogError ? (
              <p id={renameErrorId} className="text-sm text-destructive">
                {dialogError}
              </p>
            ) : (
              <p className="text-sm text-muted-foreground">
                支持使用 <span className="font-medium text-foreground">/</span> 创建多级标签。
              </p>
            )}
          </form>
        </DialogContent>
      </Dialog>
    </>
  );
}
