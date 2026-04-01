"use client";

import { Input } from "@/shared/ui/input";
import type { MemoDateFilterMode } from "@/features/workspace/store/filter.store";

interface MemoDateFilterInputProps {
  dateMode: MemoDateFilterMode;
  dateValue: string;
  onDateValueChange: (value: string) => void;
}

const inputClassName = "box-border h-11 max-w-full min-w-0 border-border/80 bg-background/80";

export function MemoDateFilterInput({
  dateMode,
  dateValue,
  onDateValueChange,
}: MemoDateFilterInputProps) {
  if (dateMode === "day") {
    return (
      <Input
        type="date"
        value={dateValue}
        onChange={(event) => onDateValueChange(event.target.value)}
        className={inputClassName}
      />
    );
  }

  if (dateMode === "month") {
    return (
      <Input
        type="month"
        value={dateValue}
        onChange={(event) => onDateValueChange(event.target.value)}
        className={inputClassName}
      />
    );
  }

  return (
    <Input
      type="text"
      inputMode="numeric"
      placeholder="2026"
      value={dateValue}
      onChange={(event) =>
        onDateValueChange(event.target.value.replace(/\D/g, "").slice(0, 4))
      }
      className={inputClassName}
    />
  );
}
