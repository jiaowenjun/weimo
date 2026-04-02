"use client";

import type { ReactElement } from "react";

import { TagEditContent } from "@/features/workspace/tags/components/tag-edit-content";
import { ResponsiveAnchoredSurface } from "@/shared/ui/responsive-anchored-surface";

interface TagRenameOverlayProps {
  anchor: ReactElement;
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

export function TagRenameOverlay({
  anchor,
  open,
  oldTag,
  draft,
  error,
  saving,
  saveDisabled,
  onOpenChange,
  onDraftChange,
  onSubmit,
}: TagRenameOverlayProps) {
  const surfaceTitle = `修改旧标签 #${oldTag}`;

  return (
    <ResponsiveAnchoredSurface
      anchor={anchor}
      open={open}
      onOpenChange={onOpenChange}
      title={surfaceTitle}
      mobileMaxHeight={320}
      mobileContentClassName="gap-2"
      desktopContentClassName="flex max-h-[min(50dvh,22rem)] min-h-0 w-[min(calc(100vw-2rem),20rem)] flex-col p-3"
      desktopAlign="start"
      desktopSide="top"
    >
      <form
        className="flex min-h-0 flex-1 flex-col"
        onSubmit={(event) => {
          event.preventDefault();
          onSubmit(draft.trim());
        }}
      >
        <TagEditContent
          title={
            <>
              修改标签 <span className="italic">#{oldTag}</span>
            </>
          }
          draft={draft}
          excludeTags={[oldTag]}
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
          onDraftChange={onDraftChange}
          onSubmit={onSubmit}
          onCancel={() => onOpenChange(false)}
        />
      </form>
    </ResponsiveAnchoredSurface>
  );
}
