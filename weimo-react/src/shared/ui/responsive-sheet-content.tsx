"use client";

import * as React from "react";

import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetTitle,
} from "@/shared/ui/sheet";
import { createSheetSlidePreset } from "@/shared/motion/presets";
import { useKeyboardAvoidance } from "@/shared/hooks/use-keyboard-avoidance";
import { ModalTopBar, type ModalTopBarAction } from "@/shared/ui/modal-top-bar";
import { cn } from "@/infra/utils/cn";

const bottomSheetMotion = createSheetSlidePreset("bottom");

/** 1rem — 内容与键盘顶之间的留白 */
const KEYBOARD_CONTENT_GAP_PX = 16;

interface ResponsiveBottomSheetProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description?: string;
  /** Maximum height in px.  Falls back to 70dvh if not provided. */
  maxHeight?: number;
  className?: string;
  titleClassName?: string;
  descriptionClassName?: string;
  hideHeader?: boolean;
  topBarAction?: ModalTopBarAction;
  children: React.ReactNode;
}

/**
 * A thin wrapper around `Sheet side="bottom"` that adds standard mobile
 * bottom-sheet chrome: rounded top corners, safe-area bottom
 * padding, and a sensible max-height.  Uses `visualViewport` when available so
 * content stays above the iOS software keyboard; extra bottom padding keeps
 * `bg-panel` filling the space down to the layout bottom for a seamless look.
 */
export function ResponsiveBottomSheet({
  open,
  onOpenChange,
  title,
  description,
  maxHeight,
  className,
  titleClassName,
  descriptionClassName,
  hideHeader = false,
  topBarAction,
  children,
}: ResponsiveBottomSheetProps) {
  const { availableHeight, keyboardInsetBottom } = useKeyboardAvoidance(open);

  const fromViewport =
    availableHeight != null ? Math.max(120, availableHeight - 24) : null;

  const effectiveMaxPx =
    maxHeight != null && fromViewport != null
      ? Math.min(maxHeight, fromViewport)
      : (maxHeight ?? fromViewport);

  const keyboardOpen = keyboardInsetBottom > 0;

  const contentPaddingBottomPx = keyboardOpen
    ? keyboardInsetBottom + KEYBOARD_CONTENT_GAP_PX
    : undefined;

  const totalMaxPx =
    effectiveMaxPx != null && keyboardOpen
      ? effectiveMaxPx + keyboardInsetBottom
      : effectiveMaxPx;

  return (
    <Sheet open={open} onOpenChange={onOpenChange}>
      <SheetContent
        side="bottom"
        hideCloseButton
        motionPreset={bottomSheetMotion}
        className={cn(
          "box-border flex min-w-0 w-full max-w-[100vw] flex-col overflow-hidden rounded-t-[1.75rem] px-4 pt-2 transition-[max-height,padding-bottom] duration-200 ease-out",
          keyboardOpen ? "max-h-dvh" : "max-h-[70dvh] pb-[calc(env(safe-area-inset-bottom,0px)+1rem)]",
          className,
        )}
        style={{
          ...(totalMaxPx != null ? { maxHeight: `${totalMaxPx}px` } : {}),
          ...(contentPaddingBottomPx != null
            ? { paddingBottom: `${contentPaddingBottomPx}px` }
            : {}),
        }}
      >
        {hideHeader ? (
          <>
            <SheetTitle className="sr-only">{title}</SheetTitle>
            {description ? (
              <SheetDescription className="sr-only">{description}</SheetDescription>
            ) : null}
          </>
        ) : (
          <>
            <ModalTopBar
              onClose={() => onOpenChange(false)}
              action={topBarAction}
              title={
                <SheetTitle
                  className={cn(
                    "truncate text-sm font-medium tracking-[-0.02em] text-foreground",
                    titleClassName,
                  )}
                >
                  {title}
                </SheetTitle>
              }
            />
            {description ? (
              <SheetDescription
                className={cn(
                  "mt-2 px-1 text-center text-sm leading-6 text-muted-foreground",
                  descriptionClassName,
                )}
              >
                {description}
              </SheetDescription>
            ) : null}
          </>
        )}
        <div
          className={cn(
            "flex min-h-0 flex-1 flex-col overflow-y-auto overflow-x-hidden px-2",
            hideHeader ? "py-2" : "pb-2 pt-2",
          )}
        >
          {children}
        </div>
      </SheetContent>
    </Sheet>
  );
}
