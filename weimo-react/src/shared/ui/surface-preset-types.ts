export interface ResponsiveModalSurfacePreset {
  mobileMaxHeight?: number;
  mobileContentClassName?: string;
  desktopContentClassName?: string;
}

export type ResponsiveDialogSurfacePreset = ResponsiveModalSurfacePreset;

export type ResponsiveEditorOverlaySurfacePreset = ResponsiveModalSurfacePreset;

export interface ResponsiveAnchoredSurfacePreset
  extends ResponsiveModalSurfacePreset {
  desktopAlign?: "start" | "center" | "end";
  desktopSide?: "top" | "right" | "bottom" | "left";
  desktopSideOffset?: number;
  desktopKind?: "menu" | "form" | "suggestion";
}
