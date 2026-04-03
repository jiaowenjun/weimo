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
  /** 靠右显示在标签 chip 与 trailingAction 之间，例如编辑器格式按钮。 */
  formatToolbar?: React.ReactNode;
  trailingAction?: React.ReactNode;
};

export const MemoTagChipBar = React.forwardRef<HTMLDivElement, MemoTagChipBarProps>(
  (
    {
      tags,
      editable,
      onTagActivate,
      onAddTagClick,
      formatToolbar,
      trailingAction,
      className,
      ...props
    },
    ref,
  ) => {
    const hasTagChips = tags.length > 0;

    return (
      <div
        ref={ref}
        className={cn(
          "flex min-w-0 flex-wrap items-center gap-2 pt-2",
          className,
        )}
        {...props}
      >
        <div className="flex min-w-0 flex-1 flex-wrap items-center gap-2 py-0.5">
          {tags.map((tag) => (
            <button
              key={tag}
              type="button"
              className={cn(
                pillButtonVariants({ size: "sm", surface: "muted" }),
                "truncate text-sm",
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
                "inline-flex shrink-0 items-center justify-center text-sm",
                hasTagChips
                  ? "size-8 gap-0 p-0 [&_svg]:size-4"
                  : "gap-2 px-3 [&_svg]:size-3.5",
              )}
              aria-label="添加标签"
              onClick={onAddTagClick}
            >
              <Plus className="shrink-0" aria-hidden />
              {hasTagChips ? null : "标签"}
            </button>
          ) : null}
        </div>
        {formatToolbar != null || trailingAction != null ? (
          <div className="ml-auto flex shrink-0 items-center gap-0.5">
            {formatToolbar}
            {trailingAction}
          </div>
        ) : null}
      </div>
    );
  },
);

MemoTagChipBar.displayName = "MemoTagChipBar";
