"use client";

import { CalendarRange } from "lucide-react";

import {
  popupChipClassName,
  popupClearActionClassName,
  popupInsetSummaryClassName,
  popupSegmentedGroupClassName,
  popupTitleClassName,
  popupTitleRowClassName,
} from "@/shared/ui/popup-styles";
import { Input } from "@/shared/ui/input";
import {
  formatLocalDateInputValue,
  formatLocalMonthInputValue,
  formatLocalYearInputValue,
} from "@/features/workspace/filters/lib/date-filter";
import { cn } from "@/infra/utils/cn";
import type { MemoDateFilterMode } from "@/features/workspace/store/filter.store";

interface MemoDateFilterPanelProps {
  dateMode: MemoDateFilterMode;
  dateValue: string;
  dateLabel: string;
  onDateModeChange: (mode: MemoDateFilterMode) => void;
  onDateValueChange: (value: string) => void;
  onClearDateFilter: () => void;
}

export function MemoDateFilterPanel({
  dateMode,
  dateValue,
  dateLabel,
  onDateModeChange,
  onDateValueChange,
  onClearDateFilter,
}: MemoDateFilterPanelProps) {
  const hasDateFilter = dateLabel.length > 0;

  const dateInput =
    dateMode === "day" ? (
      <Input
        type="date"
        value={dateValue}
        onChange={(event) => onDateValueChange(event.target.value)}
        className="box-border h-11 max-w-full min-w-0 border-border/80 bg-background/80"
      />
    ) : dateMode === "month" ? (
      <Input
        type="month"
        value={dateValue}
        onChange={(event) => onDateValueChange(event.target.value)}
        className="box-border h-11 max-w-full min-w-0 border-border/80 bg-background/80"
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
        className="box-border h-11 max-w-full min-w-0 border-border/80 bg-background/80"
      />
    );

  return (
    <div className="min-w-0 max-w-full space-y-4 overflow-x-hidden">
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

      <div className={cn(popupSegmentedGroupClassName, "min-w-0")}>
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
              "min-w-0 truncate transition-interactive rounded-full px-2 py-2 text-xs font-medium sm:px-3",
              dateMode === mode
                ? "bg-foreground text-background"
                : "text-muted-foreground hover:text-foreground",
            )}
          >
            {label}
          </button>
        ))}
      </div>

      <div className="min-w-0 space-y-3">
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
}
