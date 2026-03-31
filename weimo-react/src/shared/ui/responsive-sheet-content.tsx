"use client";

import * as React from "react";

import { Sheet, SheetContent, SheetTitle } from "@/shared/ui/sheet";
import { createSheetSlidePreset } from "@/shared/motion/presets";
import { cn } from "@/infra/utils/cn";

const bottomSheetMotion = createSheetSlidePreset("bottom");

interface ResponsiveBottomSheetProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  /** Maximum height in px.  Falls back to 70dvh if not provided. */
  maxHeight?: number;
  className?: string;
  children: React.ReactNode;
}

/**
 * A thin wrapper around `Sheet side="bottom"` that adds standard mobile
 * bottom-sheet chrome: rounded top corners, drag indicator, safe-area bottom
 * padding, and a sensible max-height.
 */
export function ResponsiveBottomSheet({
  open,
  onOpenChange,
  title,
  maxHeight,
  className,
  children,
}: ResponsiveBottomSheetProps) {
  return (
    <Sheet open={open} onOpenChange={onOpenChange}>
      <SheetContent
        side="bottom"
        hideCloseButton
        motionPreset={bottomSheetMotion}
        className={cn(
          "box-border flex max-h-[70dvh] flex-col overflow-hidden rounded-t-[1.75rem] p-4 pb-[calc(env(safe-area-inset-bottom,0px)+1rem)]",
          className,
        )}
        style={maxHeight != null ? { maxHeight: `${maxHeight}px` } : undefined}
      >
        <SheetTitle className="sr-only">{title}</SheetTitle>
        <div className="mx-auto mb-3 h-1 w-8 shrink-0 rounded-full bg-border/60" />
        {children}
      </SheetContent>
    </Sheet>
  );
}
