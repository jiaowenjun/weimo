"use client";

import { MemoTagChipBar } from "@/features/workspace/memos/components/memo-tag-chip-bar";
import { MemoTagPickerOverlay } from "@/features/workspace/memos/components/memo-tag-picker-overlay";
import { useMemoTagPickerState } from "@/features/workspace/memos/hooks/use-memo-tag-picker-state";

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
  const pickerState = useMemoTagPickerState({
    tags,
    onAddTag,
    onReplaceTag,
  });

  if (!editable && tags.length === 0) return null;

  const bar = (
    <MemoTagChipBar
      tags={tags}
      editable={editable}
      onAddTagClick={() => pickerState.openPicker({ kind: "add" })}
      onTagActivate={(tag) => {
        if (editable) {
          pickerState.openPicker({ kind: "replace", oldTag: tag });
        } else {
          onTagClick(tag);
        }
      }}
    />
  );

  if (!editable) {
    return bar;
  }

  return <MemoTagPickerOverlay anchor={bar} state={pickerState} />;
}
