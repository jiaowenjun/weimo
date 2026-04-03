"use client";

import { useId } from "react";

import { TagEditContent } from "@/features/workspace/tags/components/tag-edit-content";
import { ResponsiveModalSurface } from "@/shared/ui/responsive-modal-surface";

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
      mobileContentClassName="gap-2"
      desktopContentClassName="flex max-h-[min(50dvh,26rem,calc(100dvh-2rem))] min-h-0 w-[min(calc(100vw-1rem),32rem)] flex-col overflow-hidden rounded-[1.7rem] border-border/70 bg-panel/96 px-4 pb-4 pt-2 lg:px-5 lg:pb-5 lg:pt-2"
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
          title={
            <>
              当前标签 <span className="italic">#{oldTag}</span>
            </>
          }
          draft={draft}
          excludeTags={oldTag ? [oldTag] : []}
          placeholder="输入标签名称"
          inputAriaLabel="标签名称"
          confirmAriaLabel="确认修改标签"
          error={error}
          helperText={
            <>
              支持使用 <span className="font-medium text-foreground">/</span> 创建多级标签。
            </>
          }
          submitDisabled={saveDisabled}
          submitting={saving}
          showInlineCloseButton={false}
          showInlineSubmitButton={false}
          onDraftChange={onDraftChange}
          onSubmit={onSubmit}
          onCancel={() => onOpenChange(false)}
        />
      </form>
    </ResponsiveModalSurface>
  );
}
