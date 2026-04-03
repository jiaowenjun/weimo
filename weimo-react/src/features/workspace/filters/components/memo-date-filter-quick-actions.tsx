"use client";

import {
  formatLocalDateInputValue,
  formatLocalMonthInputValue,
  formatLocalYearInputValue,
} from "@/features/workspace/filters/lib/date-filter";
import type { MemoDateFilterMode } from "@/features/workspace/store/filter.store";
import { popupChipVariants } from "@/shared/ui/popup-styles";

interface MemoDateFilterQuickActionsProps {
  dateMode: MemoDateFilterMode;
  dateValue: string;
  onDateModeChange: (mode: MemoDateFilterMode) => void;
  onDateValueChange: (value: string) => void;
}

const quickActions = [
  {
    label: "今天",
    mode: "day" as const,
    resolveValue: formatLocalDateInputValue,
  },
  {
    label: "本月",
    mode: "month" as const,
    resolveValue: formatLocalMonthInputValue,
  },
  {
    label: "今年",
    mode: "year" as const,
    resolveValue: formatLocalYearInputValue,
  },
];

export function MemoDateFilterQuickActions({
  dateMode,
  dateValue,
  onDateModeChange,
  onDateValueChange,
}: MemoDateFilterQuickActionsProps) {
  const currentDate = new Date();
  const trimmedDateValue = dateValue.trim();

  return (
    <div role="group" aria-label="快捷日期筛选" className="flex flex-wrap items-center gap-2">
      {quickActions.map((action) => {
        const resolvedValue = action.resolveValue(currentDate);
        const isSelected = dateMode === action.mode && trimmedDateValue === resolvedValue;

        return (
          <button
            key={action.label}
            type="button"
            aria-pressed={isSelected}
            onClick={() => {
              onDateModeChange(action.mode);
              onDateValueChange(resolvedValue);
            }}
            className={popupChipVariants({
              state: isSelected ? "selected" : "default",
            })}
          >
            {action.label}
          </button>
        );
      })}
    </div>
  );
}
