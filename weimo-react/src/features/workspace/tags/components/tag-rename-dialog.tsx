"use client";

import { useId } from "react";

import { TagEditContent } from "@/features/workspace/tags/components/tag-edit-content";
import { ResponsiveModalSurface } from "@/shared/ui/responsive-modal-surface";
import {
  desktopTagEditDialogPreset,
  mobileTaskSheetPreset,
} from "@/shared/ui/responsive-surface-presets";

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
    <ResponsiveModalSurface
      open={open}
      onOpenChange={onOpenChange}
      title={surfaceTitle}
      description="使用标签层级格式创建多级标签。"
      mobileContentClassName={mobileTaskSheetPreset.contentClassName}
      desktopContentClassName={desktopTagEditDialogPreset.contentClassName}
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
          helperText={
            <>
              <span>当前标签</span>{" "}
              <span className="italic">#{oldTag}</span>
              <span>，支持使用 </span>
              <span className="font-medium text-foreground">/</span>
              <span> 创建多级标签。</span>
            </>
          }
          submitDisabled={saveDisabled}
          submitting={saving}
          presentation="modal"
          onDraftChange={onDraftChange}
          onSubmit={onSubmit}
          onCancel={() => onOpenChange(false)}
        />
      </form>
    </ResponsiveModalSurface>
  );
}
