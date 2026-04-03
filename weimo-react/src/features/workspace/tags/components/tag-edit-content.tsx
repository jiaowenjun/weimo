"use client";

import type { ReactNode } from "react";
import { Check, X } from "lucide-react";

import { cn } from "@/infra/utils/cn";
import { TagPickerTree } from "@/features/workspace/tags/components/tag-picker-tree";
import { Button } from "@/shared/ui/button";
import { Input } from "@/shared/ui/input";
import { InputShell, inputShellFieldClassName } from "@/shared/ui/input-shell";

interface TagEditContentProps {
  presentation?: "popover" | "modal";
  title: ReactNode;
  draft: string;
  excludeTags: string[];
  placeholder: string;
  inputAriaLabel: string;
  confirmAriaLabel: string;
  error?: string;
  helperText?: ReactNode;
  submitDisabled?: boolean;
  submitting?: boolean;
  scrollRegionTestId?: string;
  showInlineHeader?: boolean;
  showInlineCloseButton?: boolean;
  showInlineSubmitButton?: boolean;
  onDraftChange: (value: string) => void;
  onSubmit: (tag: string) => void;
  onCancel: () => void;
}

export function TagEditContent({
  presentation = "popover",
  title,
  draft,
  excludeTags,
  placeholder,
  inputAriaLabel,
  confirmAriaLabel,
  error,
  helperText,
  submitDisabled,
  submitting = false,
  scrollRegionTestId,
  showInlineHeader,
  showInlineCloseButton,
  showInlineSubmitButton,
  onDraftChange,
  onSubmit,
  onCancel,
}: TagEditContentProps) {
  const trimmed = draft.trim();
  const disabled = submitDisabled ?? trimmed.length === 0;
  const resolvedShowInlineHeader = showInlineHeader ?? presentation !== "modal";
  const resolvedShowInlineCloseButton =
    showInlineCloseButton ?? presentation !== "modal";
  const resolvedShowInlineSubmitButton =
    showInlineSubmitButton ?? presentation !== "modal";
  const shouldRenderHeaderRow =
    resolvedShowInlineHeader || resolvedShowInlineCloseButton;

  function handleSubmit() {
    if (disabled) return;
    onSubmit(trimmed);
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      {shouldRenderHeaderRow ? (
        <div
          className={cn(
            "mb-2 flex shrink-0 items-center gap-2",
            resolvedShowInlineHeader && resolvedShowInlineCloseButton
              ? "justify-between"
              : resolvedShowInlineCloseButton
                ? "justify-end"
                : "justify-start",
          )}
        >
          {resolvedShowInlineHeader ? (
            <p className="min-w-0 flex-1 truncate text-xs font-medium text-muted-foreground">
              {title}
            </p>
          ) : null}
          {resolvedShowInlineCloseButton ? (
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
          ) : null}
        </div>
      ) : null}

      <div
        data-testid={scrollRegionTestId}
        className="min-h-0 flex-1 overflow-y-auto pr-1 scrollbar-subtle"
      >
        <TagPickerTree onPickTag={onDraftChange} excludeTags={excludeTags} />
      </div>

      <div className="mt-2 space-y-2">
        <div className="flex shrink-0 items-center gap-1">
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

          {resolvedShowInlineSubmitButton ? (
            <Button
              type="button"
              size="icon"
              variant="ghost"
              className="h-8 w-8"
              disabled={disabled}
              aria-label={confirmAriaLabel}
              aria-busy={submitting}
              onMouseDown={(event) => event.preventDefault()}
              onClick={handleSubmit}
            >
              <Check className="h-4 w-4" />
            </Button>
          ) : null}
        </div>

        {error ? (
          <p className="text-sm text-destructive">{error}</p>
        ) : helperText ? (
          <p className="text-sm text-muted-foreground">{helperText}</p>
        ) : null}
      </div>
    </div>
  );
}
