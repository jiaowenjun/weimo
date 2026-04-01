"use client";

import { List, ListTree } from "lucide-react";

import { cn } from "@/infra/utils/cn";
import {
  TagPickerTree,
  type TagPickerViewMode,
} from "@/features/workspace/tags/components/tag-picker-tree";
import { Input } from "@/shared/ui/input";
import { InputShell, inputShellFieldClassName } from "@/shared/ui/input-shell";
import { inlineIconButtonVariants } from "@/shared/ui/interactive-styles";

interface MemoTagPickerContentProps {
  newTagInput: string;
  excludeTags: string[];
  viewMode: TagPickerViewMode;
  onNewTagInputChange: (value: string) => void;
  onPickTag: (tag: string) => void;
  onViewModeChange: (mode: TagPickerViewMode) => void;
}

export function MemoTagPickerContent({
  newTagInput,
  excludeTags,
  viewMode,
  onNewTagInputChange,
  onPickTag,
  onViewModeChange,
}: MemoTagPickerContentProps) {
  const pickerTree = (
    <TagPickerTree
      onPickTag={onPickTag}
      excludeTags={excludeTags}
      viewMode={viewMode}
    />
  );

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="mb-2 flex shrink-0 items-center justify-between">
        <p className="text-xs font-medium text-muted-foreground">选择标签</p>
        <div className="flex items-center gap-0.5">
          <button
            type="button"
            className={inlineIconButtonVariants({
              size: "sm",
              state: viewMode === "list" ? "selected" : "muted",
            })}
            onClick={() => onViewModeChange("list")}
            aria-label="列表视图"
            aria-pressed={viewMode === "list"}
          >
            <List className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            className={inlineIconButtonVariants({
              size: "sm",
              state: viewMode === "tree" ? "selected" : "muted",
            })}
            onClick={() => onViewModeChange("tree")}
            aria-label="树形视图"
            aria-pressed={viewMode === "tree"}
          >
            <ListTree className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      <InputShell
        size="sm"
        radius="soft"
        surface="background"
        className="mb-2 shrink-0"
        leading={
          <span className="select-none text-base text-muted-foreground" aria-hidden>
            #
          </span>
        }
      >
        <Input
          type="text"
          className={cn(inputShellFieldClassName, "px-1 text-base")}
          placeholder="输入新标签"
          autoFocus
          value={newTagInput}
          onChange={(event) => onNewTagInputChange(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              const trimmed = newTagInput.trim();
              if (trimmed) {
                event.preventDefault();
                onPickTag(trimmed);
              }
            }
          }}
          aria-label="新标签名称"
        />
      </InputShell>

      <div
        data-testid="memo-tag-picker-scroll-region"
        className="min-h-0 flex-1 overflow-y-auto pr-1 scrollbar-subtle"
      >
        {pickerTree}
      </div>
    </div>
  );
}
