import { cn } from "@/infra/utils/cn";
import type {
  ResponsiveDialogSurfacePreset,
} from "@/shared/ui/surface-preset-types";

export const mobileTaskSheetContentClassName = "gap-2";

export const desktopSimpleDialogWidthPresets = {
  sm: "w-[min(92vw,26rem)]",
  md: "w-[min(92vw,28rem)]",
  compact: "w-[min(92vw,22rem)]",
} as const;

export const desktopTaskDialogInsetClassName = "px-5 pb-5 pt-2";

export const authDialogSurfacePreset: ResponsiveDialogSurfacePreset = {
  mobileContentClassName: mobileTaskSheetContentClassName,
  desktopContentClassName: desktopSimpleDialogWidthPresets.sm,
};

export const deleteDialogSurfacePreset: ResponsiveDialogSurfacePreset = {
  mobileContentClassName: mobileTaskSheetContentClassName,
  desktopContentClassName: desktopSimpleDialogWidthPresets.compact,
};

export const filterDialogSurfacePreset: ResponsiveDialogSurfacePreset = {
  mobileContentClassName: mobileTaskSheetContentClassName,
  desktopContentClassName: cn(
    desktopSimpleDialogWidthPresets.md,
    "gap-4",
    desktopTaskDialogInsetClassName,
  ),
};

/** 移动端标签选择器底部 sheet 最大高度（px），与桌面 `max-h` 约 50dvh/26rem 同量级，避免长列表撑满视口 */
const tagPickerDialogMobileMaxHeightPx = 480;

export const tagPickerDialogSurfacePreset: ResponsiveDialogSurfacePreset = {
  mobileMaxHeight: tagPickerDialogMobileMaxHeightPx,
  mobileContentClassName: cn(mobileTaskSheetContentClassName, "min-h-0"),
  desktopContentClassName: cn(
    "flex max-h-[min(50dvh,26rem,calc(100dvh-2rem))] min-h-0 w-[min(calc(100vw-1rem),32rem)] flex-col overflow-hidden rounded-[1.7rem] border-border/70 bg-panel/96",
    desktopTaskDialogInsetClassName,
  ),
};
