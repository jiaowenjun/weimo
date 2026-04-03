"use client";

import type { ReactNode } from "react";

import { cn } from "@/infra/utils/cn";
import { TagPickerOptions } from "@/features/workspace/tags/components/tag-picker-options";
import { Input } from "@/shared/ui/input";
import { InputShell, inputShellFieldClassName } from "@/shared/ui/input-shell";

interface TagPickerContentProps {
  draft: string;
  excludeTags: string[];
  placeholder: string;
  inputAriaLabel: string;
  error?: string;
  helperText?: ReactNode;
  submitDisabled?: boolean;
  onDraftChange: (value: string) => void;
  onSubmit: (tag: string) => void;
}

export function TagPickerContent({
  draft,
  excludeTags,
  placeholder,
  inputAriaLabel,
  error,
  helperText,
  submitDisabled,
  onDraftChange,
  onSubmit,
}: TagPickerContentProps) {
  const trimmed = draft.trim();
  const disabled = submitDisabled ?? trimmed.length === 0;

  function handleSubmit() {
    if (disabled) {
      return;
    }

    onSubmit(trimmed);
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="min-h-0 flex-1 overflow-y-auto pr-1 scrollbar-subtle">
        <TagPickerOptions onPickTag={onDraftChange} excludeTags={excludeTags} />
      </div>

      <div className="mt-2 space-y-2">
        <InputShell
          size="sm"
          radius="soft"
          surface="background"
          className="min-w-0"
          leading={
            <span
              className="select-none text-base text-muted-foreground"
              aria-hidden
            >
              #
            </span>
          }
        >
          <Input
            type="text"
            className={cn(inputShellFieldClassName, "px-1 text-base")}
            placeholder={placeholder}
            autoFocus
            value={draft}
            onChange={(event) => onDraftChange(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                event.preventDefault();
                handleSubmit();
              }
            }}
            aria-label={inputAriaLabel}
          />
        </InputShell>

        {error ? (
          <p className="text-sm text-destructive">{error}</p>
        ) : helperText ? (
          <p className="text-sm text-muted-foreground">{helperText}</p>
        ) : null}
      </div>
    </div>
  );
}
