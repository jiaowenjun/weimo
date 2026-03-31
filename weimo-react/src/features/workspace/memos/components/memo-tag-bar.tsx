"use client";

import { useMemo, useState } from "react";
import { List, ListTree, Plus } from "lucide-react";

import {
  TagPickerTree,
  type TagPickerViewMode,
} from "@/features/workspace/tags/components/tag-picker-tree";
import { Popover, PopoverAnchor, PopoverContent } from "@/shared/ui/popover";
import { ResponsiveBottomSheet } from "@/shared/ui/responsive-sheet-content";
import { ScrollArea } from "@/shared/ui/scroll-area";
import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";
import { cn } from "@/infra/utils/cn";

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
  const { prefersTouchSurface } = useDeviceCapabilities();
  const [pickerOpen, setPickerOpen] = useState(false);
  const [pickerMode, setPickerMode] = useState<TagPickerMode | null>(null);
  const [newTagInput, setNewTagInput] = useState("");
  const [viewMode, setViewMode] = useState<TagPickerViewMode>("list");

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

  const viewToggleClass =
    "flex h-6 w-6 items-center justify-center rounded-md transition-interactive-colors";

  const viewToggle = (
    <div className="flex items-center gap-0.5">
      <button
        type="button"
        className={cn(
          viewToggleClass,
          viewMode === "list"
            ? "bg-background/70 text-foreground"
            : "text-muted-foreground/60 hover:text-muted-foreground",
        )}
        onClick={() => setViewMode("list")}
        aria-label="列表视图"
        aria-pressed={viewMode === "list"}
      >
        <List className="h-3.5 w-3.5" />
      </button>
      <button
        type="button"
        className={cn(
          viewToggleClass,
          viewMode === "tree"
            ? "bg-background/70 text-foreground"
            : "text-muted-foreground/60 hover:text-muted-foreground",
        )}
        onClick={() => setViewMode("tree")}
        aria-label="树形视图"
        aria-pressed={viewMode === "tree"}
      >
        <ListTree className="h-3.5 w-3.5" />
      </button>
    </div>
  );

  const pickerHeader = (
    <div className="mb-2 flex items-center justify-between">
      <p className="text-xs font-medium text-muted-foreground">选择标签</p>
      {viewToggle}
    </div>
  );

  if (prefersTouchSurface) {
    return (
      <>
        {bar}
        <ResponsiveBottomSheet
          open={pickerOpen}
          onOpenChange={handlePickerOpenChange}
          title="选择标签"
          maxHeight={320}
          className="gap-2"
        >
          {pickerHeader}
          {tagInput}
          <div className="min-h-0 flex-1 overflow-y-auto">
            <TagPickerTree onPickTag={handlePickTag} excludeTags={excludeTags} viewMode={viewMode} />
          </div>
        </ResponsiveBottomSheet>
      </>
    );
  }

  return (
    <Popover open={pickerOpen} onOpenChange={handlePickerOpenChange}>
      <PopoverAnchor asChild>{bar}</PopoverAnchor>
      <PopoverContent
        className="w-[min(calc(100vw-2rem),20rem)] p-3"
        align="start"
        side="top"
      >
        {pickerHeader}
        <div className="mb-2 shrink-0">{tagInput}</div>
        <ScrollArea className="max-h-[min(calc(50dvh-4.5rem),18rem)]">
          <TagPickerTree onPickTag={handlePickTag} excludeTags={excludeTags} viewMode={viewMode} />
        </ScrollArea>
      </PopoverContent>
    </Popover>
  );
}
