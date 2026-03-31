"use client";

import type { RefObject } from "react";
import { Search, X } from "lucide-react";

import { Input } from "@/shared/ui/input";
import { inlineIconButtonVariants } from "@/shared/ui/interactive-styles";
import { workspaceSearchFieldShellClassName } from "@/features/workspace/workspace-ui-styles";

interface MemoSearchFieldProps {
  inputRef?: RefObject<HTMLInputElement | null>;
  value: string;
  placeholder: string;
  onChange: (value: string) => void;
  onClear: () => void;
}

export function MemoSearchField({
  inputRef,
  value,
  placeholder,
  onChange,
  onClear,
}: MemoSearchFieldProps) {
  const hasValue = value.trim().length > 0;

  return (
    <div className={workspaceSearchFieldShellClassName}>
      <Search className="h-4 w-4 shrink-0 text-muted-foreground" />
      <Input
        ref={inputRef}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        placeholder={placeholder}
        aria-label="搜索笔记"
        className="h-11 min-w-0 flex-1 border-none bg-transparent px-3 shadow-none focus-visible:ring-0"
      />
      {hasValue ? (
        <button
          type="button"
          onClick={onClear}
          className={inlineIconButtonVariants()}
          aria-label="清空搜索"
        >
          <X className="h-4 w-4" />
        </button>
      ) : null}
    </div>
  );
}
