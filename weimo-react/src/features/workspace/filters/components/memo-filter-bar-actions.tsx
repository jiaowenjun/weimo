"use client";

import { Plus, Search } from "lucide-react";

import { Button } from "@/shared/ui/button";
import { smallIconButtonVariants } from "@/shared/ui/interactive-styles";
import { cn } from "@/infra/utils/cn";

interface MemoFilterBarActionsProps {
  hasComposerDraft: boolean;
  hasActiveFilters: boolean;
  onOpenComposer: () => void;
  onOpenFilters: () => void;
}

export function MemoFilterBarActions({
  hasComposerDraft,
  hasActiveFilters,
  onOpenComposer,
  onOpenFilters,
}: MemoFilterBarActionsProps) {
  return (
    <div className="ml-auto flex items-center gap-2">
      <Button
        variant="ghost"
        size="icon"
        className={cn(
          "relative",
          smallIconButtonVariants({
            tone: hasComposerDraft ? "active" : "default",
          }),
        )}
        onClick={onOpenComposer}
        aria-label="新建笔记"
      >
        <Plus />
        {hasComposerDraft ? (
          <span className="absolute top-2.5 right-2.5 h-1.5 w-1.5 rounded-full bg-primary" />
        ) : null}
      </Button>
      <Button
        variant="ghost"
        size="icon"
        className={cn(
          "relative",
          smallIconButtonVariants({
            tone: hasActiveFilters ? "active" : "default",
          }),
        )}
        onClick={onOpenFilters}
        aria-label="搜索与筛选"
      >
        <Search />
        {hasActiveFilters ? (
          <span className="absolute top-2.5 right-2.5 h-1.5 w-1.5 rounded-full bg-primary" />
        ) : null}
      </Button>
    </div>
  );
}
