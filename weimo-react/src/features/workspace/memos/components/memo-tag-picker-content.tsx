"use client";

import type { ReactNode } from "react";
import { Check, X } from "lucide-react";

import { cn } from "@/infra/utils/cn";
import { TagPickerTree } from "@/features/workspace/tags/components/tag-picker-tree";
import { Button } from "@/shared/ui/button";
import { Input } from "@/shared/ui/input";
import { InputShell, inputShellFieldClassName } from "@/shared/ui/input-shell";

interface MemoTagPickerContentProps {
  title: ReactNode;
  newTagInput: string;
  excludeTags: string[];
  onNewTagInputChange: (value: string) => void;
  onPickTag: (tag: string) => void;
  onCancel: () => void;
}

export function MemoTagPickerContent({
  title,
  newTagInput,
  excludeTags,
  onNewTagInputChange,
  onPickTag,
  onCancel,
}: MemoTagPickerContentProps) {
  const trimmed = newTagInput.trim();
  const canSubmit = trimmed.length > 0;

  function handleSubmitNewTag() {
    if (canSubmit) onPickTag(trimmed);
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="mb-2 flex shrink-0 items-center justify-between gap-2">
        <p className="min-w-0 flex-1 truncate text-xs font-medium text-muted-foreground">
          {title}
        </p>
        <Button
          type="button"
          size="icon"
          variant="ghost"
          className="h-8 w-8 shrink-0"
          aria-label="取消"
          onMouseDown={(event) => event.preventDefault()}
          onClick={onCancel}
        >
          <X className="h-4 w-4" />
        </Button>
      </div>

      <div
        data-testid="memo-tag-picker-scroll-region"
        className="min-h-0 flex-1 overflow-y-auto pr-1 scrollbar-subtle"
      >
        <TagPickerTree onPickTag={onNewTagInputChange} excludeTags={excludeTags} />
      </div>

      <div className="mt-2 flex shrink-0 items-center gap-1">
        <InputShell
          size="sm"
          radius="soft"
          surface="background"
          className="min-w-0 flex-1"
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
                event.preventDefault();
                handleSubmitNewTag();
              }
            }}
            aria-label="新标签名称"
          />
        </InputShell>

        <Button
          type="button"
          size="icon"
          variant="ghost"
          className="h-8 w-8"
          disabled={!canSubmit}
          aria-label="确认添加标签"
          onMouseDown={(event) => event.preventDefault()}
          onClick={handleSubmitNewTag}
        >
          <Check className="h-4 w-4" />
        </Button>
      </div>
    </div>
  );
}
