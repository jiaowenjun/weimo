"use client";

import type { ReactNode } from "react";
import { useId } from "react";

import { TagPickerContent } from "@/features/workspace/tags/components/tag-picker-content";
import { ResponsiveDialog } from "@/shared/ui/responsive-dialog";
import { tagPickerDialogSurfacePreset } from "@/shared/ui/responsive-surface-presets";

export type TagPickerDialogVariant = "add" | "replace" | "rename";

interface TagPickerDialogCopy {
  title: string;
  placeholder: string;
  inputAriaLabel: string;
  confirmAriaLabel: string;
}

export function resolveTagPickerDialogCopy(
  variant: TagPickerDialogVariant,
  targetTag?: string,
): TagPickerDialogCopy {
  if (variant === "add") {
    return {
      title: "添加新标签",
      placeholder: "输入新标签",
      inputAriaLabel: "新标签名称",
      confirmAriaLabel: "确认添加标签",
    };
  }

  if (variant === "replace") {
    return {
      title: targetTag ? `替换标签 #${targetTag}` : "替换标签",
      placeholder: "输入新标签",
      inputAriaLabel: "新标签名称",
      confirmAriaLabel: "确认替换标签",
    };
  }

  return {
    title: targetTag ? `修改标签 #${targetTag}` : "修改标签",
    placeholder: "输入标签名称",
    inputAriaLabel: "标签名称",
    confirmAriaLabel: "确认修改标签",
  };
}

interface TagPickerDialogProps {
  open: boolean;
  variant: TagPickerDialogVariant;
  draft: string;
  excludeTags: string[];
  targetTag?: string;
  error?: string;
  helperText?: ReactNode;
  submitDisabled?: boolean;
  submitting?: boolean;
  onOpenChange: (open: boolean) => void;
  onDraftChange: (value: string) => void;
  onSubmit: (tag: string) => void;
}

export function TagPickerDialog({
  open,
  variant,
  draft,
  excludeTags,
  targetTag,
  error,
  helperText,
  submitDisabled,
  submitting = false,
  onOpenChange,
  onDraftChange,
  onSubmit,
}: TagPickerDialogProps) {
  const formId = useId();
  const copy = resolveTagPickerDialogCopy(variant, targetTag);
  const trimmedDraft = draft.trim();
  const resolvedSubmitDisabled =
    submitDisabled ?? trimmedDraft.length === 0;

  return (
    <ResponsiveDialog
      open={open}
      onOpenChange={onOpenChange}
      title={copy.title}
      surfacePreset={tagPickerDialogSurfacePreset}
      topBarAction={{
        ariaLabel: copy.confirmAriaLabel,
        disabled: resolvedSubmitDisabled || submitting,
        form: formId,
        type: "submit",
      }}
    >
      <form
        id={formId}
        className="flex min-h-0 flex-1 flex-col"
        onSubmit={(event) => {
          event.preventDefault();

          if (resolvedSubmitDisabled || submitting) {
            return;
          }

          onSubmit(trimmedDraft);
        }}
      >
        <TagPickerContent
          draft={draft}
          excludeTags={excludeTags}
          placeholder={copy.placeholder}
          inputAriaLabel={copy.inputAriaLabel}
          error={error}
          helperText={helperText}
          submitDisabled={resolvedSubmitDisabled || submitting}
          onDraftChange={onDraftChange}
          onSubmit={onSubmit}
        />
      </form>
    </ResponsiveDialog>
  );
}
