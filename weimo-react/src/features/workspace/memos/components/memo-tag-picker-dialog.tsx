"use client";

import type { ReactElement } from "react";

import {
  memoTagPickerSurfaceTitle,
  type MemoTagPickerState,
} from "@/features/workspace/memos/hooks/use-memo-tag-picker-state";
import { TagEditDialog } from "@/features/workspace/tags/components/tag-edit-dialog";

interface MemoTagPickerDialogProps {
  anchor: ReactElement;
  state: MemoTagPickerState;
}

export function MemoTagPickerDialog({
  anchor,
  state,
}: MemoTagPickerDialogProps) {
  return (
    <>
      {anchor}
      <TagEditDialog
        open={state.pickerOpen}
        onOpenChange={state.handlePickerOpenChange}
        title={memoTagPickerSurfaceTitle(state.pickerMode)}
        draft={state.newTagInput}
        excludeTags={state.excludeTags}
        placeholder="输入新标签"
        inputAriaLabel="新标签名称"
        confirmAriaLabel="确认添加标签"
        scrollRegionTestId="memo-tag-picker-scroll-region"
        onDraftChange={state.setNewTagInput}
        onSubmit={state.handlePickTag}
      />
    </>
  );
}
