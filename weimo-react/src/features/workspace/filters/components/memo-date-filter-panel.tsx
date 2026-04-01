"use client";

import { CalendarRange } from "lucide-react";

import { MemoDateFilterInput } from "@/features/workspace/filters/components/memo-date-filter-input";
import { MemoDateFilterQuickActions } from "@/features/workspace/filters/components/memo-date-filter-quick-actions";
import {
  popupClearActionClassName,
  popupInsetSummaryClassName,
  popupSegmentedGroupClassName,
  popupTitleClassName,
  popupTitleRowClassName,
} from "@/shared/ui/popup-styles";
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
        <MemoDateFilterInput
          dateMode={dateMode}
          dateValue={dateValue}
          onDateValueChange={onDateValueChange}
        />
        <MemoDateFilterQuickActions
          onDateModeChange={onDateModeChange}
          onDateValueChange={onDateValueChange}
        />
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
