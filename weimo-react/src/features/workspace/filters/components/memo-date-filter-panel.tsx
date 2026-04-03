"use client";

import { CalendarRange } from "lucide-react";

import { MemoDateFilterQuickActions } from "@/features/workspace/filters/components/memo-date-filter-quick-actions";
import {
  popupClearActionClassName,
  popupInsetSummaryClassName,
  popupTitleClassName,
  popupTitleRowClassName,
} from "@/shared/ui/popup-styles";
import type { MemoDateFilterMode } from "@/features/workspace/store/filter.store";

interface MemoDateFilterPanelProps {
  dateLabel: string;
  dateMode: MemoDateFilterMode;
  dateValue: string;
  onDateModeChange: (mode: MemoDateFilterMode) => void;
  onDateValueChange: (value: string) => void;
  onClearDateFilter: () => void;
}

export function MemoDateFilterPanel({
  dateLabel,
  dateMode,
  dateValue,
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

      <MemoDateFilterQuickActions
        dateMode={dateMode}
        dateValue={dateValue}
        onDateModeChange={onDateModeChange}
        onDateValueChange={onDateValueChange}
      />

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
