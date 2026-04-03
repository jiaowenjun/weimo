import { cn } from "@/infra/utils/cn";
import { desktopTaskDialogInsetClassName } from "@/shared/ui/responsive-surface-presets";
import type { ResponsiveEditorOverlaySurfacePreset } from "@/shared/ui/surface-preset-types";

export type { ResponsiveEditorOverlaySurfacePreset } from "@/shared/ui/surface-preset-types";

export type EditorViewportVariant =
  | "composer-inline"
  | "composer-dialog"
  | "editor";

const editorOverlayBaseSurfacePreset: ResponsiveEditorOverlaySurfacePreset = {
  mobileContentClassName: "px-4 pb-4 pt-2",
  desktopContentClassName: cn(
    "!flex min-h-0 !flex-col max-h-[calc(100dvh-1rem)] w-[min(calc(100vw-1rem),44rem)] overflow-hidden rounded-[1.75rem] border-border/70 bg-panel/96",
    desktopTaskDialogInsetClassName,
  ),
};

export const editorOverlaySurfacePresets = {
  default: editorOverlayBaseSurfacePreset,
  compact: {
    mobileContentClassName: editorOverlayBaseSurfacePreset.mobileContentClassName,
    desktopContentClassName: cn(
      editorOverlayBaseSurfacePreset.desktopContentClassName,
      "max-lg:top-[3%] max-lg:translate-y-0 max-lg:max-h-[52dvh] max-lg:min-h-0 max-lg:flex max-lg:flex-col",
    ),
  },
} as const;

export const editorOverlaySurfacePreset = editorOverlaySurfacePresets.default;

export const editorViewportHeightPresets = {
  "composer-inline": {
    collapsedClassName: "min-h-[44px]",
    expandedClassName: "min-h-[120px] max-h-[min(42dvh,22rem)]",
  },
  "composer-dialog": {
    className:
      "min-h-[160px] max-h-[min(55dvh,30rem)] max-lg:min-h-[100px] max-lg:max-h-[min(28dvh,14rem)]",
  },
  editor: {
    className:
      "min-h-[220px] max-h-[min(60dvh,34rem)] max-lg:min-h-[100px] max-lg:max-h-[min(28dvh,14rem)]",
  },
} as const;

export function resolveEditorViewportHeightClass(
  variant: EditorViewportVariant,
  showControls: boolean,
) {
  if (variant === "composer-inline") {
    return showControls
      ? editorViewportHeightPresets["composer-inline"].expandedClassName
      : editorViewportHeightPresets["composer-inline"].collapsedClassName;
  }

  return editorViewportHeightPresets[variant].className;
}
