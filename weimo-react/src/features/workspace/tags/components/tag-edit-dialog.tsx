"use client";

import type { ReactNode } from "react";
import { useId } from "react";

import { TagEditContent } from "@/features/workspace/tags/components/tag-edit-content";
import { ResponsiveDialog } from "@/shared/ui/responsive-dialog";
import { tagEditDialogSurfacePreset } from "@/shared/ui/responsive-surface-presets";

interface TagEditDialogProps {
  open: boolean;
  title: string;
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
  onOpenChange: (open: boolean) => void;
  onDraftChange: (value: string) => void;
  onSubmit: (tag: string) => void;
}

export function TagEditDialog({
  open,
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
  onOpenChange,
  onDraftChange,
  onSubmit,
}: TagEditDialogProps) {
  const formId = useId();
  const trimmedDraft = draft.trim();
  const resolvedSubmitDisabled =
    submitDisabled ?? trimmedDraft.length === 0;

  return (
    <ResponsiveDialog
      open={open}
      onOpenChange={onOpenChange}
      title={title}
      surfacePreset={tagEditDialogSurfacePreset}
      topBarAction={{
        ariaLabel: confirmAriaLabel,
        disabled: resolvedSubmitDisabled,
        form: formId,
        type: "submit",
      }}
    >
      <form
        id={formId}
        className="flex min-h-0 flex-1 flex-col"
        onSubmit={(event) => {
          event.preventDefault();

          if (resolvedSubmitDisabled) {
            return;
          }

          onSubmit(trimmedDraft);
        }}
      >
        <TagEditContent
          presentation="modal"
          title={null}
          draft={draft}
          excludeTags={excludeTags}
          placeholder={placeholder}
          inputAriaLabel={inputAriaLabel}
          confirmAriaLabel={confirmAriaLabel}
          error={error}
          helperText={helperText}
          submitDisabled={resolvedSubmitDisabled}
          submitting={submitting}
          scrollRegionTestId={scrollRegionTestId}
          onDraftChange={onDraftChange}
          onSubmit={onSubmit}
          onCancel={() => onOpenChange(false)}
        />
      </form>
    </ResponsiveDialog>
  );
}
