"use client";

import {
  CalendarRange,
  Menu,
  Moon,
  Search,
  SlidersHorizontal,
  Sun,
  X,
} from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Input } from "@/components/ui/input";
import { useResolvedTheme } from "@/hooks/use-resolved-theme";
import {
  formatLocalDateInputValue,
  formatLocalMonthInputValue,
  formatLocalYearInputValue,
  type MemoDateFilterMode,
} from "@/lib/date-filter";
import { cn } from "@/lib/utils";
import { useUiStore } from "@/store/ui-store";

interface AppHeaderProps {
  searchValue: string;
  dateMode: MemoDateFilterMode;
  dateValue: string;
  dateLabel: string;
  showSidebarToggle: boolean;
  onSearchChange: (value: string) => void;
  onClearSearch: () => void;
  onDateModeChange: (mode: MemoDateFilterMode) => void;
  onDateValueChange: (value: string) => void;
  onClearDateFilter: () => void;
  onOpenSidebar: () => void;
}

export function AppHeader({
  searchValue,
  dateMode,
  dateValue,
  dateLabel,
  showSidebarToggle,
  onSearchChange,
  onClearSearch,
  onDateModeChange,
  onDateValueChange,
  onClearDateFilter,
  onOpenSidebar,
}: AppHeaderProps) {
  const setTheme = useUiStore((state) => state.setTheme);
  const resolvedTheme = useResolvedTheme();
  const hasSearch = searchValue.trim().length > 0;
  const hasDateFilter = dateLabel.length > 0;

  function toggleTheme() {
    setTheme(resolvedTheme === "dark" ? "light" : "dark");
  }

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

  return (
    <header className="border-b border-border/70 bg-panel/84 px-4 py-4 sm:px-6 lg:py-0">
      <div className="flex flex-wrap items-center gap-3 lg:min-h-[72px]">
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
          <p className="text-lg font-semibold tracking-[-0.03em] text-foreground sm:text-xl">
            weimo
          </p>
        </div>

        <div className="order-last w-full sm:order-none sm:ml-auto sm:max-w-[440px] sm:flex-1">
          <div className="flex h-11 items-center rounded-full border border-border/70 bg-panel-soft/82 px-3 shadow-[inset_0_1px_0_rgba(255,255,255,0.18)]">
            <Search className="h-4 w-4 shrink-0 text-muted-foreground" />
            <Input
              value={searchValue}
              onChange={(event) => onSearchChange(event.target.value)}
              placeholder="搜索笔记"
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
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <button
                  type="button"
                  className={cn(
                    "transition-interactive relative ml-1 flex h-8 w-8 shrink-0 items-center justify-center rounded-full text-muted-foreground hover:bg-background hover:text-foreground",
                    hasDateFilter && "bg-background text-foreground",
                  )}
                  aria-label="设置日期筛选"
                >
                  <SlidersHorizontal className="h-4 w-4" />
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
                    <div className="space-y-1">
                      <p className="text-sm font-medium text-foreground">日期筛选</p>
                      <p className="text-xs leading-5 text-muted-foreground">
                        可以按日、月或年快速缩小笔记范围。
                      </p>
                    </div>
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

                  <div className="rounded-[1.2rem] bg-background/74 px-4 py-3 text-sm text-muted-foreground">
                    {hasDateFilter ? (
                      <span className="inline-flex items-center gap-2 text-foreground">
                        <CalendarRange className="h-4 w-4 text-muted-foreground" />
                        {dateLabel}
                      </span>
                    ) : (
                      <span>未设置日期筛选。可以先从今天、本月或今年开始。</span>
                    )}
                  </div>
                </div>
              </DropdownMenuContent>
            </DropdownMenu>
          </div>
        </div>

        <div className="ml-auto flex items-center gap-2 sm:ml-0">
          <Button
            variant="ghost"
            size="icon"
            className="shrink-0"
            onClick={toggleTheme}
            aria-label="切换主题"
          >
            {resolvedTheme === "dark" ? <Sun /> : <Moon />}
          </Button>
        </div>
      </div>
    </header>
  );
}
