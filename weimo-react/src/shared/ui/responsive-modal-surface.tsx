"use client";

import type { ReactNode } from "react";

import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";
import { ModalTopBar, type ModalTopBarAction } from "@/shared/ui/modal-top-bar";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/shared/ui/dialog";
import { ResponsiveBottomSheet } from "@/shared/ui/responsive-sheet-content";
import { cn } from "@/infra/utils/cn";

export interface ResponsiveModalSurfaceProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description?: string;
  children: ReactNode;
  mobileMaxHeight?: number;
  mobileContentClassName?: string;
  desktopContentClassName?: string;
  hideDesktopCloseButton?: boolean;
  titleClassName?: string;
  descriptionClassName?: string;
  hideMobileHeader?: boolean;
  hideDesktopHeader?: boolean;
  topBarAction?: ModalTopBarAction;
}

export function ResponsiveModalSurface({
  open,
  onOpenChange,
  title,
  description,
  children,
  mobileMaxHeight,
  mobileContentClassName,
  desktopContentClassName,
  titleClassName,
  descriptionClassName,
  hideMobileHeader = false,
  hideDesktopHeader = false,
  topBarAction,
}: ResponsiveModalSurfaceProps) {
  const { prefersTouchSurface } = useDeviceCapabilities();

  if (prefersTouchSurface) {
    return (
      <ResponsiveBottomSheet
        open={open}
        onOpenChange={onOpenChange}
        title={title}
        description={description}
        maxHeight={mobileMaxHeight}
        className={mobileContentClassName}
        titleClassName={titleClassName}
        descriptionClassName={descriptionClassName}
        hideHeader={hideMobileHeader}
        topBarAction={topBarAction}
      >
        {children}
      </ResponsiveBottomSheet>
    );
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        hideCloseButton
        className={desktopContentClassName}
      >
        {hideDesktopHeader ? (
          <>
            <DialogTitle className="sr-only">{title}</DialogTitle>
            {description ? (
              <DialogDescription className="sr-only">{description}</DialogDescription>
            ) : null}
          </>
        ) : (
          <>
            <ModalTopBar
              onClose={() => onOpenChange(false)}
              action={topBarAction}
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
            />
            {description ? (
              <DialogDescription
                className={cn(
                  "text-center",
                  descriptionClassName,
                )}
              >
                {description}
              </DialogDescription>
            ) : null}
          </>
        )}
        {children}
      </DialogContent>
    </Dialog>
  );
}
