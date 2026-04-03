"use client";

import { MemoDateFilterPanel } from "@/features/workspace/filters/components/memo-date-filter-panel";
import { MemoSearchField } from "@/features/workspace/filters/components/memo-search-field";
import type { MemoDateFilterMode } from "@/features/workspace/store/filter.store";

interface MemoFilterDialogContentProps {
  searchValue: string;
  dateLabel: string;
  dateMode: MemoDateFilterMode;
  dateValue: string;
  onSearchChange: (value: string) => void;
  onClearSearch: () => void;
  onDateModeChange: (mode: MemoDateFilterMode) => void;
  onDateValueChange: (value: string) => void;
  onClearDateFilter: () => void;
  searchInputRef?: React.RefObject<HTMLInputElement | null>;
}

export function MemoFilterDialogContent({
  searchValue,
  dateLabel,
  dateMode,
  dateValue,
  onSearchChange,
  onClearSearch,
  onDateModeChange,
  onDateValueChange,
  onClearDateFilter,
  searchInputRef,
}: MemoFilterDialogContentProps) {
  return (
    <div className="space-y-4">
      <MemoSearchField
        inputRef={searchInputRef}
        value={searchValue}
        onChange={onSearchChange}
        onClear={onClearSearch}
        placeholder="搜索笔记"
      />
      <MemoDateFilterPanel
        dateLabel={dateLabel}
        dateMode={dateMode}
        dateValue={dateValue}
        onDateModeChange={onDateModeChange}
        onDateValueChange={onDateValueChange}
        onClearDateFilter={onClearDateFilter}
      />
    </div>
  );
}
