"use client";

import type { ReactNode } from "react";

import { ResponsiveModalSurface } from "@/shared/ui/responsive-modal-surface";
import type { ModalTopBarAction } from "@/shared/ui/modal-top-bar";
import {
  editorOverlaySurfacePreset,
  type ResponsiveEditorOverlaySurfacePreset,
} from "@/shared/ui/editor-surface-presets";

interface ResponsiveEditorOverlayProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description?: string;
  children: ReactNode;
  surfacePreset?: ResponsiveEditorOverlaySurfacePreset;
  topBarAction?: ModalTopBarAction;
}

export function ResponsiveEditorOverlay({
  open,
  onOpenChange,
  title,
  description,
  children,
  surfacePreset = editorOverlaySurfacePreset,
  topBarAction,
}: ResponsiveEditorOverlayProps) {
  return (
    <ResponsiveModalSurface
      open={open}
      onOpenChange={onOpenChange}
      title={title}
      description={description}
      surfacePreset={surfacePreset}
      topBarAction={topBarAction}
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
