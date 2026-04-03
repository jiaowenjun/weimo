"use client";

import type { ComponentPropsWithoutRef, ReactElement, ReactNode } from "react";

import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";
import type { ModalTopBarAction } from "@/shared/ui/modal-top-bar";
import { Popover, PopoverAnchor, PopoverContent } from "@/shared/ui/popover";
import { ResponsiveBottomSheet } from "@/shared/ui/responsive-sheet-content";

type PopoverContentProps = ComponentPropsWithoutRef<typeof PopoverContent>;

export interface ResponsiveAnchoredSurfaceProps {
  anchor: ReactElement;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  children: ReactNode;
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

  if (prefersTouchSurface) {
    return (
      <>
        {anchor}
        <ResponsiveBottomSheet
          open={open}
          onOpenChange={onOpenChange}
          title={title}
          maxHeight={mobileMaxHeight}
          className={mobileContentClassName}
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
        align={desktopAlign}
        side={desktopSide}
        sideOffset={desktopSideOffset}
        kind={desktopKind}
        className={desktopContentClassName}
      >
        {children}
      </PopoverContent>
    </Popover>
  );
}
