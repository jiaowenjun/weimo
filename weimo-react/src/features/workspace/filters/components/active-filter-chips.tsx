"use client";

import { CalendarRange, Hash, Search, X } from "lucide-react";
import { AnimatePresence, m } from "framer-motion";

import { pillButtonVariants } from "@/shared/ui/interactive-styles";
import { filterRevealPreset } from "@/shared/motion/presets";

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
          initial={{ height: 0, opacity: 0 }}
          animate={{ height: "auto", opacity: 1 }}
          exit={{ height: 0, opacity: 0 }}
          transition={filterRevealPreset.transition}
          style={{ overflow: "hidden" }}
        >
          <div className="flex min-w-0 flex-wrap items-center gap-2 border-b border-border/70 py-4">
            {selectedTag ? (
              <button
                type="button"
                onClick={onClearTag}
                className={pillButtonVariants()}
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
                className={pillButtonVariants()}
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
                className={pillButtonVariants()}
              >
                <CalendarRange className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
                <span className="truncate">{dateLabel}</span>
                <X className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
              </button>
            ) : null}
          </div>
        </m.div>
      ) : null}
    </AnimatePresence>
  );
}
