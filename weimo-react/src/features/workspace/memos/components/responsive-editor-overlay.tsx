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

interface ResponsiveEditorOverlayProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description: string;
  children: ReactNode;
  mobileContentClassName?: string;
  desktopContentClassName?: string;
}

export function ResponsiveEditorOverlay({
  open,
  onOpenChange,
  title,
  description,
  children,
  mobileContentClassName,
  desktopContentClassName,
}: ResponsiveEditorOverlayProps) {
  const { prefersTouchSurface } = useDeviceCapabilities();

  if (prefersTouchSurface) {
    return (
      <ResponsiveBottomSheet
        open={open}
        onOpenChange={onOpenChange}
        title={title}
        className={cn("p-4", mobileContentClassName)}
      >
        {children}
      </ResponsiveBottomSheet>
    );
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        hideCloseButton
        className={cn(
          "max-h-[calc(100dvh-1rem)] w-[min(calc(100vw-1rem),44rem)] overflow-hidden rounded-[1.75rem] border-border/70 bg-panel/96 p-4 lg:p-5",
          desktopContentClassName,
        )}
      >
        <DialogTitle className="sr-only">{title}</DialogTitle>
        <DialogDescription className="sr-only">{description}</DialogDescription>
        {children}
      </DialogContent>
    </Dialog>
  );
}
