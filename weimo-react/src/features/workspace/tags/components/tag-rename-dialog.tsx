"use client";

import { useId } from "react";

import { TagEditContent } from "@/features/workspace/tags/components/tag-edit-content";
import { ResponsiveDialog } from "@/shared/ui/responsive-dialog";
import { tagEditDialogSurfacePreset } from "@/shared/ui/responsive-surface-presets";

interface TagRenameDialogProps {
  open: boolean;
  oldTag: string;
  draft: string;
  error: string;
  saving: boolean;
  saveDisabled: boolean;
  onOpenChange: (open: boolean) => void;
  onDraftChange: (value: string) => void;
  onSubmit: (newTag: string) => void;
}

export function TagRenameDialog({
  open,
  oldTag,
  draft,
  error,
  saving,
  saveDisabled,
  onOpenChange,
  onDraftChange,
  onSubmit,
}: TagRenameDialogProps) {
  const formId = useId();
  const surfaceTitle = oldTag ? `修改标签 #${oldTag}` : "修改标签";

  return (
    <ResponsiveDialog
      open={open}
      onOpenChange={onOpenChange}
      title={surfaceTitle}
      surfacePreset={tagEditDialogSurfacePreset}
      topBarAction={{
        ariaLabel: "确认修改标签",
        disabled: saveDisabled,
        form: formId,
        type: "submit",
      }}
    >
      <form
        id={formId}
        className="flex min-h-0 flex-1 flex-col"
        onSubmit={(event) => {
          event.preventDefault();
          onSubmit(draft.trim());
        }}
      >
        <TagEditContent
          title={null}
          draft={draft}
          excludeTags={oldTag ? [oldTag] : []}
          placeholder="输入标签名称"
          inputAriaLabel="标签名称"
          confirmAriaLabel="确认修改标签"
          error={error}
          submitDisabled={saveDisabled}
          submitting={saving}
          presentation="modal"
          onDraftChange={onDraftChange}
          onSubmit={onSubmit}
          onCancel={() => onOpenChange(false)}
        />
      </form>
    </ResponsiveDialog>
  );
}
