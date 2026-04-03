import { cn } from "@/infra/utils/cn";
import type {
  ResponsiveAnchoredSurfacePreset,
  ResponsiveDialogSurfacePreset,
} from "@/shared/ui/surface-preset-types";

export const mobileTaskSheetContentClassName = "gap-2";

export const desktopSimpleDialogWidthPresets = {
  sm: "w-[min(92vw,26rem)]",
  md: "w-[min(92vw,28rem)]",
} as const;

export const desktopTaskDialogInsetClassName = "px-5 pb-5 pt-2";

export const authDialogSurfacePreset: ResponsiveDialogSurfacePreset = {
  mobileContentClassName: mobileTaskSheetContentClassName,
  desktopContentClassName: desktopSimpleDialogWidthPresets.sm,
};

export const deleteDialogSurfacePreset: ResponsiveDialogSurfacePreset = {
  mobileContentClassName: mobileTaskSheetContentClassName,
  desktopContentClassName: desktopSimpleDialogWidthPresets.md,
};

export const filterDialogSurfacePreset: ResponsiveDialogSurfacePreset = {
  mobileContentClassName: mobileTaskSheetContentClassName,
  desktopContentClassName: cn(
    desktopSimpleDialogWidthPresets.md,
    "gap-4",
    desktopTaskDialogInsetClassName,
  ),
};

export const tagEditDialogSurfacePreset: ResponsiveDialogSurfacePreset = {
  mobileContentClassName: mobileTaskSheetContentClassName,
  desktopContentClassName: cn(
    "flex max-h-[min(50dvh,26rem,calc(100dvh-2rem))] min-h-0 w-[min(calc(100vw-1rem),32rem)] flex-col overflow-hidden rounded-[1.7rem] border-border/70 bg-panel/96",
    desktopTaskDialogInsetClassName,
  ),
};

export const anchoredPickerSurfacePreset: ResponsiveAnchoredSurfacePreset = {
  mobileMaxHeight: 320,
  mobileContentClassName: mobileTaskSheetContentClassName,
  desktopContentClassName:
    "flex max-h-[min(50dvh,22rem)] min-h-0 w-[min(calc(100vw-2rem),20rem)] flex-col p-3",
  desktopAlign: "start",
  desktopSide: "top",
};
