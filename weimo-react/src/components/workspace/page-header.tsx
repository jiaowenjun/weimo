"use client";

import { AnimatePresence, motion } from "framer-motion";
import { CalendarRange, Search, SlidersHorizontal, X } from "lucide-react";

import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import type { MemoDateFilterMode } from "@/lib/date-filter";
import { cn } from "@/lib/utils";

interface PageHeaderProps {
  title: string;
  totalCount: number;
  visibleCount: number;
  hasMore: boolean;
  loading: boolean;
  searchValue: string;
  onSearchChange: (value: string) => void;
  onClearSearch: () => void;
  dateMode: MemoDateFilterMode;
  dateValue: string;
  dateLabel: string;
  onDateModeChange: (mode: MemoDateFilterMode) => void;
  onDateValueChange: (value: string) => void;
  onClearDateFilter: () => void;
}

export function PageHeader({
  title,
  totalCount,
  visibleCount,
  hasMore,
  loading,
  searchValue,
  onSearchChange,
  onClearSearch,
  dateMode,
  dateValue,
  dateLabel,
  onDateModeChange,
  onDateValueChange,
  onClearDateFilter,
}: PageHeaderProps) {
  const normalizedSearch = searchValue.trim();
  const hasSearch = normalizedSearch.length > 0;
  const hasDateFilter = dateLabel.length > 0;
  const activeFilterCount = Number(hasSearch) + Number(hasDateFilter);
  const caption = loading
    ? ""
    : totalCount === 0
      ? activeFilterCount > 0
        ? "没有匹配结果"
        : "暂无笔记"
      : hasMore
        ? `已显示 ${visibleCount} / ${totalCount} 条`
        : `共 ${totalCount} 条`;
  const placeholder =
    title === "全部笔记" ? "搜索正文内容" : `在 ${title} 中搜索正文`;
  const dateHint =
    dateMode === "day"
      ? "精确到某一天"
      : dateMode === "month"
        ? "查看某个月的记录"
        : "回看某一年的笔记";
  const dateInput =
    dateMode === "day" ? (
      <Input
        type="date"
        value={dateValue}
        onChange={(event) => onDateValueChange(event.target.value)}
        className="bg-background/80"
      />
    ) : dateMode === "month" ? (
      <Input
        type="month"
        value={dateValue}
        onChange={(event) => onDateValueChange(event.target.value)}
        className="bg-background/80"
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
        className="bg-background/80"
      />
    );

  function clearAllFilters() {
    onClearSearch();
    onClearDateFilter();
  }

  return (
    <header className="grid gap-5 xl:grid-cols-[minmax(0,1.35fr)_280px]">
      <div className="space-y-4">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div className="space-y-1.5">
            <div className="flex items-center gap-2 text-[11px] uppercase tracking-[0.28em] text-muted-foreground">
              <SlidersHorizontal className="h-3.5 w-3.5" />
              <span>Memo Query</span>
            </div>
            <h1 className="text-2xl font-semibold tracking-[-0.03em] text-foreground">{title}</h1>
            {loading ? (
              <Skeleton className="h-4 w-28 rounded-full" />
            ) : (
              <p className="text-sm text-muted-foreground">{caption}</p>
            )}
          </div>

          {activeFilterCount > 0 ? (
            <div className="inline-flex items-center gap-3 rounded-full border border-border/70 bg-panel-soft/80 px-3 py-2 text-xs text-muted-foreground">
              <span>{activeFilterCount} 个筛选生效中</span>
              <button
                type="button"
                onClick={clearAllFilters}
                className="font-medium text-foreground transition hover:text-primary"
              >
                清空全部
              </button>
            </div>
          ) : null}
        </div>

        <div className="space-y-2">
          <label
            htmlFor="memo-search"
            className="block text-xs uppercase tracking-[0.28em] text-muted-foreground"
          >
            Search
          </label>
          <div className="relative">
            <Search className="pointer-events-none absolute top-1/2 left-4 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
            <Input
              id="memo-search"
              value={searchValue}
              onChange={(event) => onSearchChange(event.target.value)}
              placeholder={placeholder}
              className="h-12 rounded-[1.6rem] bg-background/75 pl-11 pr-11 text-[15px]"
            />
            {hasSearch ? (
              <button
                type="button"
                onClick={onClearSearch}
                className="absolute top-1/2 right-2 flex h-8 w-8 -translate-y-1/2 items-center justify-center rounded-full text-muted-foreground transition hover:bg-accent hover:text-foreground"
                aria-label="清空搜索"
              >
                <X className="h-4 w-4" />
              </button>
            ) : null}
          </div>
          <p className="text-xs leading-6 text-muted-foreground">
            正文关键词会与当前标签和日期条件叠加筛选。
          </p>
        </div>
      </div>

      <aside className="rounded-[1.6rem] border border-border/70 bg-panel-soft/70 p-4">
        <div className="flex items-start justify-between gap-3">
          <div>
            <p className="text-xs uppercase tracking-[0.28em] text-muted-foreground">Date</p>
            <p className="mt-1 text-sm font-medium text-foreground">{dateHint}</p>
          </div>
          {hasDateFilter ? (
            <button
              type="button"
              onClick={onClearDateFilter}
              className="text-xs text-muted-foreground transition hover:text-foreground"
            >
              清空日期
            </button>
          ) : null}
        </div>

        <div className="mt-4 grid grid-cols-3 rounded-full border border-border/70 bg-background/70 p-1">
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
                "rounded-full px-3 py-2 text-xs font-medium transition",
                dateMode === mode
                  ? "bg-foreground text-background shadow-soft"
                  : "text-muted-foreground hover:text-foreground",
              )}
            >
              {label}
            </button>
          ))}
        </div>

        <div className="mt-4">{dateInput}</div>
        <p className="mt-3 text-xs leading-6 text-muted-foreground">
          日筛选适合热力图回看，月和年更适合做归档检索。
        </p>
      </aside>

      <AnimatePresence initial={false}>
        {activeFilterCount > 0 ? (
          <motion.div
            initial={{ opacity: 0, y: -6 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            transition={{ duration: 0.18, ease: "easeOut" }}
            className="xl:col-span-2 flex flex-wrap items-center gap-2 border-t border-border/70 pt-4"
          >
            <span className="text-[11px] uppercase tracking-[0.28em] text-muted-foreground">
              当前条件
            </span>

            {hasSearch ? (
              <span className="inline-flex items-center gap-2 rounded-full border border-border/70 bg-background/70 px-3 py-1.5 text-sm text-foreground">
                <Search className="h-3.5 w-3.5 text-muted-foreground" />
                <span>{normalizedSearch}</span>
                <button
                  type="button"
                  onClick={onClearSearch}
                  className="rounded-full p-0.5 text-muted-foreground transition hover:bg-accent hover:text-foreground"
                  aria-label="移除关键词筛选"
                >
                  <X className="h-3.5 w-3.5" />
                </button>
              </span>
            ) : null}

            {hasDateFilter ? (
              <span className="inline-flex items-center gap-2 rounded-full border border-border/70 bg-background/70 px-3 py-1.5 text-sm text-foreground">
                <CalendarRange className="h-3.5 w-3.5 text-muted-foreground" />
                <span>{dateLabel}</span>
                <button
                  type="button"
                  onClick={onClearDateFilter}
                  className="rounded-full p-0.5 text-muted-foreground transition hover:bg-accent hover:text-foreground"
                  aria-label="移除日期筛选"
                >
                  <X className="h-3.5 w-3.5" />
                </button>
              </span>
            ) : null}
          </motion.div>
        ) : null}
      </AnimatePresence>
    </header>
  );
}
