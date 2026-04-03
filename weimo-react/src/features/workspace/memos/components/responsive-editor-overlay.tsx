"use client";

import type { ReactNode } from "react";

import { ResponsiveModalSurface } from "@/shared/ui/responsive-modal-surface";
import type { ModalTopBarAction } from "@/shared/ui/modal-top-bar";
import { cn } from "@/infra/utils/cn";
import { editorOverlaySurfacePreset } from "@/shared/ui/responsive-surface-presets";

interface ResponsiveEditorOverlayProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description?: string;
  children: ReactNode;
  mobileContentClassName?: string;
  desktopContentClassName?: string;
  topBarAction?: ModalTopBarAction;
}

export function ResponsiveEditorOverlay({
  open,
  onOpenChange,
  title,
  description,
  children,
  mobileContentClassName,
  desktopContentClassName,
  topBarAction,
}: ResponsiveEditorOverlayProps) {
  return (
    <ResponsiveModalSurface
      open={open}
      onOpenChange={onOpenChange}
      title={title}
      description={description}
      topBarAction={topBarAction}
      mobileContentClassName={cn(
        editorOverlaySurfacePreset.mobileContentClassName,
        mobileContentClassName,
      )}
      desktopContentClassName={cn(
        editorOverlaySurfacePreset.desktopContentClassName,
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
