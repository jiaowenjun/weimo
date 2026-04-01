"use client";

import * as React from "react";
import { Plus } from "lucide-react";

import { pillButtonVariants } from "@/shared/ui/interactive-styles";
import { cn } from "@/infra/utils/cn";

type MemoTagChipBarProps = React.ComponentPropsWithoutRef<"div"> & {
  tags: string[];
  editable: boolean;
  onTagActivate: (tag: string) => void;
  onAddTagClick: () => void;
  trailingAction?: React.ReactNode;
};

export const MemoTagChipBar = React.forwardRef<HTMLDivElement, MemoTagChipBarProps>(
  (
    {
      tags,
      editable,
      onTagActivate,
      onAddTagClick,
      trailingAction,
      className,
      ...props
    },
    ref,
  ) => {
    return (
      <div
        ref={ref}
        className={cn(
          "mt-4 flex min-w-0 flex-wrap items-center gap-2 border-t border-border/40 pt-3",
          className,
        )}
        {...props}
      >
        <div className="flex min-w-0 flex-1 flex-wrap items-center gap-2">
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
        {trailingAction ? (
          <div className="ml-auto flex shrink-0 items-center">{trailingAction}</div>
        ) : null}
      </div>
    );
  },
);

MemoTagChipBar.displayName = "MemoTagChipBar";
