"use client";

import type { ReactNode } from "react";

import type { ModalTopBarAction } from "@/shared/ui/modal-top-bar";
import { ResponsiveModalSurface } from "@/shared/ui/responsive-modal-surface";
import type { ResponsiveDialogSurfacePreset } from "@/shared/ui/surface-preset-types";

export interface ResponsiveDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description?: string;
  surfacePreset?: ResponsiveDialogSurfacePreset;
  titleClassName?: string;
  descriptionClassName?: string;
  topBarAction?: ModalTopBarAction;
  hideTopBarClose?: boolean;
  children: ReactNode;
}

export function ResponsiveDialog({
  open,
  onOpenChange,
  title,
  description,
  children,
  surfacePreset,
  titleClassName,
  descriptionClassName,
  topBarAction,
  hideTopBarClose,
}: ResponsiveDialogProps) {
  return (
    <ResponsiveModalSurface
      open={open}
      onOpenChange={onOpenChange}
      title={title}
      description={description}
      surfacePreset={surfacePreset}
      titleClassName={titleClassName}
      descriptionClassName={descriptionClassName}
      topBarAction={topBarAction}
      hideTopBarClose={hideTopBarClose}
    >
      {children}
    </ResponsiveModalSurface>
  );
}
