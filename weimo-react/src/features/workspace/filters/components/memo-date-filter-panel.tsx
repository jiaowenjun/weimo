"use client";

import { CalendarRange } from "lucide-react";

import { MemoDateFilterInput } from "@/features/workspace/filters/components/memo-date-filter-input";
import { MemoDateFilterQuickActions } from "@/features/workspace/filters/components/memo-date-filter-quick-actions";
import {
  popupClearActionClassName,
  popupInsetSummaryClassName,
  popupTitleClassName,
  popupTitleRowClassName,
} from "@/shared/ui/popup-styles";
import {
  SegmentedControl,
  type SegmentedControlOption,
} from "@/shared/ui/segmented-control";
import type { MemoDateFilterMode } from "@/features/workspace/store/filter.store";

const DATE_MODE_OPTIONS = [
  { value: "day", label: "按日" },
  { value: "month", label: "按月" },
  { value: "year", label: "按年" },
] satisfies readonly SegmentedControlOption<MemoDateFilterMode>[];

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

      <SegmentedControl
        value={dateMode}
        options={DATE_MODE_OPTIONS}
        onValueChange={onDateModeChange}
        fullWidth
      />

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
