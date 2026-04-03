"use client";

import { TagEditDialog } from "@/features/workspace/tags/components/tag-edit-dialog";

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
  const surfaceTitle = oldTag ? `修改标签 #${oldTag}` : "修改标签";

  return (
    <TagEditDialog
      open={open}
      onOpenChange={onOpenChange}
      title={surfaceTitle}
      draft={draft}
      excludeTags={oldTag ? [oldTag] : []}
      placeholder="输入标签名称"
      inputAriaLabel="标签名称"
      confirmAriaLabel="确认修改标签"
      error={error}
      submitDisabled={saveDisabled}
      submitting={saving}
      onDraftChange={onDraftChange}
      onSubmit={onSubmit}
    />
  );
}
