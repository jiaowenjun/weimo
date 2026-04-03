"use client";

import type { ComponentPropsWithoutRef, ReactElement, ReactNode } from "react";

import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";
import type { ModalTopBarAction } from "@/shared/ui/modal-top-bar";
import { Popover, PopoverAnchor, PopoverContent } from "@/shared/ui/popover";
import { ResponsiveBottomSheet } from "@/shared/ui/responsive-sheet-content";
import type { ResponsiveAnchoredSurfacePreset } from "@/shared/ui/surface-preset-types";
import { cn } from "@/infra/utils/cn";

type PopoverContentProps = ComponentPropsWithoutRef<typeof PopoverContent>;

export interface ResponsiveAnchoredSurfaceProps {
  anchor: ReactElement;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  children: ReactNode;
  surfacePreset?: ResponsiveAnchoredSurfacePreset;
  mobileMaxHeight?: number;
  mobileContentClassName?: string;
  mobileTopBarAction?: ModalTopBarAction;
  desktopContentClassName?: string;
  desktopAlign?: PopoverContentProps["align"];
  desktopSide?: PopoverContentProps["side"];
  desktopSideOffset?: PopoverContentProps["sideOffset"];
  desktopKind?: PopoverContentProps["kind"];
}

export function ResponsiveAnchoredSurface({
  anchor,
  open,
  onOpenChange,
  title,
  children,
  surfacePreset,
  mobileMaxHeight,
  mobileContentClassName,
  mobileTopBarAction,
  desktopContentClassName,
  desktopAlign = "center",
  desktopSide = "bottom",
  desktopSideOffset = 8,
  desktopKind = "form",
}: ResponsiveAnchoredSurfaceProps) {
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
  const resolvedDesktopAlign = surfacePreset?.desktopAlign ?? desktopAlign;
  const resolvedDesktopSide = surfacePreset?.desktopSide ?? desktopSide;
  const resolvedDesktopSideOffset =
    surfacePreset?.desktopSideOffset ?? desktopSideOffset;
  const resolvedDesktopKind = surfacePreset?.desktopKind ?? desktopKind;

  if (prefersTouchSurface) {
    return (
      <>
        {anchor}
        <ResponsiveBottomSheet
          open={open}
          onOpenChange={onOpenChange}
          title={title}
          maxHeight={resolvedMobileMaxHeight}
          className={resolvedMobileContentClassName}
          topBarAction={mobileTopBarAction}
        >
          {children}
        </ResponsiveBottomSheet>
      </>
    );
  }

  return (
    <Popover open={open} onOpenChange={onOpenChange}>
      <PopoverAnchor asChild>{anchor}</PopoverAnchor>
      <PopoverContent
        aria-label={title}
        align={resolvedDesktopAlign}
        side={resolvedDesktopSide}
        sideOffset={resolvedDesktopSideOffset}
        kind={resolvedDesktopKind}
        className={resolvedDesktopContentClassName}
      >
        {children}
      </PopoverContent>
    </Popover>
  );
}
