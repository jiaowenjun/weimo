"use client";

import type { ReactNode } from "react";
import { m } from "framer-motion";
import { ChevronRight, Hash } from "lucide-react";

import {
  tagExpanderButtonVariants,
  tagListItemVariants,
  tagStaticIconVariants,
} from "@/features/workspace/tags/components/tag-item-styles";
import { motionTransition } from "@/shared/motion/presets";
import { cn } from "@/infra/utils/cn";

interface TagRowProps {
  label: string;
  depth?: number;
  state?: "default" | "selected" | "disabled";
  hasChildren: boolean;
  expanded?: boolean;
  trailingAction?: ReactNode;
  onToggle?: () => void;
  onSelect: () => void;
}

export function TagRow({
  label,
  depth = 0,
  state = "default",
  hasChildren,
  expanded = false,
  trailingAction,
  onToggle,
  onSelect,
}: TagRowProps) {
  const disabled = state === "disabled";
  const rowSurface = state === "selected" ? "selected" : "default";

  return (
    <div
      className={cn(tagListItemVariants({ state }))}
      style={{ paddingLeft: `${depth * 14 + 8}px` }}
    >
      {hasChildren ? (
        <button
          type="button"
          className={tagExpanderButtonVariants({ row: rowSurface })}
          onClick={onToggle}
          aria-label={expanded ? `收起标签 ${label}` : `展开标签 ${label}`}
          aria-expanded={expanded}
        >
          <m.span
            animate={{ rotate: expanded ? 90 : 0 }}
            transition={motionTransition.micro}
            className="flex items-center justify-center"
          >
            <ChevronRight className="h-4 w-4" />
          </m.span>
        </button>
      ) : (
        <span className={tagStaticIconVariants({ row: rowSurface })}>
          <Hash className="h-3.5 w-3.5" />
        </span>
      )}

      <button
        type="button"
        disabled={disabled}
        className={cn(
          "min-w-0 flex-1 truncate text-left disabled:pointer-events-none",
          state === "selected" && "text-primary-foreground",
        )}
        onClick={onSelect}
      >
        {label}
      </button>

      {trailingAction ? (
        <div className="ml-auto flex h-8 shrink-0 items-center justify-end gap-1">
          {trailingAction}
        </div>
      ) : null}
    </div>
  );
}
