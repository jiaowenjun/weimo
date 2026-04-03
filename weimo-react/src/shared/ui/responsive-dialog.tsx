"use client";

import type { ReactNode } from "react";

import {
  ResponsiveModalSurface,
  type ResponsiveModalSurfaceProps,
} from "@/shared/ui/responsive-modal-surface";
import type { ResponsiveDialogSurfacePreset } from "@/shared/ui/surface-preset-types";

export interface ResponsiveDialogProps
  extends Omit<ResponsiveModalSurfaceProps, "surfacePreset"> {
  surfacePreset?: ResponsiveDialogSurfacePreset;
  children: ReactNode;
}

export function ResponsiveDialog({
  open,
  onOpenChange,
  title,
  description,
  children,
  surfacePreset,
  mobileMaxHeight,
  mobileContentClassName,
  desktopContentClassName,
  titleClassName,
  descriptionClassName,
  topBarAction,
}: ResponsiveDialogProps) {
  return (
    <ResponsiveModalSurface
      open={open}
      onOpenChange={onOpenChange}
      title={title}
      description={description}
      surfacePreset={surfacePreset}
      mobileMaxHeight={mobileMaxHeight}
      mobileContentClassName={mobileContentClassName}
      desktopContentClassName={desktopContentClassName}
      titleClassName={titleClassName}
      descriptionClassName={descriptionClassName}
      topBarAction={topBarAction}
    >
      {children}
    </ResponsiveModalSurface>
  );
}
