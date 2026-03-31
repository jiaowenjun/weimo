"use client";

import { useEffect, useRef, useState } from "react";
import { CalendarRange, Menu, Plus, Search, X } from "lucide-react";

import { Button } from "@/shared/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/shared/ui/dialog";
import {
  popupChipClassName,
  popupClearActionClassName,
  popupInsetSummaryClassName,
  popupSegmentedGroupClassName,
  popupTitleClassName,
  popupTitleRowClassName,
} from "@/shared/ui/popup-styles";
import { Popover, PopoverContent, PopoverTrigger } from "@/shared/ui/popover";
import { ResponsiveBottomSheet } from "@/shared/ui/responsive-sheet-content";
import { Input } from "@/shared/ui/input";
import {
  formatLocalDateInputValue,
  formatLocalMonthInputValue,
  formatLocalYearInputValue,
} from "@/features/workspace/filters/lib/date-filter";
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
  isCompactWorkspace: boolean;
  prefersTouchSurface: boolean;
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
  isCompactWorkspace,
  prefersTouchSurface,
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
  const [dateSheetOpen, setDateSheetOpen] = useState(false);
  const hasSearch = searchValue.trim().length > 0;
  const hasDateFilter = dateLabel.length > 0;

  useEffect(() => {
    if (!isCompactWorkspace) {
      setMobileSearchOpen(false);
    }
  }, [isCompactWorkspace]);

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

  const dateInput =
    dateMode === "day" ? (
      <Input
        type="date"
        value={dateValue}
        onChange={(event) => onDateValueChange(event.target.value)}
        className="h-11 border-border/80 bg-background/80"
      />
    ) : dateMode === "month" ? (
      <Input
        type="month"
        value={dateValue}
        onChange={(event) => onDateValueChange(event.target.value)}
        className="h-11 border-border/80 bg-background/80"
      />
    ) : (
      <Input
        type="text"
        inputMode="numeric"
        placeholder="2026"
        value={dateValue}
        onChange={(event) =>
          onDateValueChange(event.target.value.replace(/\D/g, "").slice(0, 4))
        }
        className="h-11 border-border/80 bg-background/80"
      />
    );

  const dateFilterBody = (
    <div className="space-y-4">
      <div className={popupTitleRowClassName}>
        <p className={popupTitleClassName}>日期筛选</p>
        {hasDateFilter ? (
          <button
            type="button"
            onClick={onClearDateFilter}
            className={popupClearActionClassName}
          >
            清空
          </button>
        ) : null}
      </div>

      <div className={popupSegmentedGroupClassName}>
        {([
          ["day", "按日"],
          ["month", "按月"],
          ["year", "按年"],
        ] as const).map(([mode, label]) => (
          <button
            key={mode}
            type="button"
            onClick={() => onDateModeChange(mode)}
            className={cn(
              "transition-interactive rounded-full px-3 py-2 text-xs font-medium",
              dateMode === mode
                ? "bg-foreground text-background"
                : "text-muted-foreground hover:text-foreground",
            )}
          >
            {label}
          </button>
        ))}
      </div>

      <div className="space-y-3">
        {dateInput}
        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={() => {
              onDateModeChange("day");
              onDateValueChange(formatLocalDateInputValue());
            }}
            className={popupChipClassName}
          >
            今天
          </button>
          <button
            type="button"
            onClick={() => {
              onDateModeChange("month");
              onDateValueChange(formatLocalMonthInputValue());
            }}
            className={popupChipClassName}
          >
            本月
          </button>
          <button
            type="button"
            onClick={() => {
              onDateModeChange("year");
              onDateValueChange(formatLocalYearInputValue());
            }}
            className={popupChipClassName}
          >
            今年
          </button>
        </div>
      </div>

      {hasDateFilter ? (
        <div className={popupInsetSummaryClassName}>
          <span className="inline-flex items-center gap-2 text-foreground">
            <CalendarRange className="h-4 w-4 text-muted-foreground" />
            {dateLabel}
          </span>
        </div>
      ) : null}
    </div>
  );

  function renderDateFilterTrigger(triggerClassName: string) {
    if (prefersTouchSurface) {
      return (
        <button
          type="button"
          className={cn(
            triggerClassName,
            hasDateFilter && "bg-background text-foreground",
          )}
          aria-label="设置日期筛选"
          onClick={() => setDateSheetOpen(true)}
        >
          <CalendarRange className="h-4 w-4" />
          {hasDateFilter ? (
            <span className="absolute top-1 right-1 h-1.5 w-1.5 rounded-full bg-primary" />
          ) : null}
        </button>
      );
    }

    return (
      <Popover>
        <PopoverTrigger asChild>
          <button
            type="button"
            className={cn(
              triggerClassName,
              hasDateFilter && "bg-background text-foreground",
            )}
            aria-label="设置日期筛选"
          >
            <CalendarRange className="h-4 w-4" />
            {hasDateFilter ? (
              <span className="absolute top-1 right-1 h-1.5 w-1.5 rounded-full bg-primary" />
            ) : null}
          </button>
        </PopoverTrigger>
        <PopoverContent align="end" className="w-[min(92vw,22rem)]">
          {dateFilterBody}
        </PopoverContent>
      </Popover>
    );
  }

  const showInlineSearch = !isCompactWorkspace;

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
              className={cn("shrink-0", !showSidebarToggle && "lg:hidden")}
              onClick={onOpenSidebar}
              aria-label="打开侧栏"
            >
              <Menu />
            </Button>
            <p className="text-lg font-semibold tracking-[-0.03em] text-foreground lg:text-xl">
              weimo
            </p>
          </div>

          {showInlineSearch ? (
            <div className="ml-auto min-w-0 flex flex-1 justify-end">
              <div className="flex h-11 w-full max-w-[16rem] min-w-0 items-center rounded-full border border-border/70 bg-panel-soft/82 px-3 shadow-[inset_0_1px_0_rgba(255,255,255,0.18)]">
                <Search className="h-4 w-4 shrink-0 text-muted-foreground" />
                <Input
                  value={searchValue}
                  onChange={(event) => onSearchChange(event.target.value)}
                  placeholder="搜索"
                  aria-label="搜索笔记"
                  className="h-full min-w-0 flex-1 border-none bg-transparent px-3 text-sm shadow-none focus-visible:ring-0"
                />
                {hasSearch ? (
                  <button
                    type="button"
                    onClick={onClearSearch}
                    className="transition-interactive flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-muted-foreground hover:bg-background hover:text-foreground"
                    aria-label="清空搜索"
                  >
                    <X className="h-4 w-4" />
                  </button>
                ) : null}
                {renderDateFilterTrigger(
                  "transition-interactive relative ml-1 flex h-8 w-8 shrink-0 items-center justify-center rounded-full text-muted-foreground hover:bg-background hover:text-foreground",
                )}
              </div>
            </div>
          ) : (
            <div className="ml-auto flex items-center gap-2">
              <Button
                variant="ghost"
                size="icon"
                className={cn(
                  "relative shrink-0",
                  hasComposerDraft && "bg-background text-foreground hover:bg-background",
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
                  "relative shrink-0",
                  hasSearch && "bg-background text-foreground hover:bg-background",
                )}
                onClick={() => setMobileSearchOpen(true)}
                aria-label="打开搜索"
              >
                <Search />
                {hasSearch ? (
                  <span className="absolute top-2.5 right-2.5 h-1.5 w-1.5 rounded-full bg-primary" />
                ) : null}
              </Button>
              <div>
                {renderDateFilterTrigger(
                  "transition-interactive relative flex h-9 w-9 shrink-0 items-center justify-center rounded-full text-muted-foreground hover:bg-background hover:text-foreground",
                )}
              </div>
            </div>
          )}
        </div>

        <Dialog open={mobileSearchOpen} onOpenChange={setMobileSearchOpen}>
          <DialogContent className="w-[min(calc(100vw-1rem),28rem)] rounded-[1.6rem] border-border/70 bg-panel/96 p-4 lg:p-5">
            <DialogHeader className="pr-8">
              <DialogTitle className="text-base tracking-[-0.02em] text-foreground">
                搜索笔记
              </DialogTitle>
              <DialogDescription className="sr-only">
                按关键词筛选当前列表中的笔记。
              </DialogDescription>
            </DialogHeader>

            <div className="flex h-11 items-center rounded-full border border-border/70 bg-panel-soft/82 px-3 shadow-[inset_0_1px_0_rgba(255,255,255,0.18)]">
              <Search className="h-4 w-4 shrink-0 text-muted-foreground" />
              <Input
                ref={mobileSearchInputRef}
                value={searchValue}
                onChange={(event) => onSearchChange(event.target.value)}
                placeholder="搜索"
                aria-label="搜索笔记"
                className="h-full border-none bg-transparent px-3 text-sm shadow-none focus-visible:ring-0"
              />
              {hasSearch ? (
                <button
                  type="button"
                  onClick={onClearSearch}
                  className="transition-interactive flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-muted-foreground hover:bg-background hover:text-foreground"
                  aria-label="清空搜索"
                >
                  <X className="h-4 w-4" />
                </button>
              ) : null}
            </div>
          </DialogContent>
        </Dialog>
      </header>

      <ResponsiveBottomSheet
        open={dateSheetOpen}
        onOpenChange={setDateSheetOpen}
        title="日期筛选"
      >
        {dateFilterBody}
      </ResponsiveBottomSheet>
    </>
  );
}
