"use client";

import { AnimatePresence, m } from "framer-motion";

import {
  popupEyebrowClassName,
  popupListItemVariants,
  popupMetaClassName,
  popupSurfaceVariants,
} from "@/shared/ui/popup-styles";
import type {
  EditorTagCompletionState,
  TagCompletionPopupPosition,
} from "@/features/editor/model/editor.types";
import type { TagCompletionSuggestion } from "@/features/editor/lib/tag-completion";
import { completionPanelPreset } from "@/shared/motion/presets";
import { cn } from "@/infra/utils/cn";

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
          <div
            className={cn(
              "pointer-events-auto",
              popupSurfaceVariants({ kind: "suggestion" }),
            )}
          >
            <div className={popupEyebrowClassName}>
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
                      popupListItemVariants({
                        state: selected ? "selected" : "default",
                      }),
                    )}
                    onMouseDown={(event) => event.preventDefault()}
                    onMouseEnter={() => onHoverSelect(absoluteIndex)}
                    onClick={() => onSelect(absoluteIndex)}
                  >
                    <span className="truncate">{getItemLabel(item)}</span>
                    <span className={popupMetaClassName}>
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
