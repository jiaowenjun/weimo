"use client";

import { AnimatePresence, m } from "framer-motion";

import type {
  EditorTagCompletionState,
  TagCompletionPopupPosition,
} from "@/features/editor/model/editor.types";
import type { TagCompletionSuggestion } from "@/lib/tag-completion";
import { completionPanelPreset } from "@/lib/motion";
import { cn } from "@/lib/utils";

interface TagCompletionPopoverProps {
  completion: EditorTagCompletionState | null;
  completionPopup: TagCompletionPopupPosition | null;
  completionWindowStart: number;
  visibleSuggestions: TagCompletionSuggestion[];
  getItemLabel: (item: TagCompletionSuggestion) => string;
  onHoverSelect: (index: number) => void;
  onSelect: (index: number) => void;
}

export function TagCompletionPopover({
  completion,
  completionPopup,
  completionWindowStart,
  visibleSuggestions,
  getItemLabel,
  onHoverSelect,
  onSelect,
}: TagCompletionPopoverProps) {
  return (
    <AnimatePresence initial={false}>
      {completion && completionPopup ? (
        <m.div
          initial={completionPanelPreset.initial}
          animate={completionPanelPreset.animate}
          exit={completionPanelPreset.exit}
          transition={completionPanelPreset.transition}
          className="pointer-events-none absolute z-20"
          style={{
            top: completionPopup.top,
            left: completionPopup.left,
            maxWidth: completionPopup.maxWidth,
          }}
        >
          <div className="pointer-events-auto w-max max-w-[20rem] overflow-hidden rounded-[1.1rem] border border-border/80 bg-panel/96 shadow-pane backdrop-blur-sm">
            <div className="border-b border-border/70 px-3 py-2 text-[11px] font-medium uppercase tracking-[0.18em] text-muted-foreground">
              标签补全 Enter / Tab
            </div>
            <div role="listbox" aria-label="标签补全候选" className="py-1">
              {visibleSuggestions.map((item, index) => {
                const absoluteIndex = completionWindowStart + index;
                const selected = absoluteIndex === completion.selected;

                return (
                  <button
                    key={item.fullTag}
                    type="button"
                    role="option"
                    aria-selected={selected}
                    className={cn(
                      "transition-interactive-colors flex w-full items-center justify-between gap-3 px-3 py-2 text-left text-sm",
                      selected
                        ? "bg-primary/10 text-foreground"
                        : "text-muted-foreground hover:bg-accent/60 hover:text-foreground",
                    )}
                    onMouseDown={(event) => event.preventDefault()}
                    onMouseEnter={() => onHoverSelect(absoluteIndex)}
                    onClick={() => onSelect(absoluteIndex)}
                  >
                    <span className="truncate">{getItemLabel(item)}</span>
                    <span className="shrink-0 text-xs text-muted-foreground">
                      {item.itemCount}
                    </span>
                  </button>
                );
              })}
            </div>
          </div>
        </m.div>
      ) : null}
    </AnimatePresence>
  );
}
