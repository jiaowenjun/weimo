"use client";

import { CalendarRange, Hash, Search, X } from "lucide-react";
import { AnimatePresence, m } from "framer-motion";

import { filterRevealPreset } from "@/shared/motion/presets";
import { cn } from "@/infra/utils/cn";

interface ActiveFilterChipsProps {
  selectedTag: string;
  searchTerm: string;
  dateLabel: string;
  onClearTag: () => void;
  onClearSearch: () => void;
  onClearDate: () => void;
}

export function ActiveFilterChips({
  selectedTag,
  searchTerm,
  dateLabel,
  onClearTag,
  onClearSearch,
  onClearDate,
}: ActiveFilterChipsProps) {
  const activeFilterCount =
    Number(Boolean(selectedTag)) + Number(Boolean(searchTerm)) + Number(Boolean(dateLabel));

  return (
    <AnimatePresence initial={false}>
      {activeFilterCount > 0 ? (
        <m.div
          initial={filterRevealPreset.initial}
          animate={filterRevealPreset.animate}
          exit={filterRevealPreset.exit}
          transition={filterRevealPreset.transition}
          className="flex min-w-0 flex-wrap items-center gap-2 border-b border-border/70 py-4"
        >
          {selectedTag ? (
            <button
              type="button"
              onClick={onClearTag}
              className={cn(
                "transition-interactive inline-flex min-w-0 max-w-full items-center gap-2 rounded-full bg-panel-soft px-3 py-1.5 text-sm text-foreground hover:bg-accent",
              )}
            >
              <Hash className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
              <span className="truncate">{selectedTag}</span>
              <X className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
            </button>
          ) : null}

          {searchTerm ? (
            <button
              type="button"
              onClick={onClearSearch}
              className="transition-interactive inline-flex min-w-0 max-w-full items-center gap-2 rounded-full bg-panel-soft px-3 py-1.5 text-sm text-foreground hover:bg-accent"
            >
              <Search className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
              <span className="truncate">{searchTerm}</span>
              <X className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
            </button>
          ) : null}

          {dateLabel ? (
            <button
              type="button"
              onClick={onClearDate}
              className="transition-interactive inline-flex min-w-0 max-w-full items-center gap-2 rounded-full bg-panel-soft px-3 py-1.5 text-sm text-foreground hover:bg-accent"
            >
              <CalendarRange className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
              <span className="truncate">{dateLabel}</span>
              <X className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
            </button>
          ) : null}
        </m.div>
      ) : null}
    </AnimatePresence>
  );
}
