"use client";

import * as React from "react";

import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/shared/ui/dropdown-menu";
import { Sheet, SheetContent, SheetTitle, SheetTrigger } from "@/shared/ui/sheet";
import { createSheetSlidePreset } from "@/shared/motion/presets";
import { cn } from "@/infra/utils/cn";
import { popupMenuItemVariants } from "@/shared/ui/popup-styles";

const bottomSheetMotion = createSheetSlidePreset("bottom");

export interface ActionMenuItem {
  key: string;
  label: React.ReactNode;
  icon?: React.ReactNode;
  tone?: "default" | "destructive";
  onSelect: () => void;
}

interface ResponsiveActionMenuProps {
  items: ActionMenuItem[];
  trigger: React.ReactNode;
  /** When true, renders a bottom Sheet instead of a DropdownMenu. */
  useSheet: boolean;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}

export function ResponsiveActionMenu({
  items,
  trigger,
  useSheet,
  open,
  onOpenChange,
}: ResponsiveActionMenuProps) {
  if (useSheet) {
    return (
      <Sheet open={open} onOpenChange={onOpenChange}>
        <SheetTrigger asChild>{trigger}</SheetTrigger>
        <SheetContent
          side="bottom"
          hideCloseButton
          motionPreset={bottomSheetMotion}
          className="box-border flex flex-col gap-1 rounded-t-[1.75rem] p-2 pb-[calc(env(safe-area-inset-bottom,0px)+0.5rem)]"
        >
          <SheetTitle className="sr-only">操作</SheetTitle>
          <div className="mx-auto mb-1 mt-1 h-1 w-8 shrink-0 rounded-full bg-border/60" />
          {items.map((item) => (
            <button
              key={item.key}
              type="button"
              className={cn(
                popupMenuItemVariants({ tone: item.tone }),
                "w-full",
              )}
              onClick={() => {
                item.onSelect();
                onOpenChange?.(false);
              }}
            >
              {item.icon}
              {item.label}
            </button>
          ))}
        </SheetContent>
      </Sheet>
    );
  }

  return (
    <DropdownMenu modal={false} open={open} onOpenChange={onOpenChange}>
      <DropdownMenuTrigger asChild>{trigger}</DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-44">
        {items.map((item) => (
          <DropdownMenuItem
            key={item.key}
            tone={item.tone}
            onClick={item.onSelect}
          >
            {item.icon}
            {item.label}
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
