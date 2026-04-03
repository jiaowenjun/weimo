"use client";

import type { ReactNode } from "react";

import { ResponsiveModalSurface } from "@/shared/ui/responsive-modal-surface";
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
  return (
    <ResponsiveModalSurface
      open={open}
      onOpenChange={onOpenChange}
      title={title}
      description={description}
      hideMobileHeader
      hideDesktopHeader
      hideDesktopCloseButton
      mobileContentClassName={cn("px-4 pb-4 pt-2", mobileContentClassName)}
      desktopContentClassName={cn(
        "!flex min-h-0 !flex-col max-h-[calc(100dvh-1rem)] w-[min(calc(100vw-1rem),44rem)] overflow-hidden rounded-[1.75rem] border-border/70 bg-panel/96 px-4 pb-4 pt-2 lg:px-5 lg:pb-5 lg:pt-2",
        desktopContentClassName,
      )}
    >
      <div
        data-testid="responsive-editor-overlay-body"
        className="flex min-h-0 flex-1 flex-col"
      >
        {children}
      </div>
    </ResponsiveModalSurface>
  );
}
