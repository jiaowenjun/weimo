"use client";

import type { ReactNode } from "react";

import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";
import { ModalSurfaceChrome } from "@/shared/ui/modal-surface-chrome";
import {
  modalTopBarIconButtonClassNameDesktop,
  type ModalTopBarAction,
} from "@/shared/ui/modal-top-bar";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/shared/ui/dialog";
import { ResponsiveBottomSheet } from "@/shared/ui/responsive-sheet-content";
import type { ResponsiveModalSurfacePreset } from "@/shared/ui/surface-preset-types";
import { cn } from "@/infra/utils/cn";

export interface ResponsiveModalSurfaceProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description?: string;
  children: ReactNode;
  surfacePreset?: ResponsiveModalSurfacePreset;
  mobileMaxHeight?: number;
  mobileContentClassName?: string;
  desktopContentClassName?: string;
  titleClassName?: string;
  descriptionClassName?: string;
  topBarAction?: ModalTopBarAction;
  /** Hide the title-bar X when the surface already provides dismissal (e.g. Cancel). */
  hideTopBarClose?: boolean;
}

/** Internal responsive task-surface assembly for dialog and bottom-sheet wrappers. */
export function ResponsiveModalSurface({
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
  hideTopBarClose,
}: ResponsiveModalSurfaceProps) {
  const { prefersTouchSurface } = useDeviceCapabilities();
  const resolvedMobileMaxHeight =
    surfacePreset?.mobileMaxHeight ?? mobileMaxHeight;
  const resolvedMobileContentClassName = cn(
    surfacePreset?.mobileContentClassName,
    mobileContentClassName,
  );
  const resolvedDesktopContentClassName = cn(
    surfacePreset?.desktopContentClassName,
    desktopContentClassName,
  );

  if (prefersTouchSurface) {
    return (
      <ResponsiveBottomSheet
        open={open}
        onOpenChange={onOpenChange}
        title={title}
        description={description}
        maxHeight={resolvedMobileMaxHeight}
        className={resolvedMobileContentClassName}
        titleClassName={titleClassName}
        descriptionClassName={descriptionClassName}
        topBarAction={topBarAction}
        hideTopBarClose={hideTopBarClose}
      >
        {children}
      </ResponsiveBottomSheet>
    );
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        hideCloseButton
        className={resolvedDesktopContentClassName}
        {...(!description ? { "aria-describedby": undefined } : {})}
      >
        <ModalSurfaceChrome
          onClose={
            hideTopBarClose ? undefined : () => onOpenChange(false)
          }
          topBarAction={topBarAction}
          topBarIconButtonClassName={modalTopBarIconButtonClassNameDesktop}
          title={
            <DialogTitle
              className={cn(
                "truncate text-sm font-medium tracking-[-0.02em] text-foreground",
                titleClassName,
              )}
            >
              {title}
            </DialogTitle>
          }
          description={
            description ? (
              <DialogDescription
                className={cn(
                  "text-center",
                  descriptionClassName,
                )}
              >
                {description}
              </DialogDescription>
            ) : undefined
          }
        >
          {children}
        </ModalSurfaceChrome>
      </DialogContent>
    </Dialog>
  );
}
