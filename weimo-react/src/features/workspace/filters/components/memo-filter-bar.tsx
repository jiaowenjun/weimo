"use client";

import { useEffect, useRef, useState } from "react";
import { Menu } from "lucide-react";

import { Button } from "@/shared/ui/button";
import { smallIconButtonVariants } from "@/shared/ui/interactive-styles";
import { ResponsiveDialog } from "@/shared/ui/responsive-dialog";
import { MemoFilterBarActions } from "@/features/workspace/filters/components/memo-filter-bar-actions";
import { MemoFilterDialogContent } from "@/features/workspace/filters/components/memo-filter-dialog-content";
import {
  WORKSPACE_HEADER_DESKTOP_MIN_HEIGHT_CLASS,
  WORKSPACE_HEADER_MOBILE_PADDING_CLASS,
} from "@/features/workspace/layout/workspace-header";
import { WORKSPACE_PAGE_HEADER_SURFACE_CLASS_NAME } from "@/features/workspace/layout/workspace-layout-classes";
import { cn } from "@/infra/utils/cn";
import type { MemoDateFilterMode } from "@/features/workspace/store/filter.store";
import {
  desktopFilterDialogPreset,
  mobileTaskSheetPreset,
} from "@/shared/ui/responsive-surface-presets";

interface MemoFilterBarProps {
  searchValue: string;
  dateMode: MemoDateFilterMode;
  dateValue: string;
  dateLabel: string;
  showSidebarToggle: boolean;
  hasComposerDraft: boolean;
  onSearchChange: (value: string) => void;
  onClearSearch: () => void;
  onDateModeChange: (mode: MemoDateFilterMode) => void;
  onDateValueChange: (value: string) => void;
  onClearDateFilter: () => void;
  onOpenSidebar: () => void;
  onOpenComposer: () => void;
}

export function MemoFilterBar({
  searchValue,
  dateMode,
  dateValue,
  dateLabel,
  showSidebarToggle,
  hasComposerDraft,
  onSearchChange,
  onClearSearch,
  onDateModeChange,
  onDateValueChange,
  onClearDateFilter,
  onOpenSidebar,
  onOpenComposer,
}: MemoFilterBarProps) {
  const mobileSearchInputRef = useRef<HTMLInputElement>(null);
  const [mobileSearchOpen, setMobileSearchOpen] = useState(false);
  const hasSearch = searchValue.trim().length > 0;
  const hasDateFilter = dateLabel.length > 0;
  const hasActiveFilters = hasSearch || hasDateFilter;

  useEffect(() => {
    if (!mobileSearchOpen) {
      return;
    }

    const frame = window.requestAnimationFrame(() => {
      mobileSearchInputRef.current?.focus();
      mobileSearchInputRef.current?.select();
    });

    return () => {
      window.cancelAnimationFrame(frame);
    };
  }, [mobileSearchOpen]);

  return (
    <>
      <header
        className={cn(
          WORKSPACE_PAGE_HEADER_SURFACE_CLASS_NAME,
          WORKSPACE_HEADER_MOBILE_PADDING_CLASS,
        )}
      >
        <div
          className={cn(
            "flex flex-wrap items-center gap-3",
            WORKSPACE_HEADER_DESKTOP_MIN_HEIGHT_CLASS,
          )}
        >
          <div className="flex min-w-0 items-center gap-3">
            <Button
              variant="ghost"
              size="icon"
              className={cn(
                smallIconButtonVariants(),
                !showSidebarToggle && "lg:hidden",
              )}
              onClick={onOpenSidebar}
              aria-label="打开侧栏"
            >
              <Menu />
            </Button>
            <p className="text-lg font-semibold tracking-[-0.03em] text-foreground lg:text-xl">
              weimo
            </p>
          </div>

          <MemoFilterBarActions
            hasComposerDraft={hasComposerDraft}
            hasActiveFilters={hasActiveFilters}
            onOpenComposer={onOpenComposer}
            onOpenFilters={() => setMobileSearchOpen(true)}
          />
        </div>
      </header>

      <ResponsiveDialog
        open={mobileSearchOpen}
        onOpenChange={setMobileSearchOpen}
        title="搜索与筛选"
        description="按关键词或日期筛选当前列表中的笔记。"
        mobileContentClassName={mobileTaskSheetPreset.contentClassName}
        desktopContentClassName={desktopFilterDialogPreset.contentClassName}
        topBarAction={{
          ariaLabel: "完成筛选",
          onAction: () => setMobileSearchOpen(false),
        }}
      >
        <MemoFilterDialogContent
          searchInputRef={mobileSearchInputRef}
          searchValue={searchValue}
          dateMode={dateMode}
          dateValue={dateValue}
          dateLabel={dateLabel}
          onSearchChange={onSearchChange}
          onClearSearch={onClearSearch}
          onDateModeChange={onDateModeChange}
          onDateValueChange={onDateValueChange}
          onClearDateFilter={onClearDateFilter}
        />
      </ResponsiveDialog>
    </>
  );
}
