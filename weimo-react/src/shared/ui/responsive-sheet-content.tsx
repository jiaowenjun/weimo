"use client";

import * as React from "react";

import { Sheet, SheetContent, SheetTitle } from "@/shared/ui/sheet";
import { createSheetSlidePreset } from "@/shared/motion/presets";
import { useKeyboardAvoidance } from "@/shared/hooks/use-keyboard-avoidance";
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
 * padding, and a sensible max-height.  Uses `visualViewport` when available so
 * the sheet shrinks above the iOS software keyboard.
 */
export function ResponsiveBottomSheet({
  open,
  onOpenChange,
  title,
  maxHeight,
  className,
  children,
}: ResponsiveBottomSheetProps) {
  const { availableHeight } = useKeyboardAvoidance(open);

  const fromViewport =
    availableHeight != null ? Math.max(120, availableHeight - 24) : null;

  const effectiveMaxPx =
    maxHeight != null && fromViewport != null
      ? Math.min(maxHeight, fromViewport)
      : (maxHeight ?? fromViewport);

  return (
    <Sheet open={open} onOpenChange={onOpenChange}>
      <SheetContent
        side="bottom"
        hideCloseButton
        motionPreset={bottomSheetMotion}
        className={cn(
          "box-border flex max-h-[70dvh] min-w-0 w-full max-w-[100vw] flex-col overflow-hidden rounded-t-[1.75rem] p-4 pb-[calc(env(safe-area-inset-bottom,0px)+1rem)]",
          className,
        )}
        style={
          effectiveMaxPx != null
            ? { maxHeight: `${effectiveMaxPx}px` }
            : undefined
        }
      >
        <SheetTitle className="sr-only">{title}</SheetTitle>
        <div className="mx-auto mb-3 h-1 w-8 shrink-0 rounded-full bg-border/60" />
        <div className="flex min-h-0 flex-1 flex-col overflow-y-auto overflow-x-hidden">
          {children}
        </div>
      </SheetContent>
    </Sheet>
  );
}
