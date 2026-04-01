"use client";

import type { ReactElement } from "react";

import { MemoTagPickerContent } from "@/features/workspace/memos/components/memo-tag-picker-content";
import type { MemoTagPickerState } from "@/features/workspace/memos/hooks/use-memo-tag-picker-state";
import { ResponsiveAnchoredSurface } from "@/shared/ui/responsive-anchored-surface";

interface MemoTagPickerOverlayProps {
  anchor: ReactElement;
  state: MemoTagPickerState;
}

export function MemoTagPickerOverlay({
  anchor,
  state,
}: MemoTagPickerOverlayProps) {
  return (
    <ResponsiveAnchoredSurface
      anchor={anchor}
      open={state.pickerOpen}
      onOpenChange={state.handlePickerOpenChange}
      title="选择标签"
      mobileMaxHeight={320}
      mobileContentClassName="gap-2"
      desktopContentClassName="flex max-h-[min(50dvh,22rem)] min-h-0 w-[min(calc(100vw-2rem),20rem)] flex-col p-3"
      desktopAlign="start"
      desktopSide="top"
    >
      <MemoTagPickerContent
        newTagInput={state.newTagInput}
        excludeTags={state.excludeTags}
        viewMode={state.viewMode}
        onNewTagInputChange={state.setNewTagInput}
        onPickTag={state.handlePickTag}
        onViewModeChange={state.setViewMode}
      />
    </ResponsiveAnchoredSurface>
  );
}
