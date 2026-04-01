"use client";

import { Check } from "lucide-react";

import { MemoTagChipBar } from "@/features/workspace/memos/components/memo-tag-chip-bar";
import { MemoTagPickerOverlay } from "@/features/workspace/memos/components/memo-tag-picker-overlay";
import { useMemoTagPickerState } from "@/features/workspace/memos/hooks/use-memo-tag-picker-state";
import { Button } from "@/shared/ui/button";

export function MemoTagBar({
  tags,
  onTagClick,
  editable = false,
  onAddTag,
  onReplaceTag,
  onSave,
  saving = false,
  saveAriaLabel = "保存",
}: {
  tags: string[];
  onTagClick: (tag: string) => void;
  editable?: boolean;
  onAddTag?: (tag: string) => void;
  onReplaceTag?: (oldTag: string, newTag: string) => void;
  onSave?: () => void;
  saving?: boolean;
  saveAriaLabel?: string;
}) {
  const pickerState = useMemoTagPickerState({
    tags,
    onAddTag,
    onReplaceTag,
  });
  const trailingAction =
    editable && onSave ? (
      <Button
        type="button"
        size="icon"
        aria-label={saveAriaLabel}
        className="h-8 w-8 shadow-[0_16px_40px_-24px_rgba(153,81,31,0.62)]"
        onMouseDown={(event) => event.preventDefault()}
        onClick={onSave}
        disabled={saving}
      >
        <Check className="h-4 w-4" />
      </Button>
    ) : undefined;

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
      trailingAction={trailingAction}
    />
  );

  if (!editable) {
    return bar;
  }

  return <MemoTagPickerOverlay anchor={bar} state={pickerState} />;
}
