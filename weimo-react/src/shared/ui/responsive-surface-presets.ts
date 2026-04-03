import { cn } from "@/infra/utils/cn";

export const mobileTaskSheetPreset = {
  contentClassName: "gap-2",
} as const;

export const desktopSimpleDialogWidthPresets = {
  sm: "w-[min(92vw,26rem)]",
  md: "w-[min(92vw,28rem)]",
} as const;

export const desktopTaskDialogInsetClassName = "px-5 pb-5 pt-2";

export const desktopFilterDialogPreset = {
  contentClassName: cn(
    desktopSimpleDialogWidthPresets.md,
    "gap-4",
    desktopTaskDialogInsetClassName,
  ),
} as const;

export const desktopTagEditDialogPreset = {
  contentClassName: cn(
    "flex max-h-[min(50dvh,26rem,calc(100dvh-2rem))] min-h-0 w-[min(calc(100vw-1rem),32rem)] flex-col overflow-hidden rounded-[1.7rem] border-border/70 bg-panel/96",
    desktopTaskDialogInsetClassName,
  ),
} as const;

export const anchoredPickerSurfacePreset = {
  mobileContentClassName: mobileTaskSheetPreset.contentClassName,
  desktopContentClassName:
    "flex max-h-[min(50dvh,22rem)] min-h-0 w-[min(calc(100vw-2rem),20rem)] flex-col p-3",
  desktopAlign: "start" as const,
  desktopSide: "top" as const,
} as const;
