"use client";

import { useEffect, useRef, useState } from "react";
import { CalendarRange, Menu, Plus, Search, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Input } from "@/components/ui/input";
import {
  formatLocalDateInputValue,
  formatLocalMonthInputValue,
  formatLocalYearInputValue,
} from "@/lib/date-filter";
import {
  WORKSPACE_HEADER_DESKTOP_MIN_HEIGHT_CLASS,
  WORKSPACE_HEADER_MOBILE_PADDING_CLASS,
} from "@/features/workspace/layout/workspace-header";
import { cn } from "@/lib/utils";
import type { MemoDateFilterMode } from "@/features/workspace/store/filter.store";

interface MemoFilterBarProps {
  searchValue: string;
  dateMode: MemoDateFilterMode;
  dateValue: string;
  dateLabel: string;
  showSidebarToggle: boolean;
  isCompactWorkspace: boolean;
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

  function renderDateFilterDropdown(triggerClassName: string) {
    return (
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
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
        </DropdownMenuTrigger>
        <DropdownMenuContent
          align="end"
          className="w-[min(92vw,22rem)] rounded-[1.6rem] border-border/70 bg-panel/96 p-4"
        >
          <div className="space-y-4">
            <div className="flex items-start justify-between gap-3">
              <p className="text-sm font-medium text-foreground">日期筛选</p>
              {hasDateFilter ? (
                <button
                  type="button"
                  onClick={onClearDateFilter}
                  className="transition-interactive-colors text-xs text-muted-foreground hover:text-foreground"
                >
                  清空
                </button>
              ) : null}
            </div>

            <div className="grid grid-cols-3 gap-1 rounded-full bg-panel-soft/76 p-1">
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
                  className="transition-interactive rounded-full bg-panel-soft px-3 py-1.5 text-xs text-muted-foreground hover:text-foreground"
                >
                  今天
                </button>
                <button
                  type="button"
                  onClick={() => {
                    onDateModeChange("month");
                    onDateValueChange(formatLocalMonthInputValue());
                  }}
                  className="transition-interactive rounded-full bg-panel-soft px-3 py-1.5 text-xs text-muted-foreground hover:text-foreground"
                >
                  本月
                </button>
                <button
                  type="button"
                  onClick={() => {
                    onDateModeChange("year");
                    onDateValueChange(formatLocalYearInputValue());
                  }}
                  className="transition-interactive rounded-full bg-panel-soft px-3 py-1.5 text-xs text-muted-foreground hover:text-foreground"
                >
                  今年
                </button>
              </div>
            </div>

            {hasDateFilter ? (
              <div className="rounded-[1.2rem] bg-background/74 px-4 py-3 text-sm text-muted-foreground">
                <span className="inline-flex items-center gap-2 text-foreground">
                  <CalendarRange className="h-4 w-4 text-muted-foreground" />
                  {dateLabel}
                </span>
              </div>
            ) : null}
          </div>
        </DropdownMenuContent>
      </DropdownMenu>
    );
  }

  return (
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

        <div className="narrow-window-hidden ml-auto min-w-0 flex flex-1 justify-end">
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
            {renderDateFilterDropdown(
              "transition-interactive relative ml-1 flex h-8 w-8 shrink-0 items-center justify-center rounded-full text-muted-foreground hover:bg-background hover:text-foreground",
            )}
          </div>
        </div>

        <div className="narrow-window-ml-auto narrow-window-flex items-center gap-2">
          <Button
            variant="ghost"
            size="icon"
            className={cn(
              "narrow-window-inline-flex relative shrink-0",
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
              "narrow-window-inline-flex relative shrink-0",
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
          <div className="narrow-window-block">
            {renderDateFilterDropdown(
              "transition-interactive relative flex h-9 w-9 shrink-0 items-center justify-center rounded-full text-muted-foreground hover:bg-background hover:text-foreground",
            )}
          </div>
        </div>
      </div>

      <Dialog open={mobileSearchOpen} onOpenChange={setMobileSearchOpen}>
        <DialogContent className="w-[min(calc(100vw-1rem),28rem)] rounded-[1.6rem] border-border/70 bg-panel/96 p-4 lg:p-5">
          <DialogHeader className="pr-8">
            <DialogTitle className="text-base tracking-[-0.02em] text-foreground">
              搜索笔记
            </DialogTitle>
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
  );
}
