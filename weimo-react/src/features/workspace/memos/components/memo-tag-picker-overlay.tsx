"use client";

import type { ReactElement } from "react";

import { MemoTagPickerContent } from "@/features/workspace/memos/components/memo-tag-picker-content";
import {
  memoTagPickerSurfaceTitle,
  type MemoTagPickerState,
} from "@/features/workspace/memos/hooks/use-memo-tag-picker-state";
import { memoTagPickerTitleDisplay } from "@/features/workspace/memos/lib/memo-tag-picker-title-display";
import { ResponsiveAnchoredSurface } from "@/shared/ui/responsive-anchored-surface";

interface MemoTagPickerOverlayProps {
  anchor: ReactElement;
  state: MemoTagPickerState;
}

export function MemoTagPickerOverlay({
  anchor,
  state,
}: MemoTagPickerOverlayProps) {
  const surfaceTitle = memoTagPickerSurfaceTitle(state.pickerMode);
  const headerTitle = memoTagPickerTitleDisplay(state.pickerMode);
  const trimmedNewTagInput = state.newTagInput.trim();

  return (
    <ResponsiveAnchoredSurface
      anchor={anchor}
      open={state.pickerOpen}
      onOpenChange={state.handlePickerOpenChange}
      title={surfaceTitle}
      mobileMaxHeight={320}
      mobileContentClassName="gap-2"
      mobileTopBarAction={{
        ariaLabel: "确认添加标签",
        disabled: trimmedNewTagInput.length === 0,
        onAction: () => state.handlePickTag(trimmedNewTagInput),
      }}
      desktopContentClassName="flex max-h-[min(50dvh,22rem)] min-h-0 w-[min(calc(100vw-2rem),20rem)] flex-col p-3"
      desktopAlign="start"
      desktopSide="top"
    >
      <MemoTagPickerContent
        title={headerTitle}
        newTagInput={state.newTagInput}
        excludeTags={state.excludeTags}
        onNewTagInputChange={state.setNewTagInput}
        onPickTag={state.handlePickTag}
        onCancel={state.closePicker}
      />
    </ResponsiveAnchoredSurface>
  );
}
