"use client";

import { Plus } from "lucide-react";

import { pillButtonVariants } from "@/shared/ui/interactive-styles";
import { cn } from "@/infra/utils/cn";

interface MemoTagChipBarProps {
  tags: string[];
  editable: boolean;
  onTagActivate: (tag: string) => void;
  onAddTagClick: () => void;
}

export function MemoTagChipBar({
  tags,
  editable,
  onTagActivate,
  onAddTagClick,
}: MemoTagChipBarProps) {
  return (
    <div className="mt-4 flex min-w-0 flex-wrap items-center gap-2 border-t border-border/40 pt-3">
      {tags.map((tag) => (
        <button
          key={tag}
          type="button"
          className={cn(
            pillButtonVariants({ size: "sm", surface: "muted" }),
            "truncate",
          )}
          onClick={() => onTagActivate(tag)}
        >
          #{tag}
        </button>
      ))}
      {editable ? (
        <button
          type="button"
          className={cn(
            pillButtonVariants({ size: "sm", surface: "muted" }),
            "inline-flex shrink-0 items-center justify-center",
            tags.length === 0 ? "px-3" : "px-2.5",
          )}
          aria-label="添加标签"
          onClick={onAddTagClick}
        >
          {tags.length === 0 ? (
            "添加标签"
          ) : (
            <Plus className="h-3.5 w-3.5" aria-hidden />
          )}
        </button>
      ) : null}
    </div>
  );
}
