"use client";

import type { ReactNode } from "react";
import { Check } from "lucide-react";

import { MemoTagChipBar } from "@/features/workspace/memos/components/memo-tag-chip-bar";
import { useMemoTagPickerState } from "@/features/workspace/memos/hooks/use-memo-tag-picker-state";
import { TagPickerDialog } from "@/features/workspace/tags/components/tag-picker-dialog";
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
  formatToolbar,
}: {
  tags: string[];
  onTagClick: (tag: string) => void;
  editable?: boolean;
  onAddTag?: (tag: string) => void;
  onReplaceTag?: (oldTag: string, newTag: string) => void;
  onSave?: () => void;
  saving?: boolean;
  saveAriaLabel?: string;
  formatToolbar?: ReactNode;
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
        variant="ghost"
        aria-label={saveAriaLabel}
        className="h-8 w-8"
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
      formatToolbar={formatToolbar}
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

  return (
    <>
      {bar}
      <TagPickerDialog
        open={pickerState.pickerOpen}
        variant={pickerState.pickerMode?.kind === "replace" ? "replace" : "add"}
        targetTag={
          pickerState.pickerMode?.kind === "replace"
            ? pickerState.pickerMode.oldTag
            : undefined
        }
        draft={pickerState.newTagInput}
        excludeTags={pickerState.excludeTags}
        onOpenChange={pickerState.handlePickerOpenChange}
        onDraftChange={pickerState.setNewTagInput}
        onSubmit={pickerState.handlePickTag}
      />
    </>
  );
}
