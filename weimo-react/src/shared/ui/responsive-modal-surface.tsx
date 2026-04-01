"use client";

import type { ReactNode } from "react";

import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";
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
  hideDesktopCloseButton = false,
  titleClassName,
  descriptionClassName,
  hideMobileHeader = false,
  hideDesktopHeader = false,
}: ResponsiveModalSurfaceProps) {
  const { prefersTouchSurface } = useDeviceCapabilities();

  if (prefersTouchSurface) {
    return (
      <ResponsiveBottomSheet
        open={open}
        onOpenChange={onOpenChange}
        title={title}
        maxHeight={mobileMaxHeight}
        className={mobileContentClassName}
      >
        {hideMobileHeader ? (
          description ? <p className="sr-only">{description}</p> : null
        ) : (
          <div className="space-y-1 px-2">
            <p
              className={cn(
                "text-lg font-semibold tracking-[-0.03em] text-foreground",
                titleClassName,
              )}
            >
              {title}
            </p>
            {description ? (
              <p
                className={cn(
                  "text-sm leading-6 text-muted-foreground",
                  descriptionClassName,
                )}
              >
                {description}
              </p>
            ) : null}
          </div>
        )}
        <div className={cn(!hideMobileHeader && "mt-4")}>{children}</div>
      </ResponsiveBottomSheet>
    );
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        hideCloseButton={hideDesktopCloseButton}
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
            <DialogTitle
              className={cn(
                "pr-8 text-lg font-semibold tracking-[-0.03em] text-foreground",
                titleClassName,
              )}
            >
              {title}
            </DialogTitle>
            {description ? (
              <DialogDescription
                className={cn(
                  "pr-8",
                  !hideDesktopCloseButton && "-mt-2",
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
