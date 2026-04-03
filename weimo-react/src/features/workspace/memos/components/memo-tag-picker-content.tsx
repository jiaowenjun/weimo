"use client";

import type { ReactNode } from "react";

import { TagEditContent } from "@/features/workspace/tags/components/tag-edit-content";
import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";

interface MemoTagPickerContentProps {
  title: ReactNode;
  newTagInput: string;
  excludeTags: string[];
  onNewTagInputChange: (value: string) => void;
  onPickTag: (tag: string) => void;
  onCancel: () => void;
}

export function MemoTagPickerContent({
  title,
  newTagInput,
  excludeTags,
  onNewTagInputChange,
  onPickTag,
  onCancel,
}: MemoTagPickerContentProps) {
  const { prefersTouchSurface } = useDeviceCapabilities();

  return (
    <TagEditContent
      title={title}
      draft={newTagInput}
      excludeTags={excludeTags}
      placeholder="输入新标签"
      inputAriaLabel="新标签名称"
      confirmAriaLabel="确认添加标签"
      scrollRegionTestId="memo-tag-picker-scroll-region"
      showInlineCloseButton={!prefersTouchSurface}
      showInlineSubmitButton={!prefersTouchSurface}
      onDraftChange={onNewTagInputChange}
      onSubmit={onPickTag}
      onCancel={onCancel}
    />
  );
}
