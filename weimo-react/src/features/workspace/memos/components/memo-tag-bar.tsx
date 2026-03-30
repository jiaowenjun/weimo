"use client";

import { useEffect, useMemo, useState } from "react";
import { Plus } from "lucide-react";

import { TagPickerTree } from "@/features/workspace/tags/components/tag-picker-tree";
import { Dialog, DialogContent, DialogTitle } from "@/shared/ui/dialog";
import { Popover, PopoverAnchor, PopoverContent } from "@/shared/ui/popover";
import { useMediaQuery } from "@/shared/hooks/use-media-query";
import { cn } from "@/infra/utils/cn";

const NARROW_WINDOW_MEDIA_QUERY = "(max-width: 767px)";

type TagPickerMode = { kind: "add" } | { kind: "replace"; oldTag: string };

export function MemoTagBar({
  tags,
  onTagClick,
  editable = false,
  onAddTag,
  onReplaceTag,
}: {
  tags: string[];
  onTagClick: (tag: string) => void;
  editable?: boolean;
  onAddTag?: (tag: string) => void;
  onReplaceTag?: (oldTag: string, newTag: string) => void;
}) {
  const isNarrowWindow = useMediaQuery(NARROW_WINDOW_MEDIA_QUERY);
  const [pickerOpen, setPickerOpen] = useState(false);
  const [pickerMode, setPickerMode] = useState<TagPickerMode | null>(null);
  const [newTagInput, setNewTagInput] = useState("");
  const [visualViewportHeight, setVisualViewportHeight] = useState<number | null>(null);

  useEffect(() => {
    if (!isNarrowWindow || !pickerOpen) {
      setVisualViewportHeight(null);
      return;
    }
    const vv = window.visualViewport;
    if (!vv) return;
    const update = () => setVisualViewportHeight(vv.height);
    update();
    vv.addEventListener("resize", update);
    return () => vv.removeEventListener("resize", update);
  }, [isNarrowWindow, pickerOpen]);

  const excludeTags = useMemo(() => {
    if (!pickerMode) return [];
    if (pickerMode.kind === "add") return tags;
    return tags.filter((t) => t !== pickerMode.oldTag);
  }, [pickerMode, tags]);

  function openPicker(mode: TagPickerMode) {
    setPickerMode(mode);
    setPickerOpen(true);
  }

  function handlePickerOpenChange(open: boolean) {
    setPickerOpen(open);
    if (!open) {
      setPickerMode(null);
      setNewTagInput("");
    }
  }

  function handlePickTag(tag: string) {
    if (!pickerMode) return;
    if (pickerMode.kind === "add") {
      onAddTag?.(tag);
    } else {
      onReplaceTag?.(pickerMode.oldTag, tag);
    }
    setNewTagInput("");
    setPickerOpen(false);
    setPickerMode(null);
  }

  if (!editable && tags.length === 0) return null;

  const chipClass =
    "transition-interactive max-w-full truncate rounded-full bg-panel px-3 py-1 text-xs text-muted-foreground hover:bg-primary/10 hover:text-primary";

  const bar = (
    <div className="mt-4 flex min-w-0 flex-wrap items-center gap-2 border-t border-border/40 pt-3">
      {tags.map((tag) => (
        <button
          key={tag}
          type="button"
          className={chipClass}
          onClick={() => {
            if (editable) {
              openPicker({ kind: "replace", oldTag: tag });
            } else {
              onTagClick(tag);
            }
          }}
        >
          #{tag}
        </button>
      ))}
      {editable ? (
        <button
          type="button"
          className={cn(
            chipClass,
            "inline-flex shrink-0 items-center justify-center",
            tags.length === 0 ? "px-3" : "px-2.5",
          )}
          aria-label="添加标签"
          onClick={() => openPicker({ kind: "add" })}
        >
          {tags.length === 0 ? (
            "添加标签"
          ) : (
            <Plus className="h-3.5 w-3.5" aria-hidden />
          )}
        </button>
      ) : null}
    </div>
  );

  if (!editable) {
    return bar;
  }

  const tagInput = (
    <div className="flex h-9 shrink-0 items-center gap-0 rounded-xl border border-input bg-background/78 px-3 transition-interactive-colors focus-within:ring-2 focus-within:ring-ring">
      <span className="select-none text-base text-muted-foreground" aria-hidden>
        #
      </span>
      <input
        type="text"
        className="h-8 min-w-0 flex-1 bg-transparent px-1 text-base text-foreground outline-none placeholder:text-muted-foreground"
        placeholder="输入新标签"
        autoFocus
        value={newTagInput}
        onChange={(e) => setNewTagInput(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            const trimmed = newTagInput.trim();
            if (trimmed) {
              e.preventDefault();
              handlePickTag(trimmed);
            }
          }
        }}
        aria-label="新标签名称"
      />
    </div>
  );

  if (isNarrowWindow) {
    const topPx = 24;
    const bottomPx = 24;
    const capPx = 320;
    const floorPx = 160;
    const dialogMaxHeight =
      visualViewportHeight != null
        ? Math.max(Math.min(visualViewportHeight - topPx - bottomPx, capPx), floorPx)
        : capPx;

    return (
      <>
        {bar}
        <Dialog open={pickerOpen} onOpenChange={handlePickerOpenChange}>
          <DialogContent
            className="top-[1.5rem] flex w-[min(92vw,20rem)] translate-y-0 flex-col gap-2 overflow-hidden p-4"
            style={{ maxHeight: `${dialogMaxHeight}px` }}
            hideCloseButton
          >
            <DialogTitle className="shrink-0 text-xs font-medium text-muted-foreground">
              选择标签
            </DialogTitle>
            {tagInput}
            <div className="min-h-0 flex-1 overflow-y-auto">
              <TagPickerTree onPickTag={handlePickTag} excludeTags={excludeTags} />
            </div>
          </DialogContent>
        </Dialog>
      </>
    );
  }

  return (
    <Popover open={pickerOpen} onOpenChange={handlePickerOpenChange}>
      <PopoverAnchor asChild>{bar}</PopoverAnchor>
      <PopoverContent className="w-[min(calc(100vw-2rem),20rem)] p-3" align="start" side="top">
        <p className="mb-2 text-xs font-medium text-muted-foreground">选择标签</p>
        <div className="mb-2">{tagInput}</div>
        <TagPickerTree onPickTag={handlePickTag} excludeTags={excludeTags} />
      </PopoverContent>
    </Popover>
  );
}
