"use client";

import type { ReactElement } from "react";

import { MemoTagPickerContent } from "@/features/workspace/memos/components/memo-tag-picker-content";
import {
  memoTagPickerSurfaceTitle,
  type MemoTagPickerState,
} from "@/features/workspace/memos/hooks/use-memo-tag-picker-state";
import { memoTagPickerTitleDisplay } from "@/features/workspace/memos/lib/memo-tag-picker-title-display";
import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";
import { ResponsiveAnchoredSurface } from "@/shared/ui/responsive-anchored-surface";
import { anchoredPickerSurfacePreset } from "@/shared/ui/responsive-surface-presets";

interface MemoTagPickerOverlayProps {
  anchor: ReactElement;
  state: MemoTagPickerState;
}

export function MemoTagPickerOverlay({
  anchor,
  state,
}: MemoTagPickerOverlayProps) {
  const { prefersTouchSurface } = useDeviceCapabilities();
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
      mobileContentClassName={anchoredPickerSurfacePreset.mobileContentClassName}
      mobileTopBarAction={{
        ariaLabel: "确认添加标签",
        disabled: trimmedNewTagInput.length === 0,
        onAction: () => state.handlePickTag(trimmedNewTagInput),
      }}
      desktopContentClassName={anchoredPickerSurfacePreset.desktopContentClassName}
      desktopAlign={anchoredPickerSurfacePreset.desktopAlign}
      desktopSide={anchoredPickerSurfacePreset.desktopSide}
    >
      <MemoTagPickerContent
        presentation={prefersTouchSurface ? "modal" : "popover"}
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
