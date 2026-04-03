"use client";

import type { ReactNode } from "react";

import { TagEditContent } from "@/features/workspace/tags/components/tag-edit-content";

interface MemoTagPickerContentProps {
  presentation?: "popover" | "modal";
  title: ReactNode;
  newTagInput: string;
  excludeTags: string[];
  onNewTagInputChange: (value: string) => void;
  onPickTag: (tag: string) => void;
  onCancel: () => void;
}

export function MemoTagPickerContent({
  presentation = "popover",
  title,
  newTagInput,
  excludeTags,
  onNewTagInputChange,
  onPickTag,
  onCancel,
}: MemoTagPickerContentProps) {
  return (
    <TagEditContent
      presentation={presentation}
      title={title}
      draft={newTagInput}
      excludeTags={excludeTags}
      placeholder="输入新标签"
      inputAriaLabel="新标签名称"
      confirmAriaLabel="确认添加标签"
      scrollRegionTestId="memo-tag-picker-scroll-region"
      onDraftChange={onNewTagInputChange}
      onSubmit={onPickTag}
      onCancel={onCancel}
    />
  );
}
