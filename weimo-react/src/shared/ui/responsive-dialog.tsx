"use client";

import type { ReactNode } from "react";

import {
  ResponsiveModalSurface,
  type ResponsiveModalSurfaceProps,
} from "@/shared/ui/responsive-modal-surface";

export interface ResponsiveDialogProps
  extends Omit<
    ResponsiveModalSurfaceProps,
    "hideMobileHeader" | "hideDesktopHeader"
  > {
  children: ReactNode;
}

export function ResponsiveDialog({
  open,
  onOpenChange,
  title,
  description,
  children,
  mobileMaxHeight,
  mobileContentClassName,
  desktopContentClassName,
  hideDesktopCloseButton = false,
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
      mobileMaxHeight={mobileMaxHeight}
      mobileContentClassName={mobileContentClassName}
      desktopContentClassName={desktopContentClassName}
      hideDesktopCloseButton={hideDesktopCloseButton}
      titleClassName={titleClassName}
      descriptionClassName={descriptionClassName}
      topBarAction={topBarAction}
    >
      {children}
    </ResponsiveModalSurface>
  );
}
