"use client";

import { useMemo, useState } from "react";

import type { TagPickerViewMode } from "@/features/workspace/tags/components/tag-picker-tree";
import { MemoTagChipBar } from "@/features/workspace/memos/components/memo-tag-chip-bar";
import { MemoTagPickerContent } from "@/features/workspace/memos/components/memo-tag-picker-content";
import { Popover, PopoverAnchor, PopoverContent } from "@/shared/ui/popover";
import { ResponsiveBottomSheet } from "@/shared/ui/responsive-sheet-content";
import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";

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

  const bar = (
    <MemoTagChipBar
      tags={tags}
      editable={editable}
      onAddTagClick={() => openPicker({ kind: "add" })}
      onTagActivate={(tag) => {
        if (editable) {
          openPicker({ kind: "replace", oldTag: tag });
        } else {
          onTagClick(tag);
        }
      }}
    />
  );

  if (!editable) {
    return bar;
  }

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
          <MemoTagPickerContent
            newTagInput={newTagInput}
            excludeTags={excludeTags}
            viewMode={viewMode}
            scrollVariant="sheet"
            onNewTagInputChange={setNewTagInput}
            onPickTag={handlePickTag}
            onViewModeChange={setViewMode}
          />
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
        <MemoTagPickerContent
          newTagInput={newTagInput}
          excludeTags={excludeTags}
          viewMode={viewMode}
          scrollVariant="popover"
          onNewTagInputChange={setNewTagInput}
          onPickTag={handlePickTag}
          onViewModeChange={setViewMode}
        />
      </PopoverContent>
    </Popover>
  );
}
