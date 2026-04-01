"use client";

import {
  formatLocalDateInputValue,
  formatLocalMonthInputValue,
  formatLocalYearInputValue,
} from "@/features/workspace/filters/lib/date-filter";
import type { MemoDateFilterMode } from "@/features/workspace/store/filter.store";
import { popupChipClassName } from "@/shared/ui/popup-styles";

interface MemoDateFilterQuickActionsProps {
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
  onDateModeChange,
  onDateValueChange,
}: MemoDateFilterQuickActionsProps) {
  return (
    <div className="flex flex-wrap items-center gap-2">
      {quickActions.map((action) => (
        <button
          key={action.label}
          type="button"
          onClick={() => {
            onDateModeChange(action.mode);
            onDateValueChange(action.resolveValue());
          }}
          className={popupChipClassName}
        >
          {action.label}
        </button>
      ))}
    </div>
  );
}
