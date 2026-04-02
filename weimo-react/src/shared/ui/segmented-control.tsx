"use client";

import type { CSSProperties, ReactNode } from "react";

import { cn } from "@/infra/utils/cn";
import {
  segmentedControlGroupVariants,
  segmentedControlItemVariants,
} from "@/shared/ui/interactive-styles";

export interface SegmentedControlOption<TValue extends string> {
  value: TValue;
  label?: string;
  icon?: ReactNode;
  ariaLabel?: string;
  disabled?: boolean;
}

interface SegmentedControlProps<TValue extends string> {
  value: TValue;
  options: readonly SegmentedControlOption<TValue>[];
  onValueChange: (value: TValue) => void;
  className?: string;
  itemClassName?: string;
  size?: "sm" | "md" | "icon";
  fullWidth?: boolean;
}

export function SegmentedControl<TValue extends string>({
  value,
  options,
  onValueChange,
  className,
  itemClassName,
  size = "sm",
  fullWidth = false,
}: SegmentedControlProps<TValue>) {
  const gridStyle = {
    gridTemplateColumns: `repeat(${options.length}, minmax(0, 1fr))`,
  } satisfies CSSProperties;

  return (
    <div
      role="group"
      className={cn(
        segmentedControlGroupVariants({ width: fullWidth ? "full" : "auto" }),
        className,
      )}
      style={gridStyle}
    >
      {options.map((option) => {
        const isSelected = option.value === value;

        return (
          <button
            key={option.value}
            type="button"
            aria-label={option.ariaLabel}
            aria-pressed={isSelected}
            disabled={option.disabled}
            onClick={() => onValueChange(option.value)}
            className={cn(
              segmentedControlItemVariants({
                size,
                state: isSelected ? "selected" : "default",
              }),
              itemClassName,
            )}
          >
            {option.icon}
            {option.label ? <span className="min-w-0 truncate">{option.label}</span> : null}
          </button>
        );
      })}
    </div>
  );
}
