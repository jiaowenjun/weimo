"use client";

import { useEffect, useRef, useState } from "react";
import { Menu, Plus, Search } from "lucide-react";

import { Button } from "@/shared/ui/button";
import { smallIconButtonVariants } from "@/shared/ui/interactive-styles";
import { ResponsiveDialog } from "@/shared/ui/responsive-dialog";
import { MemoDateFilterPanel } from "@/features/workspace/filters/components/memo-date-filter-panel";
import { MemoSearchField } from "@/features/workspace/filters/components/memo-search-field";
import {
  WORKSPACE_HEADER_DESKTOP_MIN_HEIGHT_CLASS,
  WORKSPACE_HEADER_MOBILE_PADDING_CLASS,
} from "@/features/workspace/layout/workspace-header";
import { cn } from "@/infra/utils/cn";
import type { MemoDateFilterMode } from "@/features/workspace/store/filter.store";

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

  const filterDialogContent = (
    <div className="space-y-4">
      <MemoSearchField
        inputRef={mobileSearchInputRef}
        value={searchValue}
        onChange={onSearchChange}
        onClear={onClearSearch}
        placeholder="搜索笔记"
      />
      <MemoDateFilterPanel
        dateMode={dateMode}
        dateValue={dateValue}
        dateLabel={dateLabel}
        onDateModeChange={onDateModeChange}
        onDateValueChange={onDateValueChange}
        onClearDateFilter={onClearDateFilter}
      />
    </div>
  );

  return (
    <>
      <header
        className={cn(
          "border-b border-border/70 bg-panel/84 lg:px-6 lg:py-0",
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

          <div className="ml-auto flex items-center gap-2">
            <Button
              variant="ghost"
              size="icon"
              className={cn(
                "relative",
                smallIconButtonVariants({
                  tone: hasComposerDraft ? "active" : "default",
                }),
              )}
              onClick={onOpenComposer}
              aria-label="新建笔记"
            >
              <Plus />
              {hasComposerDraft ? (
                <span className="absolute top-2.5 right-2.5 h-1.5 w-1.5 rounded-full bg-primary" />
              ) : null}
            </Button>
            <Button
              variant="ghost"
              size="icon"
              className={cn(
                "relative",
                smallIconButtonVariants({
                  tone: hasSearch || hasDateFilter ? "active" : "default",
                }),
              )}
              onClick={() => setMobileSearchOpen(true)}
              aria-label="搜索与筛选"
            >
              <Search />
              {hasSearch || hasDateFilter ? (
                <span className="absolute top-2.5 right-2.5 h-1.5 w-1.5 rounded-full bg-primary" />
              ) : null}
            </Button>
          </div>
        </div>
      </header>

      <ResponsiveDialog
        open={mobileSearchOpen}
        onOpenChange={setMobileSearchOpen}
        title="搜索与筛选"
        description="按关键词或日期筛选当前列表中的笔记。"
        mobileContentClassName="gap-2"
        desktopContentClassName="w-[min(92vw,28rem)] gap-4 p-5"
        hideDesktopCloseButton
      >
        {filterDialogContent}
      </ResponsiveDialog>
    </>
  );
}
