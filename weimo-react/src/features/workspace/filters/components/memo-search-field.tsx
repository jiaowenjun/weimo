"use client";

import type { RefObject } from "react";
import { Search, X } from "lucide-react";

import { cn } from "@/infra/utils/cn";
import { Input } from "@/shared/ui/input";
import { InputShell, inputShellFieldClassName } from "@/shared/ui/input-shell";
import { inlineIconButtonVariants } from "@/shared/ui/interactive-styles";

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
    <InputShell
      leading={<Search className="h-4 w-4 shrink-0 text-muted-foreground" />}
      trailing={
        hasValue ? (
          <button
            type="button"
            onClick={onClear}
            className={inlineIconButtonVariants()}
            aria-label="清空搜索"
          >
            <X className="h-4 w-4" />
          </button>
        ) : null
      }
    >
      <Input
        ref={inputRef}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        placeholder={placeholder}
        aria-label="搜索笔记"
        className={cn(inputShellFieldClassName, "px-3")}
      />
    </InputShell>
  );
}
